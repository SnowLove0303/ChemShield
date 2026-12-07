# cas-input-validation Specification

## Purpose
定义「CAS 输入与核查报告」第一阶段的 L2 纯函数 CAS 批量校验、重复检测、可选含量单位换算与定性/定量分流，以及桌面端结构化录入工作台与多法规多选交互规范。

## Requirements

### Requirement: L2 纯函数 CAS 批量校验、重复检测与定性/定量分流
The L2 core module (`core::cas`) MUST provide `validate_cas_batch` accepting structured rows (`row_id`, `cas_no`, optional `content_raw`, `unit`, optional `material_note`) and returning normalized results covering standard CAS check-digit arithmetic, duplicate canonical CAS warnings across rows, non-negative finite concentration validation supporting exact numbers, closed ranges (`-`, `~`, `±`), and unary comparison operators (`>`, `>=`, `<`, `<=` with full-width/half-width normalization across `%`, `ppm`, `mg/kg` converted to `ppm` bounds within `[0, 1,000,000]`), plus structured short fields (`status_label` and `assessment_summary` for split tabular UI rendering alongside `messages`), a pure interval compliance comparator `evaluate_concentration_limit` returning `PASS`, `FAIL`, or `POSSIBLE_EXCEEDANCE`, and assessment mode classification (`QUALITATIVE` when concentration is omitted; `QUANTITATIVE` when valid scalar/range/operator concentration is provided), with zero persistence or business-regulation literals.

#### Scenario: 合法 CAS、校验位错号、重复 CAS 与定性/定量分流检验
- **WHEN** 向 `validate_cas_batch` 传入同时包含全角合法 CAS 含 `%` 浓度（如 `７４３９－９２－１` + `0.05%`）、末位校验位错误 CAS（如 `7439-92-2`）、重复 CAS 与无浓度定性行（如 `117-81-7`）的输入表
- **THEN** 合法行规范化为 `7439-92-1` 并折算为 `500 ppm`（`QUANTITATIVE`）；无浓度合法行判为 `QUALITATIVE`（后续仅返回限值要求）；错位行判为 `ERROR`；重复行标记 `is_duplicate = true`（`WARNING`）且同步产出清晰的 `status_label` 与 `assessment_summary`，全流程零持久化写入。

#### Scenario: 区间范围与比较符号含量输入校验及保守三态合规判定
- **WHEN** 向 `validate_cas_batch` 传入闭区间含量（如 `1-5`、`0.1~0.5`、`5±1`）、全角/半角单边不等式（如 `＞40`、`>=10`、`<0.1`、`≤0.05`）及非法写法（如 `5-1`、`>100`、`<0`），并调用 `evaluate_concentration_limit` 比对目标法规限值
- **THEN** 合法区间与不等式行均判定为 `VALID`（`QUANTITATIVE`）并输出准确的 `concentration_bounds`（`ppm` 上下界与开闭性）；`5-1`/`>100`/`<0` 拦截为 `ERROR`；比对限值时按最严数学区间逻辑稳定给出 `PASS`、`FAIL` 或 `POSSIBLE_EXCEEDANCE`。

### Requirement: 结构化 CAS 输入工作台与多法规多选准备区
The `CAS输入与核查报告` secondary tab MUST keep the main stage focused strictly on the structured editable CAS input table with clean symbol-free headers (`序号`, `CAS 号`, `含量`, `单位`, `原料 / 备注`, `中文名称`, `状态`, `核算`, `操作`) backed by `validate_cas_inputs` and `resolve_cas_names` alongside its concise text-only primary action button (`下一步`)—using modern high-clarity UI & monospace typography (`Inter` / `Noto Sans SC` / `JetBrains Mono` / `Cascadia Mono`), keeping row-1 subtle placeholder hints only while leaving subsequent empty rows clean, avoiding decorative status dots (`●`) or asterisk/bracket clutter, and scaling shell/columns proportionally via `clamp()` + `table-layout: fixed` without crushing `CAS 号` or hiding `操作` in ~1000px+ windows—where the `中文名称` column displays the canonical Chinese name with an optional compact secondary hint line (`常用名：...` when non-empty distinct aliases exist per Option A), complete hover tooltips (aliases, English name, provenance), and hover-reveal inline `改名` / `补充中文名` persisted to `cas_catalog.db`; MUST open a draggable modal regulation-selection dialog (`选择比对法规`) driven dynamically by `list_regulations` (with compact count header metadata, keyword/country/industry filters, select-all/clear, single-column list, viewport-clamped dragging, Esc/cancel, and zero redundant instructional prose in the footer) only when clicking `下一步` after CAS validation passes; and MUST require at least one selected regulation before clicking `开始检测` to compute and transition into the `ComplianceReportView` without persisting raw formula inputs.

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
