## MODIFIED Requirements
### Requirement: 精简 5 表 SQLite 结构与零配方明细持久化
The storage layer MUST create and migrate exactly five core tables (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`), MUST include and idempotently migrate the `updated_at` and nullable `profile_json` columns on `regulations` for tracking modification timestamps and standardized regulation profile metadata, MUST automatically refresh `regulations.updated_at` via repository writes and SQLite triggers whenever regulation metadata or rules are added, updated, or deleted, and MUST NOT persist raw formula ingredient lists or component concentrations.

#### Scenario: 数据库初始化建表成功
- **WHEN** 在空数据库文件、历史旧库或内存 SQLite 实例上执行初始化迁移，并增删改法规及其下属规则
- **THEN** 5 张表、`regulations.updated_at` 与 `regulations.profile_json` 列、对应主键/外键/索引与 `regulation_rules` 触发表更新的触发器全部幂等生效；任意法规或规则的添加与变更均自动更新对应 `regulations.updated_at`。

### Requirement: 法规列表摘要与动态分类聚合查询
The storage layer MUST provide `query_regulation_summaries` returning persisted regulation attributes (including `updated_at` and parsed optional `profile`) paired with exact `COUNT(regulation_rules.id)` rule counts, supporting optional exact country/industry token matching and escaped keyword search across `code`, `name_zh`, `name_en`, and `version`, MUST provide `list_regulation_facets` extracting deduplicated country and industry tokens dynamically from `regulations`, and MUST provide `query_regulation_detail` returning regulation metadata (with `profile`), linked substance groups, and filtered rule details joined with group names.

#### Scenario: 聚合规则条目数与关键词转义过滤
- **WHEN** 对包含多国、多行业、异构 `profile` 元数据与不同规则数量的 SQLite 实例调用 `query_regulation_summaries`、`list_regulation_facets` 与 `query_regulation_detail`
- **THEN** 返回每部法规精确的 `rule_count`（含 `0` 条规则法规）、非空 `updated_at` 与准确反序列化的 `profile`（缺省包优雅返回 `None`），国家/行业维度列表无硬编码且按精确令牌去重输出，详情查询支持按组别、管控模式与安全转义关键词过滤并完整带出所属组别名称。
