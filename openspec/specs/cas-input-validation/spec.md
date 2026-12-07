# cas-input-validation Specification

## Purpose
定义「CAS 输入与核查报告」第一阶段的 L2 纯函数 CAS 批量校验、重复检测、可选含量单位换算与定性/定量分流，以及桌面端结构化录入工作台与多法规多选交互规范。

## Requirements

### Requirement: L2 纯函数 CAS 批量校验、重复检测与定性/定量分流
The L2 core module (`core::cas`) MUST provide `validate_cas_batch` accepting structured rows (`row_id`, `cas_no`, optional `content_raw`, `unit`, optional `material_note`) and returning normalized results covering standard CAS check-digit arithmetic, duplicate canonical CAS warnings across rows, non-negative finite concentration validation (`%`, `ppm`, `mg/kg` normalized to `ppm`, rejecting values above `100%` / `1,000,000 ppm`), and assessment mode classification (`QUALITATIVE` when concentration is omitted; `QUANTITATIVE` when valid concentration is provided), with zero persistence or business-regulation literals.

#### Scenario: 合法 CAS、校验位错号、重复 CAS 与定性/定量分流检验
- **WHEN** 向 `validate_cas_batch` 传入同时包含全角合法 CAS 含 `%` 浓度（如 `７４３９－９２－１` + `0.05%`）、末位校验位错误 CAS（如 `7439-92-2`）、重复 CAS 与无浓度定性行（如 `117-81-7`）的输入表
- **THEN** 合法行规范化为 `7439-92-1` 并折算为 `500 ppm`（`QUANTITATIVE`）；无浓度合法行判为 `QUALITATIVE`（后续仅返回限值要求）；错位行判为 `ERROR`；重复行标记 `is_duplicate = true`（`WARNING`）且全流程零持久化写入。

### Requirement: 结构化 CAS 输入工作台与多法规多选准备区
The `CAS输入与核查报告` secondary tab MUST keep the main stage focused strictly on the structured editable CAS input table (`序号`, `CAS 号`, `含量(选填)`, `单位`, `备注(选填)`, `输入检测状态`, `操作`) backed by `validate_cas_inputs` and its concise text-only primary action button (`下一步`, without trailing arrow icons), MUST open a modal regulation-selection dialog (`选择比对法规`) driven dynamically by `list_regulations` (supporting country/industry filtering, multi-select checkboxes, select-all/clear, Esc/cancel without losing input state, and a pending CAS check summary) only when clicking `下一步` after CAS validation passes, and MUST require at least one selected regulation before clicking `开始检测` without persisting raw formula inputs.

#### Scenario: 逐行结构化录入、实时校验反馈与多法规勾选联动
- **WHEN** 用户在 `CAS输入与核查报告` 页增删编辑行、输入合法或异常 CAS 及选填含量，再点击纯文字 `下一步` 按钮打开法规选择弹窗筛选并多选勾选目标法规后点击 `开始检测`
- **THEN** 主页保持纯净全高录表且不常驻法规选择面板，每行实时反馈清晰体检状态；当存在报错或无有效 CAS 时无法推进；弹窗支持按国家/行业多选法规及 `Esc`/取消返回并保留数据，勾选并点击 `开始检测` 后正式提交进入检测阶段。
