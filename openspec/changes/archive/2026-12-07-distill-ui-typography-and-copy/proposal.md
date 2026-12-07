# Change: 界面字体升级、去符号化与极致少字减负（Distill & Typography Polish）

## Why
当前全局采用 `"Segoe UI", "Microsoft YaHei UI"` + 旧式等宽字体，中英混排锯齿与廉价感明显；同时 CAS 输入表、法规弹窗、核查报告与法规库页面中仍存在 `*`、多余 `·`、每行 `●` 装饰圆点、`#01` 符号、空白行全量重复占位符及大段解释性说明文案，长时间查阅容易视觉疲劳。

## What Changes
- **L4 高级字体栈与护眼对比度抛光 (`package.json`, `src/main.tsx`, `src/styles/tokens.css`)**：
  - 引入并优先采用高清晰现代字体栈（`Inter` + `Noto Sans SC` 思源黑体 + `JetBrains Mono` / `Cascadia Mono`），优化字重分布（`400/500/600` 克制分层）、`tabular-nums` 等距对齐与抗锯齿；
  - 主文字与边框采用柔和深石板灰（`#1e293b`），降低高对比刺眼感。
- **L2 / L4 去符号化与极致少字减负 (`CasCheckView.tsx`, `ComplianceReportView.tsx`, `RegulationLibraryView.tsx`, `RegulationDetailView.tsx`, `report.rs`)**：
  - 去除表头 `CAS 号 *` 星号、`（选填）` 冗余括号、全部表格状态 `●` 装饰圆点与 `#` 编号符号；
  - 输入表仅第 1 空行保留极简轻引导占位符，第 2 行起空白占位留白透亮；删除弹窗底栏说明长句、报告每行重复风险说明及同组提醒长副文（完整判定依据按需收进 `title` 悬停）；
  - 同步精简所有状态词、表头与按钮微文案至 1~3 字/短词（`超标` / `待核实` / `受控` / `达标` / `未受控` 等），全面减轻阅读负担。

## Impact
- L2：`src-tauri/src/core/report.rs`（`CheckOutcome::label_zh` 与 `GroupAggregationWarning` 精简结论短语，详述保留在 `explanation` / 悬停提示中）
- L4：`package.json`、`src/main.tsx`、`src/styles/tokens.css`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/components/RegulationLibraryView.tsx`、`src/components/RegulationDetailView.tsx`
- Zero-Touch：`compliance.db`、`cas_catalog.db` 与底层合规算法区间计算逻辑保持不变。
