## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：本次为纯 L4 展示层 CSS 布局微调（Class D 缺失通用布局原语？非也——属于 L4 UI 容器对称居中样式配置），不涉及解析算法、规则引擎或数据库，L2 Core / L3 ACL / Rust `git diff == 0`。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：布局样式只作用于通用容器 `.sidebar-brand` 与 `.sidebar-header`，不绑定 `ChemShield` 文本或特定产品尺寸字面量；无论 `brandSlot` 传入何种品牌组件或纯文本，均能自适应可用宽度居中。
  2. **不可外部化理由**：侧栏头部弹性对齐属于壳层 UI 组件基础 CSS 样式规则（L4 tokens/layout），无法下沉为业务规则 Schema。
  3. **通用不变量声明**：只要处于展开态（`data-collapsed="false"`），`.sidebar-toggle` 始终锚定在头部最右侧（`32x32`），`.sidebar-brand` 占据剩余弹性宽度（`flex: 1; min-width: 0`）并在自身内水平居中（`justify-content: center`），从而保证任意品牌内容都不会挤压收起开关或过度贴左。
  4. **正交场景验证（≥ 2）**：
     - **正例（常规展开态，侧栏 `192px`）**：`BrandWordmark`（`120x25px`）在收起按钮左侧 `136px` 区域内均衡居中并略带视觉补偿，与下方 `合规筛查` 图标视觉对齐，左右留白匀称。
     - **异构正例（不同侧栏宽度或替换任意 `brandSlot` 文案/图标）**：容器采用 `flex: 1; justify-content: center; min-width: 0`，无需改动组件源码或像素硬偏移即可自动保持居中对齐。
     - **边界/反例（收起态 `data-collapsed="true"` `60px`）**：`hasBrand` 为 `false`，`.sidebar-brand` 不渲染，`.sidebar-header` 保持 `justify-content: center`，仅显示居中的展开按钮。

## Issue Traceability (`[ISSUE-01]`)
- `[ISSUE-01]` 根因定位：`.sidebar-header[data-has-brand="true"]` 使用 `justify-content: space-between` 且 `.sidebar-brand` 仅按内容自然宽度左对齐并带 `padding-left: var(--space-1)`（`4px`），导致左侧视觉留白偏小（约 `14px`）而与右侧收起开关间距偏大（约 `30px`）。
- 原子修复方案：将 `.sidebar-brand` 调整为 `flex: 1; justify-content: center;` 并结合最小视觉对齐留白，使 `ChemShield` 整体向中心区域靠拢且与收起按钮保持安全间距。
