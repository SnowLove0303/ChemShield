## ADDED Requirements
### Requirement: 法规列表摘要与动态分类聚合查询
The storage layer MUST provide `query_regulation_summaries` returning persisted regulation attributes paired with exact `COUNT(regulation_rules.id)` rule counts, supporting optional exact country/industry token matching and escaped keyword search across `code`, `name_zh`, `name_en`, and `version`, and MUST provide `list_regulation_facets` extracting deduplicated country and industry tokens dynamically from `regulations`.

#### Scenario: 聚合规则条目数与关键词转义过滤
- **WHEN** 对包含多国、多行业与不同规则数量的 SQLite 实例调用 `query_regulation_summaries` 与 `list_regulation_facets`
- **THEN** 返回每部法规精确的 `rule_count`（含 `0` 条规则法规），国家/行业维度列表无硬编码且按精确令牌去重输出，关键词检索支持模糊匹配且对 `%`/`_` 通配符安全转义。
