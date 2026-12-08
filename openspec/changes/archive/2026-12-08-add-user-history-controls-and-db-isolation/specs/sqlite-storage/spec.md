## MODIFIED Requirements

### Requirement: 精简 5 表 SQLite 结构与零配方明细持久化
The storage layer MUST create and migrate exactly five core tables (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`), MUST include and idempotently migrate the `updated_at` and nullable `profile_json` columns on `regulations` for tracking modification timestamps and standardized regulation profile metadata, MUST automatically refresh `regulations.updated_at` via repository writes and SQLite triggers whenever regulation metadata or rules are added, updated, or deleted, and MUST initialize clean isolated per-OS-user / per-workspace SQLite databases on fresh installations from bundled read-only `schemas/` without sharing pre-populated user databases across machines or users, while persisting complete user-archived evaluation inputs solely in the user's own local database when explicitly enabled by the local archive toggle.

#### Scenario: 数据库初始化建表成功
- **WHEN** 在空数据库文件、历史旧库或内存 SQLite 实例上执行初始化迁移，并增删改法规及其下属规则
- **THEN** 5 张表、`regulations.updated_at` 与 `regulations.profile_json` 列、对应主键/外键/索引与 `regulation_rules` 触发表更新的触发器全部幂等生效；任意法规或规则的添加与变更均自动更新对应 `regulations.updated_at`。

#### Scenario: 新环境首启自动初始化洁净库且同机多工作区严格隔离
- **WHEN** 在全新环境首次启动应用，或在同机创建并切换至另一独立个人工作区库
- **THEN** 新库自动从只读 `schemas/` 初始化全部 5 张表与法规规则，项目与检测历史严格为 `0` 且不同工作区之间的用户数据 100% 物理隔离互不可见。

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
