# Change: Move Regulation Multi-Select from Main CAS Input Page into Next-Step Modal

## Why
当前 `CAS输入与核查报告` 页将「比对法规（多选）」直接常驻在 CAS 录入表上方，不仅占用了录表纵向空间，也打乱了用户「先统一填好 CAS 号与含量/备注并完成输入体检 → 点击下一步弹出选择法律法规 → 确认后开始检测」的自然操作顺序。本次将主画面彻底释放给结构化 CAS 输入表，把法规筛选与多选移入点击「下一步：选择法律法规」后弹出的模态对话框。

## What Changes
- **主工作区专注化（`src/components/CasCheckView.tsx`、`src/styles/tokens.css`）**：
  - 移除常驻页面顶部的 `.cas-target-panel`，主画面仅呈现紧凑操作栏（`+ 添加一行`、`清理空行`、`清空重填`、有效/重复/异常计数与主按钮 **`下一步：选择法律法规`**）以及全高的结构化 CAS 编辑检测表。
- **第二步模态弹窗选法规（`src/components/CasCheckView.tsx`、`src/styles/tokens.css`）**：
  - 当 CAS 输入满足 `can_run_check`（至少 1 条合法 CAS 且无报错）时，点击 **`下一步：选择法律法规`** 打开无障碍模态弹窗（`role="dialog"`, `aria-modal="true"`，支持 `Esc` / 遮罩 /「取消」返回且保留全部表数据与已勾选记忆）。
  - 弹窗顶部展示当前待检 CAS 汇总摘要（有效数、仅查限值数、定量判定数及重复提醒）；中部提供国家/行业筛选、全选当前/清空与多选勾选列表（含法规名称、国家、行业、总条目数）；底部点击 **`确认并开始检测`** 完成目标确认（待下一步直出「基础核查报告」）。

## Impact
- Affected specs: `cas-input-validation`
- Affected code: `src/components/CasCheckView.tsx`、`src/styles/tokens.css`（纯 L4 UI 交互调整，Rust `src-tauri/` 与 SQLite `git diff == 0`）
