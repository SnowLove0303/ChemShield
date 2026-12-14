# compliance-report Specification

## Purpose
定义多法规 CAS 合规基础核查报告的 L2 纯内存比对引擎（定性定量分流、四种规则模式处理、区间三态判定与同组/重复 CAS 累计警示）及桌面端交互展示、无损往返修改交互规范。

## Requirements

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

### Requirement: 互动式基础核查报告工作台与无损往返修改
The frontend report workspace (`ComplianceReportView`) MUST render three clear layers after clicking `开始检测` in `CasCheckView`: a compact top summary strip with concise controls (`返回`, `重选法规`, `全部`/`仅警示/超标`/`仅受控`, `按法规`/`按物质`, and tight KPI labels including `受限警示` counts without decorative dots), a distilled same-group/duplicate aggregation warning panel, and expandable per-regulation or per-CAS tables (`table-layout: fixed` proportional column allocation scaling cleanly without decorative `#` prefixes or inline `●` dots, vertically centered rows via `vertical-align: middle`, and horizontally centered short fields/headers—`序号`, `CAS 号`, `原料 / 备注`, `录入含量`, `法规限值`, `国家 · 行业`—while keeping multi-line substance names, matched group names, and outcome notes left-aligned) displaying resolved primary Chinese substance names, compact secondary common-alias hints (`常用名：...`), hover tooltips, inline online lookup, hover-reveal `改名`/`补充中文名`, and—for every restricted-list or alert row (`FAIL`, `RISK`, `REVIEW_REQUIRED`, `NOT_WHITELISTED`, `CONTROLLED_QUALITATIVE`, `RESTRICTED_WARN`)—an explicit amber/red highlight plus one concise inline warning explanation visible directly in the cell while leaving `未受控` rows quiet, without dropping user rows or checked regulations upon returning to the input stage.

#### Scenario: 生成报告、切换双视角、过滤问题项并返回保留修改
- **WHEN** 用户点击弹窗 `开始检测` 生成基础核查报告后，分别切换 `仅警示/超标` 过滤、切换 `按物质` 视角，随后点击 `返回`
- **THEN** 报告正确展示每条 CAS 的中文名称、精简状态短词、同组累计提醒与受限行内说明；过滤保留所有超标与受限警示行，双视角即时响应；返回录入界面时所有原 CAS 行、含量、备注与先前勾选法规保持完好，且无原始配方持久化写入。

#### Scenario: 方案 A 在报告中同时呈示权威主名与常用俗称并支持无损改名
- **WHEN** 用户检测 `108-01-0`、`111-76-2`、`7732-18-5` 并打开合规报告，将鼠标悬停在中文名称列并对其一物质执行 `改名`
- **THEN** 有别名的物质主行显示标准中文名并在下方紧凑呈现前 1–2 个工业常用名（如 `常用名：N,N-二甲基乙醇胺 / 二甲基乙醇胺`），悬停显示完整别名与来源；`7732-18-5` 保持干净单行；人工改名保存后保留原有离线别名列表不丢失且立即同步回输入表与报告双视角。

#### Scenario: 报告双视角表格在窄窗与宽屏间等比例适配不溢流
- **WHEN** 用户在默认 `1000px` 左右宽度及最大化宽屏之间切换查看「按法规」与「按物质」报告表格
- **THEN** 两种视角的各列随窗口宽度等比例协同伸缩，左侧与右侧结论列完整同屏显示且不挤压长字段变形。

#### Scenario: 报告极简短词与零多余行内解释减负
- **WHEN** 报告中同时出现 `RISK`、`NOT_LISTED` 结论及同组提醒横幅
- **THEN** 结论列仅呈现短词 `待核实` 与 `未受控`（不含 `●` 圆点），未受控行保持单行无多余解释，而受限命中行直接展示精简一行说明且同组提醒横幅与按物质汇总头不堆砌 `#` 符号与长句方法说明。

#### Scenario: 报告对受限清单命中行直接呈现警示底色与精简说明
- **WHEN** 报告中同时出现 `RESTRICTED_WARN`（受限未超限）、`RISK`（待核实）与 `NOT_LISTED`（未受控）行
- **THEN** `RESTRICTED_WARN` 与 `RISK` 行均显示琥珀色左竖线警示底色并在结论下方直接显示一行简明说明，`NOT_LISTED` 行保持安静单行 `未受控`。

#### Scenario: 方案 A 垂直居中与短列水平居中保持多行行重心均衡
- **WHEN** 报告行右侧 `核查结论` 包含多行管控说明与条件文本
- **THEN** 整行单元格垂直居中对齐，`序号`、`CAS 号`、`原料 / 备注`、`录入含量` 与 `法规限值` 列连同表头水平居中，而 `中文名称`、`命中物质` 与 `核查结论` 多行文本维持左对齐。

### Requirement: 独立可调用合规检测 API（命令行 JSON 与本地 HTTP REST 双形态同源支持）
The system MUST expose an L3 shared evaluation service (`domain::report_service`) reused identically by both the desktop Tauri shell and a standalone API binary (`chemshield_api`), supporting querying available regulations, selecting regulations dynamically by ID, code, or `All`, accepting structured `CasInputRow` inputs (`cas_no`, `content_raw`, `unit`, `material_note`), and returning the complete `ComplianceReport` payload (with resolved Chinese/English catalog names, common aliases, per-regulation rule verdicts, and group aggregation warnings) via both one-shot CLI JSON commands (`regulations`, `check`) and a loopback HTTP REST API (`serve`: `GET /api/health`, `GET /api/regulations`, `POST /api/check`) without duplicating L2 compliance rules.

#### Scenario: 通过命令行 JSON 与本地 HTTP API 对指定 CAS 与全量法规发起检测并获取完整报告
- **WHEN** 调用方通过 `chemshield_api check --all` 或向 `chemshield_api serve` 发送 `GET /api/regulations` 与 `POST /api/check`（传入 `7440-43-9` `150 ppm` 与 `117-81-7` `600 ppm` 并指定全选全部法规）
- **THEN** API 正确列出全部 5 部在库法规，准确返回含完整中英文名称、各法规逐条超标/受限警示/限用条件及明细说明的结构化 `ComplianceReport` JSON，结果与桌面 UI 引擎判定 100% 一致。

### Requirement: Decisive Compliance Verdicts and Source Document Retrieval
The compliance report engine MUST emit decisive `FAIL` outcomes when a caller's active `ScenarioProfile` explicitly matches a zero-tolerance scenario prohibition and concentration is above zero, and the service layer MUST expose read/search access to stored authoritative regulation source documents.

#### Scenario: Explicit scenario match on scenario ban produces FAIL
- **WHEN** a user supplies a `ScenarioProfile` that explicitly matches all tagged dimensions of a zero-tolerance scenario-ban rule and the substance concentration exceeds 0 ppm
- **THEN** the evaluator emits `CheckOutcome::Fail` rather than `CheckOutcome::ReviewRequired`.

#### Scenario: Agent MCP / API queries stored authoritative source documents
- **WHEN** a caller invokes `get_regulation_source_docs` or `search_regulation_source_docs` via Rust domain API, CLI, or HTTP
- **THEN** the service returns matching authoritative source document sections and official citations from SQLite without exposing raw full-text clutter in the desktop UI.

### Requirement: Concrete Exposure/Release Thresholds in Verdicts and Library
Compliance verdicts and regulation detail tables MUST display the concrete `limit_text` threshold (when `limit_value` is null) alongside full applicable condition detail so users can immediately inspect exact exposure or release limits.

#### Scenario: Prop 65 verdict displays exact NSRL and MADL values
- **WHEN** a substance listed under California Proposition 65 with `limit_text = "NSRL 310 ug/day; MADL 410 ug/day"` is evaluated
- **THEN** both the report limit display and explanation include `NSRL 310 ug/day; MADL 410 ug/day` rather than only a generic label.

### Requirement: Granular Audience Scenario Selector and Report Folding Controls
The regulation picker modal SHALL provide a 6-level granular `适用对象` dropdown and aligned `产品领域` dropdown without isolated contact checkboxes, and the compliance report view (by-regulation mode) SHALL provide a single toggle button (`全部展开` / `全部折叠`) plus a helper action (`仅展开受控项`) that expands only regulations with controlled hits.

#### Scenario: User filters scenario and toggles regulation section folding
- **WHEN** the user selects a granular audience profile and runs a multi-regulation check
- **THEN** the report allows toggling all regulation sections expanded or collapsed via a single button and expanding only controlled regulations via `仅展开受控项`.

### Requirement: Clean Compliance Report Columns Without Material Remark Clutter
The compliance report tables SHALL omit the standalone `原料 / 备注` column to maximize horizontal readability for `中文名称`, `法规限值`, and `核查结论`, while the CAS input table retains an optional `原料名` column populated with concise material names during batch paste.

#### Scenario: Compliance report renders without standalone material remark column
- **WHEN** a compliance report is displayed in by-regulation or by-substance mode
- **THEN** the table omits the `原料 / 备注` column and dedicates full horizontal space to substance name, limits, and verdicts.

### Requirement: One-Click Compliance Report Export (Excel & PDF)
The compliance report workspace (`ComplianceReportView`) and archived evaluation detail view (`ProjectRecordsView`) MUST provide one-click export to both multi-sheet Excel (`.xlsx`) workbooks and A4 formatted Chinese PDF (`.pdf`) reports via native OS save dialogs (with browser download/print fallback in non-desktop runtimes), projecting both live reports and archived snapshots (full or sanitized) through a single L3 normalizer with user-selectable export scope (`全部明细` or `仅受控与警示项`).

#### Scenario: Exporting a multi-regulation compliance report to Excel and PDF
- **WHEN** a user views a live compliance report (or an archived evaluation snapshot) and chooses to export as Excel (`.xlsx`) or PDF (`.pdf`) with either full rows or controlled/issue rows only
- **THEN** the Excel workbook contains structured sheets for overview summary, per-substance overview, per-regulation itemized verdicts, and group aggregation warnings matching UI counts 1:1, and the PDF report renders clean CJK typography with zero text truncation or corrupted glyphs.

### Requirement: Explicit Missing-CAS Risk Disclosure in Compliance Reports & Exports
The compliance report engine (`core::report`), project archive snapshots (`project_service`), desktop report views, and Excel/PDF exporters MUST evaluate `CasSubjectKind::Undisclosed` ingredients deterministically as `CheckOutcome::MissingCas` (`缺 CAS 待核实`), tally `missing_cas_count`, escalate overall verdict away from `Pass` (`存在缺 CAS 待核实项`) when no stricter failure exists, render an explicit warning callout listing undisclosed ingredients, and include the exact `缺 CAS 待核实` status and explanation in `.xlsx` and `.pdf` exports while evaluating all valid numeric CAS rows normally.

#### Scenario: Reporting and exporting a formulation containing trade-secret ingredients alongside clean CAS entries
- **WHEN** a formulation containing `封闭型脂肪族聚异氰酸酯` (`商业机密`, `35-45 %`) and safe solvent `7732-18-5` (`55-65 %`) is evaluated, archived, and exported to Excel/PDF
- **THEN** `7732-18-5` receives its normal regulatory verdict, `商业机密` renders and exports as `缺 CAS 待核实` with explicit missing-CAS guidance, and the overall verdict warns of undisclosed CAS components rather than reporting `未见超标`.

### Requirement: Action-Specific Regulatory Mechanism Display Without Irrelevant Training Labels
Compliance reports, exports, and regulation detail views SHALL render `PERMIT_AND_FILING` as `许可与备案监管`, `OCCUPATIONAL_CONTROL` as `职业防护控制`, and `LABEL_AND_USE` as `标签与使用规范`, with matching action prefixes (`须落实法定许可、备案及台账管理`, `须落实职业暴露防护与限值管理`, `须落实工业使用包装警示与合规规范`) driven from a single SSOT formatter, while preserving Entry 74 training details inside the rule scope text.

#### Scenario: Precursor filing and TSCA NMP rules do not display unrelated training wording
- **GIVEN** a chemical hit on China Second-Class Precursor Acetone/Acetic Anhydride (`PERMIT_AND_FILING`) and US TSCA NMP (`OCCUPATIONAL_CONTROL`)
- **WHEN** rendered in compliance report, regulation detail, or exported reports
- **THEN** the items display `许可与备案监管` and `职业防护控制` respectively without showing `工艺/培训要求`

### Requirement: Browser HTTP Compliance Screening API and Zero-Retention Static Host
The standalone server `chemshield_api` SHALL support seeding general built-in regulations and the CAS catalog from `schemas/` into an isolated `--data-dir` (without enterprise docs or project history), expose read-only screening endpoints (`GET /api/regulations` with facets, `POST /api/cas/validate`, read-only `POST /api/cas/resolve-names`, and `POST /api/check`), and safely serve static Web frontend bundles via `--web-dir` with canonical path-traversal rejection.

#### Scenario: Web visitor runs full CAS check from browser with zero server retention
- **GIVEN** `chemshield_api serve --data-dir <clean_dir> --web-dir dist-web` started on a clean directory
- **WHEN** a browser visitor pastes formulas or drops an SDS file, validates CAS rows via `/api/cas/validate`, fetches catalog names via `/api/cas/resolve-names`, selects regulations from `/api/regulations`, and runs `/api/check`
- **THEN** full compliance outcomes (including `MISSING_CAS` alerts) are returned and exportable as `.xlsx` or printable PDF in-browser, while the server writes zero user project records, zero uploaded files, and zero missing-CAS telemetry
