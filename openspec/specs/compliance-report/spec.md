# compliance-report Specification

## Purpose
定义多法规 CAS 合规基础核查报告的 L2 纯内存比对引擎（定性定量分流、四种规则模式处理、区间三态判定与同组/重复 CAS 累计警示）及桌面端交互展示、无损往返修改交互规范。

## Requirements

### Requirement: L2 纯函数多法规合规比对、定性定量分流与同组加和警示
The L2 report engine (`core::report`) MUST provide `evaluate_compliance_report` and `evaluate_compliance_report_with_catalog` accepting validated `CasInputRow` inputs, IoC-injected `RegulationDetailResult` rule sets, and an optional `HashMap<String, CasNameMetadata>` substance dictionary map (`name_zh`, `name_en`, `aliases_zh`, `source`), performing pure in-memory matching across `(CAS row × Regulation)` without persistence or hardcoded regulation IDs: returning limit requirements (`CONTROLLED_QUALITATIVE`) when concentration is omitted; evaluating scalar/range/operator concentrations via `evaluate_concentration_limit` (`PASS`, `FAIL`, `RISK`) for quantitative rules; supporting `BLACKLIST`, `GROUP_SUM`, `WHITELIST` (`NOT_WHITELISTED` when unmatched), and `CONDITIONAL` (attaching scope review context); marking unhit blacklist entries cleanly as `NOT_LISTED` while still attaching resolved `substance_name_zh`, `substance_name_en`, `substance_aliases_zh`, and `substance_name_source` on every `ReportInputRowSummary` and `ComplianceCheckItem`; and computing per-regulation same-CAS and same-group combined intervals to emit `GroupAggregationWarning` entries when multiple rows aggregate toward or above the group threshold.

#### Scenario: 多法规混合定性定量、区间风险及同组超限累计核查
- **WHEN** 向 `evaluate_compliance_report` 传入包含无浓度定性行（`7439-92-1`）、区间超标风险行（`0.05-0.2 %` 对 `1000 ppm`）及两行同属一管控组（`GROUP_SUM` 各 `0.06 %` 加总超 `0.1 %`）的输入，并注入多部法规规则（含黑名单、组限值、条件限制与白名单规则）
- **THEN** 无浓度行返回限值要求（`CONTROLLED_QUALITATIVE`）；区间跨限值行判为 `RISK`（`存在超标风险`）；单行各自合规但合并区间为 `1200 ppm` 的同组行触发 `FAIL` 级别同组累计参考警示；白名单未命中判为 `NOT_WHITELISTED`；全过程不写入 SQLite。

#### Scenario: 未受控 CAS 与已受控 CAS 均解析展示中文名称及英文参考
- **WHEN** 报告评估同时包含未列入受控清单的工业溶剂 CAS（如 `64742-95-6`、`7732-18-5`）和受控 CAS 并注入离线/交叉法规字典
- **THEN** 报告中无论是命中受控项还是 `NOT_LISTED` 未受控项，均稳定返回对应的 `substance_name_zh`（如 `轻芳烃溶剂石脑油(石油)`、`水`）与来源标识。

#### Scenario: 报告返回常见工业中文别名且不污染标准主名
- **WHEN** 向 `evaluate_compliance_report_with_catalog` 传入 `108-01-0`（标准中文名 `2-(二甲氨基)乙醇`，伴随常见别名 `N,N-二甲基乙醇胺；二甲基乙醇胺；地亚诺`）与 `7732-18-5`（`水`，无额外别名）
- **THEN** 两类 CAS 均保留对应 `substance_name_zh` 且 `108-01-0` 同时带回 `substance_aliases_zh`，`7732-18-5` 的 `substance_aliases_zh` 为空。

### Requirement: 互动式基础核查报告工作台与无损往返修改
The frontend report workspace (`ComplianceReportView`) MUST render three clear layers after clicking `开始检测` in `CasCheckView`: a compact top summary strip (overall verdict, counts for fail/risk/qualitative/pass, `全部`/`仅超标与风险`/`仅命中受控` quick filters, `按法规查看` / `按物质汇总` dual view switch, and `返回修改 CAS` / `重选法规` actions), a non-blocking same-group/duplicate aggregation warning panel when triggered, and expandable per-regulation or per-CAS tables (`table-layout: fixed` proportional column allocation scaling smoothly across default ~1000px+ and widescreen viewports without clipping right-hand outcome columns) displaying resolved primary Chinese substance names, compact secondary common-alias hints (`常用名：...` when distinct aliases exist, without extra noise when none exist), complete hover tooltips (aliases, English name, and provenance), inline online lookup (`Wikidata`/`PubChem`) for uncatalogued CAS, and hover-reveal `改名` / `补充中文名` (preserving underlying aliases while elevating custom names as `MANUAL`)—without dropping user rows or checked regulations upon returning to the input stage.

#### Scenario: 生成报告、切换双视角、过滤问题项并返回保留修改
- **WHEN** 用户点击弹窗 `开始检测` 生成基础核查报告后，分别切换 `仅超标与风险` 过滤、切换 `按物质汇总` 视角，随后点击 `返回修改 CAS`
- **THEN** 报告正确展示每条 CAS 的中文名称、总判定、分项统计、同组累计提醒与未命中受控说明；过滤与双视角即时响应；返回录入界面时所有原 CAS 行、含量、备注与先前勾选法规保持完好，且无原始配方持久化写入。

#### Scenario: 方案 A 在报告中同时呈示权威主名与常用俗称并支持无损改名
- **WHEN** 用户检测 `108-01-0`、`111-76-2`、`7732-18-5` 并打开合规报告，将鼠标悬停在中文名称列并对其一物质执行 `改名`
- **THEN** 有别名的物质主行显示标准中文名并在下方紧凑呈现前 1–2 个工业常用名（如 `常用名：N,N-二甲基乙醇胺 / 二甲基乙醇胺`），悬停显示完整别名与来源；`7732-18-5` 保持干净单行；人工改名保存后保留原有离线别名列表不丢失且立即同步回输入表与报告双视角。

#### Scenario: 报告双视角表格在窄窗与宽屏间等比例适配不溢流
- **WHEN** 用户在默认 `1000px` 左右宽度及最大化宽屏之间切换查看「按法规查看」与「按物质汇总」报告表格
- **THEN** 两种视角的各列随窗口宽度等比例协同伸缩，左侧与右侧结论列完整同屏显示且不挤压长字段变形。
