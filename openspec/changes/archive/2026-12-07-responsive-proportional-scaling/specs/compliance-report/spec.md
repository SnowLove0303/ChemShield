## MODIFIED Requirements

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
