# sqlite-storage Specification

## Purpose
定义本地精简 5 表 SQLite 持久化底座的幂等建库迁移、项目文件夹与检测结论快照存取（确保配方明细不落盘）、以及跨国家/地区与跨行业法律法规规则的可插拔读写和精准过滤能力。

## Requirements

### Requirement: 精简 5 表 SQLite 结构与零配方明细持久化
The storage layer MUST create and migrate exactly five core tables (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`) and MUST NOT persist raw formula ingredient lists or component concentrations.

#### Scenario: 数据库初始化建表成功
- **WHEN** 在空数据库文件或内存 SQLite 实例上执行初始化迁移
- **THEN** 5 张表及对应主键、外键与索引创建成功，重复执行幂等无报错。

### Requirement: 项目文件夹归档与检测结果检索
The storage layer MUST support creating/listing/renaming project folders in `projects` and saving/querying compliance snapshots in `evaluation_results` linked via `project_id`.

#### Scenario: 在项目文件夹下保存并检索型号结果
- **WHEN** 新建项目记录并在其下写入一条含 `model_code` 和 `result_json` 的检测结果
- **THEN** 可按项目 ID 与型号编码检索到该检测结果快照；当项目不存在时外键约束拒绝脏写入。

### Requirement: 按国家/地区与行业筛选法规及规则
The storage layer MUST support importing regulation records with single or comma-separated `country_region` and `industry` tags, querying matching regulations by exact token membership, and storing rules with `substance_name`, `rule_mode` (`BLACKLIST`, `GROUP_SUM`, `WHITELIST`, `CONDITIONAL`), `limit_value`, `limit_unit`, and optional `scope`.

#### Scenario: 跨国家与跨行业法规精准过滤
- **WHEN** 库中同时存在不同国家与行业（如 `CN`/`胶粘剂` 与 `EU`/`电子电气,鞋服纺织`）的法规及其规则
- **THEN** 按指定国家与行业令牌查询时仅返回精确包含对应标签的法规及关联规则（含 `substance_name`、`rule_mode`、`limit_value`、`limit_unit`、`scope`），不发生子串误匹配且核心源码无具体法规硬编码。

#### Scenario: 多机制真实法规样本试装验证
- **WHEN** 通过仓储接口写入分别覆盖单项限值（`ppm`）、条件限制（`CONDITIONAL`）、分级多项加和（`AfPS` 类）与体积浓度单位（`g/L`）的样本规则
- **THEN** 全部样本规则无需改动核心源码即可正常入库、按法规检索与回读，`CHECK` 约束拒绝非法 `rule_mode`。

### Requirement: 法规列表摘要与动态分类聚合查询
The storage layer MUST provide `query_regulation_summaries` returning persisted regulation attributes paired with exact `COUNT(regulation_rules.id)` rule counts, supporting optional exact country/industry token matching and escaped keyword search across `code`, `name_zh`, `name_en`, and `version`, and MUST provide `list_regulation_facets` extracting deduplicated country and industry tokens dynamically from `regulations`.

#### Scenario: 聚合规则条目数与关键词转义过滤
- **WHEN** 对包含多国、多行业与不同规则数量的 SQLite 实例调用 `query_regulation_summaries` 与 `list_regulation_facets`
- **THEN** 返回每部法规精确的 `rule_count`（含 `0` 条规则法规），国家/行业维度列表无硬编码且按精确令牌去重输出，关键词检索支持模糊匹配且对 `%`/`_` 通配符安全转义。
