# Design: 两级表驱动导航架构设计

## 1. 架构分层定位（L0–L4）
- **L4 交互壳（`src/`）**：`navigation.ts` 声明配置、`SidebarNav.tsx` 渲染一级侧栏、`SubNavBar.tsx` 渲染二级顶栏、`App.tsx` 协调一二级选中状态与空白 `<main>`。L1/L2/L3 Rust 模块零改动。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L4 Generic Components)**：`SidebarNav` 与 `SubNavBar` 均为表驱动纯展示交互组件，不硬编码具体子页面名称。
- **Pluggable Schema (L4 Nav Config)**：`src/config/navigation.ts` 集中定义一级与二级映射树。
- **Class 归属**：纯 L4 配置与表现层组件升级。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`SubNavBar` 与 `NavItem.subItems` 仅依赖 `{ id, label, disabled }` 通用结构，可驱动任何业务域的二级页签。
2. **不可外部化理由**：DOM 结构、WAI-ARIA `aria-current="page"` 语义及 CSS 五态样式属于前端 UI 组件机制，必须由 React/CSS 源码承担。
3. **通用不变量声明**：一级与二级路由联动始终存在唯一有效 `activeSubId`；遵守 8pt 网格、Semantic Palette、五态完备性与零废话空白画布原则。
4. **>= 2 正交场景验证**：
   - **正例**：默认选中 `合规筛查` → `CAS输入与核查报告`，依次点击 `项目记录`、`法规库` 均可切换激活态，`<main>` 保持纯空白。
   - **异构例**：当左侧一级导航收起（`collapsed=true`）或配置追加第二个带 `subItems` 的一级项时，顶部 `SubNavBar` 自动按当前一级项渲染对应二级页签且不溢出。
   - **边界/反例**：若某一级项未配置 `subItems` 时 `SubNavBar` 安全不渲染（返回 `null`）；`check-ui-slop.mjs` 静态检查必须 0 违规。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L4]` `src/config/navigation.ts`、`src/components/SubNavBar.tsx`、`src/styles/tokens.css`、`src/App.tsx`
  - `[Output]` `output/universal-compliance-shell.exe`
- **保持现状承诺清单**：
  - `src/components/SidebarNav.tsx`（保持通用组件不变，直接复用）
  - `src-tauri/` Rust 源码、`schemas/`、`docs/` 保持不变。
