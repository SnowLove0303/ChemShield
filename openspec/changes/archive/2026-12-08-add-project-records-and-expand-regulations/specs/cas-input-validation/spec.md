## MODIFIED Requirements

### Requirement: 结构化 CAS 输入工作台与多法规多选准备区
The `CAS输入与核查报告` secondary tab MUST keep the main stage focused strictly on the structured editable CAS input table (`序号`, `CAS 号`, `含量`, `单位`, `原料 / 备注`, `中文名称`, `状态`, `核算`, `操作`) backed by `validate_cas_inputs` and `resolve_cas_names` alongside compact optional project/model binding context (`未关联项目` temporary anonymous mode or bound `项目 · 配方/型号`) and its concise text-only primary action button (`下一步`)—automatically selecting all available regulations on initial load when no explicit manual selection exists (including when regulation count exceeds 5), pre-populating bound project/model metadata and prior selected regulations when launched from `项目记录`, and allowing one-click archiving of the Option-B sanitized conclusion snapshot (excluding raw concentrations) from `ComplianceReportView` into `项目记录` without leaving raw formula component concentrations persisted in the database.

#### Scenario: 逐行结构化录入、实时校验反馈与多法规勾选联动
- **WHEN** 用户在 `CAS输入与核查报告` 页点击 `下一步` 打开 `选择比对法规` 弹窗，拖动标题栏平移窗口位置，输入关键词与国家/行业组合过滤，并在单列逐行列表中勾选目标法规后点击 `开始检测`
- **THEN** 主页以分离的 `中文名称`、`状态`、`核算` 三列清晰回显每行识别结果，不常驻法规选择面板；当存在报错或无有效 CAS 时无法推进；弹窗支持按国家/行业多选法规及 `Esc`/取消返回并保留数据，勾选并点击 `开始检测` 后直接计算并展示精简后的基础核查报告。

#### Scenario: CAS 输入表实时带出常见别名并支持内联固定常用名
- **WHEN** 用户在输入表填入 `108-01-0`、`872-50-4` 与 `7732-18-5`，再悬停 `872-50-4` 的中文名称单元格点击 `改名` 保存为 `NMP`
- **THEN** `108-01-0` 立即显示主名 `2-(二甲氨基)乙醇` 与下方浅色 `常用名：N,N-二甲基乙醇胺 / 二甲基乙醇胺`；`7732-18-5` 保持单行 `水`；`872-50-4` 保存 `NMP` 为首选显示名且伴生字典库 `MANUAL` 记录持久生效。

#### Scenario: 默认非最大化窗口下等比例微缩全列同屏且不挤压输入框
- **WHEN** 用户在约 `1000×760` 默认桌面窗口或拉大至 `1440×900` 宽屏之间动态缩放应用窗口查看 CAS 输入表
- **THEN** 左侧栏宽度、内外边距、字号与 9 列表格按比例协同缩放，`CAS 号`、`含量`、`单位` 与最右侧 `操作` 删除列始终完整可见不变形，常规桌面尺寸下无底部横向滚动条。

#### Scenario: 去符号化表头、轻量化首行引导与护眼字体排版
- **WHEN** 用户打开包含 3 个空行的 CAS 输入台查看界面字体与空白区域
- **THEN** 全局采用现代黑体与等宽编号字体渲染且配色对比柔和；表头不含 `*` 或 `（选填）`；状态列无圆点装饰；第 2 行起保持干净留白无重复示范占位字；弹窗底栏无多余文字说明。

#### Scenario: 从项目记录发起配方检测并脱敏归档检测历史
- **WHEN** 用户在「项目记录」选中项目与配方型号点击「发起检测」，或直接在 CAS 输入台绑定目标项目与型号后录入 CAS 完成检测，再点击「归档至项目历史」并切换回「项目记录」
- **THEN** CAS 输入台保持空白原料等待本次输入并携带绑定的项目与型号上下文；检测完成后归档写入脱敏检测快照；切换回「项目记录」立即可见最新一条历史记录且可回看结论与对比历史版本差异。
