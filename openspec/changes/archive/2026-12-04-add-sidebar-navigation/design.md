# Design: 极简左侧竖向导航栏外壳设计

## 1. 架构分层定位（L0–L4）
- **L4 交互壳（`src/` + `src-tauri/tauri.conf.json`）**：仅承载纯界面路由配置与导航栏组件渲染，零业务逻辑、零法规字面量、零直接数据库访问。
- **L1/L2/L3**：本次保持完全不变，不新增或改动任何 Rust 数据库或领域逻辑。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L4 UI Shell)**：`SidebarNav` 组件按传入的 `NavItem[]` 配置表驱动渲染（无分支硬编码），支持展开/收起与路由切换。
- **Pluggable Schema (L4 Nav Config)**：`src/config/navigation.ts` 集中声明导航项列表（`id`, `label`, `icon`），后续增减入口仅改配置数组。
- **Sample Fixtures**：前端单元测试/结构测试验证 4 个导航项渲染、点击切换、收起/展开与空白 `<main>` 零文本约束。
- **Class 归属**：纯 L4 UI 外壳搭建，不涉及 L2 引擎源码改动。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`SidebarNav` 是表驱动通用侧边导航组件，接收任意 `{ id, label, icon, group }` 列表即可工作，不依赖具体化学合规逻辑。
2. **不可外部化理由**：桌面应用壳的 React DOM 结构、键盘无障碍属性及 CSS 令牌化五态样式属于表现层组件机制，必须由 L4 前端源码承载。
3. **通用不变量声明**：严格遵循 8pt 网格间距、Semantic Palette 令牌、五态完备性、`aria-current="page"` 语义与少字零废话原则。
4. **>= 2 正交场景验证**：
   - **正例**：默认加载 4 项（`合规筛查`、`项目记录`、`法规库`、`系统设置`），点击切换高亮与 `data-route`，右侧 `<main>` 保持纯空白。
   - **异构例**：向 `SidebarNav` 注入不同长度的 2 项或 6 项导航配置、或切换紧凑收起模式（`collapsed=true`），布局与五态照常工作无溢出。
   - **边界/反例**：通过 `check-ui-slop.mjs` 静态检查，若出现嵌套卡片、眉标或说明性段落直接阻断报错。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L4 Config]` `package.json`、`vite.config.ts`、`tsconfig.json`、`index.html`、`src-tauri/tauri.conf.json`
  - `[L4 Source]` `src/main.tsx`、`src/App.tsx`、`src/config/navigation.ts`、`src/components/SidebarNav.tsx`、`src/styles/tokens.css`
  - `[Cleanup/Retire]` 移除旧静态 `frontend/index.html`（由 Vite `index.html` -> `dist/` 替代，更新 `.gitignore` 忽略 `dist/`）
- **保持现状承诺清单**：
  - `src-tauri/src/`（`core/`、`domain/`、`infra/`、`lib.rs`、`main.rs`）、`schemas/`、`docs/` 与 `项目初期思路文件/` 保持不变。
