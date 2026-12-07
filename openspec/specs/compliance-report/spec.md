# compliance-report Specification

## Purpose
定义多法规 CAS 合规基础核查报告的 L2 纯内存比对引擎（定性定量分流、四种规则模式处理、区间三态判定与同组/重复 CAS 累计警示）及桌面端交互展示、无损往返修改交互规范。

## Requirements

### Requirement: L2 纯函数多法规合规比对、定性定量分流与同组加和警示
The L2 report engine (`core::report`) MUST provide `evaluate_compliance_report` accepting validated `CasInputRow` inputs and IoC-injected `RegulationDetailResult` rule sets, performing pure in-memory matching across `(CAS row × Regulation)` without persistence or hardcoded regulation IDs: returning limit requirements (`CONTROLLED_QUALITATIVE`) when concentration is omitted; evaluating scalar/range/operator concentrations via `evaluate_concentration_limit` (`PASS`, `FAIL`, `RISK`) for quantitative rules; supporting `BLACKLIST`, `GROUP_SUM`, `WHITELIST` (`NOT_WHITELISTED` when unmatched), and `CONDITIONAL` (attaching scope review context); marking unhit blacklist entries cleanly as `NOT_LISTED`; and computing per-regulation same-CAS and same-group combined intervals to emit `GroupAggregationWarning` entries when multiple rows aggregate toward or above the group threshold.

#### Scenario: 多法规混合定性定量、区间风险及同组超限累计核查
- **WHEN** 向 `evaluate_compliance_report` 传入包含无浓度定性行（`7439-92-1`）、区间超标风险行（`0.05-0.2 %` 对 `1000 ppm`）及两行同属一管控组（`GROUP_SUM` 各 `0.06 %` 加总超 `0.1 %`）的输入，并注入多部法规规则（含黑名单、组限值、条件限制与白名单规则）
- **THEN** 无浓度行返回限值要求（`CONTROLLED_QUALITATIVE`）；区间跨限值行判为 `RISK`（`存在超标风险`）；单行各自合规但合并区间为 `1200 ppm` 的同组行触发 `FAIL` 级别同组累计参考警示；白名单未命中判为 `NOT_WHITELISTED`；全过程不写入 SQLite。

### Requirement: 互动式基础核查报告工作台与无损往返修改
The frontend report workspace (`ComplianceReportView`) MUST render three clear layers after clicking `开始检测` in `CasCheckView`: a compact top summary strip (overall verdict, counts for fail/risk/qualitative/pass, `全部`/`仅超标与风险`/`仅命中受控` quick filters, `按法规查看` / `按物质汇总` dual view switch, and `返回修改 CAS` / `重选法规` actions), a non-blocking same-group/duplicate aggregation warning panel when triggered, and expandable per-regulation or per-CAS tables showing input values, converted bounds, matched rule groups/limits/conditions, and outcome status without dropping user rows or checked regulations upon returning to the input stage.

#### Scenario: 生成报告、切换双视角、过滤问题项并返回保留修改
- **WHEN** 用户点击弹窗 `开始检测` 生成基础核查报告后，分别切换 `仅超标与风险` 过滤、切换 `按物质汇总` 视角，随后点击 `返回修改 CAS`
- **THEN** 报告正确展示总判定、分项统计、同组累计提醒与未命中受控说明；过滤与双视角即时响应；返回录入界面时所有原 CAS 行、含量、备注与先前勾选法规保持完好，且无原始配方持久化写入。
