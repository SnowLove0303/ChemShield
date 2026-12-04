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
The storage layer MUST support importing regulation records and querying active regulations and their linked rules/groups by `country_region` and `industry`.

#### Scenario: 跨国家与跨行业法规精准过滤
- **WHEN** 库中同时存在不同国家与行业（如 `CN`/`胶粘剂` 与 `EU`/`鞋服纺织`）的法规及其规则
- **THEN** 按指定国家与行业查询时仅返回匹配的法规及对应规则（含 `rule_mode`、`limit_ppm`、`scope` 与关联 `substance_groups`），不串台且核心源码无具体法规硬编码。
