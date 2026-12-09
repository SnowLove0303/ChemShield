## MODIFIED Requirements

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
