# sqlite-storage Specification

## Purpose
定义本地精简 5 表 SQLite 持久化底座的幂等建库迁移、项目文件夹与检测结论快照存取（确保配方明细不落盘）、以及跨国家/地区与跨行业法律法规规则的可插拔读写和精准过滤能力。

## Requirements

### Requirement: 精简 5 表 SQLite 结构与零配方明细持久化
The storage layer MUST create and migrate exactly five core tables (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`), MUST include and idempotently migrate the `updated_at` and nullable `profile_json` columns on `regulations` for tracking modification timestamps and standardized regulation profile metadata, MUST automatically refresh `regulations.updated_at` via repository writes and SQLite triggers whenever regulation metadata or rules are added, updated, or deleted, and MUST NOT persist raw formula ingredient lists or component concentrations.

#### Scenario: 数据库初始化建表成功
- **WHEN** 在空数据库文件、历史旧库或内存 SQLite 实例上执行初始化迁移，并增删改法规及其下属规则
- **THEN** 5 张表、`regulations.updated_at` 与 `regulations.profile_json` 列、对应主键/外键/索引与 `regulation_rules` 触发表更新的触发器全部幂等生效；任意法规或规则的添加与变更均自动更新对应 `regulations.updated_at`。

### Requirement: 项目文件夹归档与检测结果检索
The storage layer MUST support creating/listing/renaming/cascade-deleting project folders in `projects` (cleaning linked `evaluation_results` atomically within a transaction on project removal), saving/querying/deleting sanitized evaluation history snapshots in `evaluation_results` linked via `project_id`, and aggregating distinct `model_code` summaries per project without expanding beyond the 5-table SQLite schema or persisting raw formula ingredient concentrations or user-editable ingredient tables per Option B (sanitized audit trail).

#### Scenario: 在项目文件夹下保存并检索型号结果
- **WHEN** 新建项目记录并在其下写入一条含 `model_code` 和 `result_json` 的检测结果
- **THEN** 可按项目 ID 与型号编码检索到该检测结果快照；当项目不存在时外键约束拒绝脏写入。

#### Scenario: 级联删除项目、单条删除历史与方案 B 零浓度脱敏留痕
- **WHEN** 针对同一项目的同一 `model_code`（配方/型号）先后归档两次脱敏结论快照（剔除原始浓度数值与可编辑原料表），对比前后两次快照差异、删除单条历史、或事务级联删除整条项目，以及执行法规包导入更新
- **THEN** 快照 JSON 内零原始配比/浓度值留存；支持倒序查看历史与差异对比；删除项目原子清理全部子历史且无外键异常；法规更新前后已有 `projects` 与 `evaluation_results` 数据 100% 完整保留。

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
