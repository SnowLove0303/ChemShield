## Architecture & L0–L4 Layering Check
- **三元分账与分层边界**：
  - `L1 Data` / `L2 Core (core/cas.rs)` / `L3 ACL` / `src-tauri`：`git diff src-tauri == 0`，沿用现有 `validate_cas_inputs` 与 `list_regulations` 接口。
  - `L4 Presentation`：`CasCheckView.tsx` 内部交互状态机拆为两步：`Step 1 主页面`（结构化录入 + 实时输入体检）与 `Step 2 Modal`（`pickerOpen` 受控模态框：筛选与多选目标法规 + 确认开始检测），`tokens.css` 补充标准模态框样式与禁用/焦点/键盘关闭体验。
- **Issue `[ISSUE-01]` 根因定位**：此前将 `.cas-target-panel` 直接铺在 `.cas-editor-panel` 顶部，导致主画面出现双区拥挤且在输入 CAS 前就暴露法规多选区。移除常驻面板并改为受控弹窗后彻底解决空间占用与交互先后顺序错位。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：模态多选器完全消费 `list_regulations` 返回的任意法规清单与分面（`countries` / `industries`），不写死特定法规数量或名称。
  2. **不可外部化理由**：两步交互状态机（主表校验通过门禁、弹窗开关、`Esc` 快捷键、已选法规内存保持）属于纯前端交互行为。
  3. **通用不变量声明**：`canOpenPicker === (validation.can_run_check)`；`canConfirmRun === (selectedRegIds.length > 0 && validation.can_run_check)`；无论何时关闭/取消弹窗，主表 `rows` 与已勾 `selectedRegIds` 状态零丢失。
  4. **正交场景验证（≥ 2）**：
     - **正例（完整三段流程）**：主表输入 1 条有效 CAS → 点击 `下一步：选择法律法规` → 弹窗显示「待核查 1 条」与动态法规列表 → 勾选多部法规 → 点击 `确认并开始检测` → 收起弹窗并进入已确认核查态。
     - **异构正例（法规库扩容多国/多行业 + 反复打开弹窗调整）**：弹窗内支持按国家/行业快速过滤并保留跨筛选的已选 ID；按 `Esc` 或「取消」返回主表修改浓度，再打开弹窗保留上次勾选记忆。
     - **边界/反例（CAS 有错或未填 CAS / 弹窗未勾选任何法规）**：主表有红色 `ERROR` 行时 `下一步：选择法律法规` 禁用；弹窗中清空全部勾选时 `确认并开始检测` 禁用。
