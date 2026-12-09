# sqlite-storage Specification

## Purpose
定义本地精简 5 表 SQLite 持久化底座的幂等建库迁移、项目文件夹与检测结论快照存取（确保配方明细不落盘）、以及跨国家/地区与跨行业法律法规规则的可插拔读写和精准过滤能力。

## Requirements

### Requirement: 精简 5 表 SQLite 结构与零配方明细持久化
The storage layer MUST create and migrate exactly five core tables (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`), MUST include and idempotently migrate the `updated_at` and nullable `profile_json` columns on `regulations` as well as the nullable `rule_meta_json` column on `regulation_rules` for tracking modification timestamps, standardized regulation profile metadata, and per-rule control-type/scenario-tag metadata, MUST automatically refresh `regulations.updated_at` via repository writes and SQLite triggers whenever regulation metadata or rules are added, updated, or deleted, MUST initialize clean isolated per-OS-user / per-workspace SQLite databases on fresh installations from bundled read-only `schemas/` without sharing pre-populated user databases across machines or users, MUST enable `auto_sync_rules` (`true`) by default on newly initialized sync states while respecting user-saved overrides, and MUST persist complete user-archived evaluation inputs solely in the user's own local database when explicitly enabled by the local archive toggle.

#### Scenario: 数据库初始化建表成功
- **WHEN** 在空数据库文件、历史旧库或内存 SQLite 实例上执行初始化迁移，并增删改法规及其下属规则
- **THEN** 5 张表、`regulations.updated_at`、`regulations.profile_json` 与 `regulation_rules.rule_meta_json` 列、对应主键/外键/索引与 `regulation_rules` 触发表更新的触发器全部幂等生效；任意法规或规则的添加与变更均自动更新对应 `regulations.updated_at`。

#### Scenario: 新环境首启自动初始化洁净库且同机多工作区严格隔离
- **WHEN** 在全新环境首次启动应用，或在同机创建并切换至另一独立个人工作区库
- **THEN** 新库自动从只读 `schemas/` 初始化全部 5 张表与法规规则，项目与检测历史严格为 `0` 且不同工作区之间的用户数据 100% 物理隔离互不可见。

#### Scenario: 新初始化环境默认开启规则自动同步
- **WHEN** 全新安装或新建隔离工作区首次生成同步状态
- **THEN** 默认自动同步偏好设为开启，并在启动或切换工作区后自动检查并拉取远端新法规。

### Requirement: 项目文件夹归档与检测结果检索
The storage layer MUST support creating/listing/renaming/cascade-deleting project folders in `projects` (cleaning linked `evaluation_results` atomically within a transaction on project removal), clearing ALL user project folders and evaluation history rows atomically followed by `VACUUM` while leaving `regulations`, `substance_groups`, and `regulation_rules` untouched, saving/querying/deleting full evaluation history snapshots (`EvaluationSnapshot` v2.0 with entered CAS inputs & concentrations while remaining backward-compatible with legacy v1.0 sanitized snapshots) in `evaluation_results` linked via `project_id`, and aggregating distinct `model_code` summaries per project without expanding beyond the 5-table SQLite schema.

#### Scenario: 在项目文件夹下保存并检索型号结果
- **WHEN** 新建项目记录并在其下写入一条含 `model_code` 和 `result_json` 的检测结果
- **THEN** 可按项目 ID 与型号编码检索到该检测结果快照；当项目不存在时外键约束拒绝脏写入。

#### Scenario: 级联删除项目、单条删除历史与方案 B 零浓度脱敏留痕
- **WHEN** 库内同时包含历史留存的 v1.0 快照与新写入的完整检测快照，或执行级联删除与法规导入更新
- **THEN** 两代快照均可无损读取与差异对比；删除项目原子清理关联历史；法规更新前后已有用户数据 100% 完整保留。

#### Scenario: 一键彻底清空全部项目记录且不影响法规库
- **WHEN** 用户确认执行「彻底清空项目记录」操作
- **THEN** 数据库事务级清除全部 `evaluation_results` 与 `projects` 并执行 `VACUUM` 擦除空闲页残余，而全部已导入法律法规、规则及伴生词库条数保持完好无损。

### Requirement: 按国家/地区与行业筛选法规及规则
The storage layer MUST support importing regulation records with single or comma-separated `country_region` and `industry` tags, querying matching regulations by exact token membership, and storing rules with `substance_name`, `rule_mode` (`BLACKLIST`, `GROUP_SUM`, `WHITELIST`, `CONDITIONAL`), `limit_value`, `limit_unit`, and optional `scope`.

#### Scenario: 跨国家与跨行业法规精准过滤
- **WHEN** 库中同时存在不同国家与行业（如 `CN`/`胶粘剂` 与 `EU`/`电子电气,鞋服纺织`）的法规及其规则
- **THEN** 按指定国家与行业令牌查询时仅返回精确包含对应标签的法规及关联规则（含 `substance_name`、`rule_mode`、`limit_value`、`limit_unit`、`scope`），不发生子串误匹配且核心源码无具体法规硬编码。

#### Scenario: 多机制真实法规样本试装验证
- **WHEN** 通过仓储接口写入分别覆盖单项限值（`ppm`）、条件限制（`CONDITIONAL`）、分级多项加和（`AfPS` 类）与体积浓度单位（`g/L`）的样本规则
- **THEN** 全部样本规则无需改动核心源码即可正常入库、按法规检索与回读，`CHECK` 约束拒绝非法 `rule_mode`。

### Requirement: 法规列表摘要与动态分类聚合查询
The storage layer MUST provide `query_regulation_summaries` returning persisted regulation attributes (including `updated_at` and parsed optional `profile`) paired with exact `COUNT(regulation_rules.id)` rule counts, supporting optional exact country/industry token matching and escaped keyword search across `code`, `name_zh`, `name_en`, and `version`, MUST provide `list_regulation_facets` extracting deduplicated country and industry tokens dynamically from `regulations`, and MUST provide `query_regulation_detail` returning regulation metadata (with `profile`), linked substance groups, and filtered rule details joined with group names.

#### Scenario: 聚合规则条目数与关键词转义过滤
- **WHEN** 对包含多国、多行业、异构 `profile` 元数据与不同规则数量的 SQLite 实例调用 `query_regulation_summaries`、`list_regulation_facets` 与 `query_regulation_detail`
- **THEN** 返回每部法规精确的 `rule_count`（含 `0` 条规则法规）、非空 `updated_at` 与准确反序列化的 `profile`（缺省包优雅返回 `None`），国家/行业维度列表无硬编码且按精确令牌去重输出，详情查询支持按组别、管控模式与安全转义关键词过滤并完整带出所属组别名称。

### Requirement: Authoritative Source Document Storage in Regulations Table
The local SQLite database MUST preserve the exact 5-table architecture (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`) and store authoritative regulation source documents in a nullable `regulations.source_docs_json TEXT` column migrated idempotently.

#### Scenario: Authoritative source documents stored in regulations table
- **WHEN** `init_db` runs on a fresh or legacy database
- **THEN** `regulations` contains a nullable `source_docs_json TEXT` column without adding a sixth table
- **AND** existing rows remain intact while newly imported or synced packs populate `source_docs_json` with their structured authoritative source documents.

### Requirement: Automatic Backend Missing-CAS Name Ledger
The system catalog database (`cas_catalog.db`) SHALL maintain a `cas_missing_names` table that silently records any valid CAS number lacking a Chinese name whenever queried via the CAS input lookup or compliance evaluation commands, increments hit counts without duplicating rows, and automatically marks entries `RESOLVED` once a Chinese name is supplied via manual override or catalog synchronization, with zero frontend UI prompts.

#### Scenario: Missing valid CAS is recorded silently and auto-resolved upon naming
- **WHEN** a user inputs a valid CAS number not present in `cas_catalog`
- **THEN** the backend silently upserts it into `cas_missing_names` with `status = 'PENDING'` and incremented `hit_count`, rejects invalid CAS strings, and automatically transitions the row to `RESOLVED` when a Chinese name is subsequently saved or synced.
