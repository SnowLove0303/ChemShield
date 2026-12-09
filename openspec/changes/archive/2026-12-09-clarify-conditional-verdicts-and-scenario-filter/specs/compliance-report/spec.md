## MODIFIED Requirements

### Requirement: L2 纯函数多法规合规比对、定性定量分流与同组加和警示
The L2 report engine (`core::report`) MUST provide `evaluate_compliance_report`, `evaluate_compliance_report_with_catalog`, and scenario-aware evaluation accepting validated `CasInputRow` inputs, IoC-injected `RegulationDetailResult` rule sets (carrying optional L1 `control_type` and `applicable_tags`), an optional `HashMap<String, CasNameMetadata>` substance dictionary map (`name_zh`, `name_en`, `aliases_zh`, `source`), and an optional `ScenarioProfile` (`audience`, `sectors`, `contacts`), performing pure in-memory matching across `(CAS row × Regulation)` without persistence or hardcoded regulation IDs: returning limit requirements (`CONTROLLED_QUALITATIVE`) when concentration is omitted; evaluating scalar/range/operator concentrations via `evaluate_concentration_limit` (`FAIL`, `RISK`, or `RESTRICTED_WARN` for any non-whitelist restricted-list match even when below the numeric threshold, while preserving `PASS` exclusively for permitted `WHITELIST` matches); resolving rules whose `applicable_tags` are disjoint from an active user `ScenarioProfile` as `NOT_APPLICABLE` (`场景不适用`) without inflating fail/risk/review counts; evaluating applicable `CONDITIONAL` rules without a scalar bulk threshold (`limit_value = None`) as `REVIEW_REQUIRED` with direct, control-type-driven plain Chinese explanations (distinguishing `SCENARIO_BAN`, `EXPOSURE_LABEL`, `TIERED_LIMIT`, `CUSTOMER_LIST`, `TRAINING_OR_PROCESS`) rather than vague boilerplate; aggregating cross-CAS `GroupAggregationWarning` strictly for applicable rules belonging to `GROUP_SUM` mode or `ELEMENT` group kind while still preserving same-CAS multi-row duplicate aggregation (`duplicate_cas_hits`) across all restricted groups; supporting `BLACKLIST`, `GROUP_SUM`, `WHITELIST`, and `CONDITIONAL` rules; attaching explicit concise warning explanations (`explanation`), `control_type`, and `outcome_label` (`超标`, `待核实`, `限用条件`, `未在白名单`, `受控`, `受限警示`, `达标`, `场景不适用`, `未受控`) alongside resolved `substance_name_zh`, `substance_name_en`, `substance_aliases_zh`, and `substance_name_source` on every item; tracking `warn_count` and `not_applicable_count` in summaries; and emitting distilled `GroupAggregationWarning` messages when multiple rows aggregate toward or above the group threshold.

#### Scenario: 多法规混合定性定量、区间风险及同组超限累计核查
- **WHEN** 向 `evaluate_compliance_report` 传入包含无浓度定性行（`7439-92-1`）、区间超标风险行（`0.05-0.2 %` 对 `1000 ppm`）及两行同属一管控组（`GROUP_SUM` 各 `0.06 %` 加总超 `0.1 %`）的输入，并注入多部法规规则（含黑名单、组限值、条件限制与白名单规则）
- **THEN** 无浓度行返回限值要求（`CONTROLLED_QUALITATIVE`）；区间跨限值行判为 `RISK`（`待核实`）；受限清单未超限单行判为 `RESTRICTED_WARN`（`受限警示`并带管控说明）而同组两行合并区间 `1200 ppm` 仍触发 `FAIL` 级别同组累计警示；白名单未命中判为 `NOT_WHITELISTED`、白名单命中判为 `PASS`；全过程不写入 SQLite。

#### Scenario: 未受控 CAS 与已受控 CAS 均解析展示中文名称及英文参考
- **WHEN** 报告评估同时包含未列入受控清单的工业溶剂 CAS（如 `64742-95-6`、`7732-18-5`）和受控 CAS 并注入离线/交叉法规字典
- **THEN** 报告中无论是命中受控项还是 `NOT_LISTED` 未受控项，均稳定返回对应的 `substance_name_zh`（如 `轻芳烃溶剂石脑油(石油)`、`水`）与来源标识。

#### Scenario: 报告返回常见工业中文别名且不污染标准主名
- **WHEN** 向 `evaluate_compliance_report_with_catalog` 传入 `108-01-0`（标准中文名 `2-(二甲氨基)乙醇`，伴随常见别名 `N,N-二甲基乙醇胺；二甲基乙醇胺；地亚诺`）与 `7732-18-5`（`水`，无额外别名）
- **THEN** 两类 CAS 均保留对应 `substance_name_zh` 且 `108-01-0` 同时带回 `substance_aliases_zh`，`7732-18-5` 的 `substance_aliases_zh` 为空。

#### Scenario: 命中受限清单但未达到限值时仍触发受限警示与管控说明
- **WHEN** 向 `evaluate_compliance_report` 传入受限黑名单物质 `7439-92-1`（含量 `0.01 %` 即 `100 ppm`，低于限值 `≤ 1000 ppm`）并与非受控溶剂 `108-01-0` 一同核查
- **THEN** `7439-92-1` 判为 `RESTRICTED_WARN`（`受限警示`）且返回含当前浓度与限值依据的精简管控说明，批次数 `warn_count` 递增且整体结论提示 `含受限物质（暂未超限）`；`108-01-0` 保持 `NOT_LISTED`（`未受控`）。

#### Scenario: 条件受限非质量限值规则与非加和分类组不再误判超标
- **WHEN** 向 `evaluate_compliance_report` 传入含正值浓度的两条不同物质（如 `Entry 77` 无质量限值 `CONDITIONAL` 规则对 `10 ppm` 实测值，以及同属 `kind = "GROUP"` 但限值分别为 `75 ppm` 与 `3000 ppm` 的 `BLACKLIST` 条目各 `50 ppm`）
- **THEN** 无质量限值的 `CONDITIONAL` 规则返回 `REVIEW_REQUIRED`（`限用条件`）而非按 `0 ppm` 判为 `FAIL`；同属分类 `GROUP` 的两条不同 `BLACKLIST` 物质各自通过且不触发跨 CAS `FAIL` 同组警示；同时 `GROUP_SUM`（如 `GRP_PBBS` / `Entry 51`）与 `ELEMENT`（如 `ELM_PB`）以及同 CAS 重复输入行（`duplicate_cas_hits`）继续正常触发加和警示。

#### Scenario: 基于 L1 管控类型直白表述与产品场景画像自动排除不适用条款
- **WHEN** 用户选择「工业/专业用途 + 涂料/油墨（不接触皮肤）」场景画像并核查同时命中消费品零售禁用条款（`audience:consumer`）、接触皮肤穿刺件条款（`contact:skin_contact`）、加州 65 暴露量标签条款（`EXPOSURE_LABEL`）与工业聚氨酯培训条款（`TRAINING_OR_PROCESS`）的物质
- **THEN** 消费品与接触皮肤条款自动判为 `NOT_APPLICABLE`（`场景不适用`）且不计入异常总数；暴露量标签与工业培训条款输出直白明确的合规判断依据，彻底消除“无单一质量限值 / 需核实适用条件”模糊套话。
