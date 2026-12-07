## MODIFIED Requirements

### Requirement: 结构化 CAS 输入工作台与多法规多选准备区
The `CAS输入与核查报告` secondary tab MUST keep the main stage focused strictly on the structured editable CAS input table (`序号`, `CAS 号`, `含量(选填)`, `单位`, `备注(选填)`, `输入检测状态`, `操作`) backed by `validate_cas_inputs` and its concise text-only primary action button (`下一步`, without trailing arrow icons), MUST open a modal regulation-selection dialog (`选择比对法规`) driven dynamically by `list_regulations` (supporting country/industry filtering, multi-select checkboxes, select-all/clear, Esc/cancel without losing input state, and a pending CAS check summary) only when clicking `下一步` after CAS validation passes, and MUST require at least one selected regulation before clicking `开始检测` without persisting raw formula inputs.

#### Scenario: 逐行结构化录入、实时校验反馈与多法规勾选联动
- **WHEN** 用户在 `CAS输入与核查报告` 页增删编辑行、输入合法或异常 CAS 及选填含量，再点击纯文字 `下一步` 按钮打开法规选择弹窗筛选并多选勾选目标法规后点击 `开始检测`
- **THEN** 主页保持纯净全高录表且不常驻法规选择面板，每行实时反馈清晰体检状态；当存在报错或无有效 CAS 时无法推进；弹窗支持按国家/行业多选法规及 `Esc`/取消返回并保留数据，勾选并点击 `开始检测` 后正式提交进入检测阶段。
