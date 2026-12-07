## MODIFIED Requirements

### Requirement: 互动式基础核查报告工作台与无损往返修改
The frontend report workspace (`ComplianceReportView`) MUST render three concise layers after clicking `开始检测` in `CasCheckView`: a compact top summary strip (overall verdict, counts for fail/risk/qualitative/pass, `全部`/`仅超标与风险`/`仅命中受控` quick filters, `按法规查看` / `按物质汇总` dual view switch, and `返回修改 CAS` / `重选法规` actions), a non-blocking same-group/duplicate aggregation warning panel when triggered, and expandable per-regulation or per-CAS tables distilled free of redundant explanatory prose—displaying clean single-line `中文名称` (with English/source in hover tooltip, hover-only edit link, and inline online/manual fallback only when missing), concise `核查结论` retaining sub-notes strictly for non-obvious risks/scope conditions, and matching limits/groups—without dropping user rows or checked regulations upon returning to the input stage.

#### Scenario: 生成报告、切换双视角、过滤问题项并返回保留修改
- **WHEN** 用户点击弹窗 `开始检测` 生成基础核查报告后，分别切换 `仅超标与风险` 过滤、切换 `按物质汇总` 视角，随后点击 `返回修改 CAS`
- **THEN** 报告精简展示每条 CAS 的中文名称与核心结论，无重复啰嗦说明文字，总判定、同组累计提醒及过滤/双视角正常联动；返回录入界面时所有原 CAS 行、含量、备注与先前勾选法规保持完好，且无原始配方持久化写入。
