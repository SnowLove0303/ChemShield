## MODIFIED Requirements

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
