# Change: 界面与多列表格等比例自适应缩放（杜绝窄窗挤压与横向溢流）

## Why
当前默认桌面窗口宽度（约 1000px）或半屏分屏状态下，左侧栏（固定 192px）+ 较大水平内边距 + 输入表 9 列（最小宽叠加达 1,032px）/ 报告表 8 列（1,158px）超出可用视口宽，导致 `table-layout: auto` 将 `CAS 号 *` 挤压为仅可见 `如 7...`、同时将最右侧 `操作` 删除列挤出画面并触发底部横向滚动条；放大与缩小时缺乏协同比例分配。

## What Changes
- **L4 流体比例度量体系与等比壳层收缩 (`src/styles/tokens.css`)**：
  - 使用 CSS `clamp()` 将左侧导航栏宽度（`146px ~ 192px`）、工作区内边距、子导航高度、按钮/输入框尺寸及表格字号与单元格内边距设为视口宽度协同变量，缩小窗口时不局促、放大窗口时舒展不松垮；
  - 绝不使用会引起发虚或裁切的整页位图 `transform: scale()`，保证字体与边框在任意窗口缩放下始终锐利清晰。
- **L4 固定比例分列与防挤压底线 (`src/styles/tokens.css`, `src/components/ComplianceReportView.tsx`)**：
  - 为 `CAS输入与核查报告` 主输入表（`.cas-input-table`）及报告双视角表格（`.rpt-table` / `.rpt-table-by-cas`）启用 `table-layout: fixed` + 100% 等比百分比列宽分配，优先保护 `CAS 号 *`（确保 `108-01-0` / `如 7439-92-1` 全号完整可见）、`含量`、`单位` 与 `操作` 删除列不变形不隐藏，长文本列（`中文名称`、`核算口径`、`命中物质`、`核查结论`）平稳折行或温和截断；
  - 设置安全的表格最小总宽底线（`760px`），使 960px–1100px 常规窗口全列 100% 同屏零横向滚动条，仅在极窄（<930px）窗口下触发保底平滑横滚而不将输入框压扁。

## Impact
- L4：`src/styles/tokens.css`、`src/components/ComplianceReportView.tsx`
- Zero-Touch：`src-tauri/` Rust 引擎、`schemas/`、`compliance.db` 与 `cas_catalog.db` 均保持零改动。
