# Design: ChemShield 品牌标题配置化植入设计

## 1. 架构分层定位（L0–L4）
- **L4 交互壳（`src/` + `index.html` + `src-tauri/tauri.conf.json`）**：通过配置常量与组件 Props 注入品牌名称，零 L1/L2/L3 Rust 模块改动。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L4 Component)**：`SidebarNav` 通过可选 `brandName?: string` 属性接收品牌名，不在组件内硬编码品牌字面量。
- **Pluggable Config**：`src/config/navigation.ts` 集中导出 `APP_BRAND_NAME`。
- **Class 归属**：纯 L4 配置与表现层样式微调。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`SidebarNav` 接受任意 `brandName` 字符串并在 `collapsed` 时自动收敛隐藏，与具体产品名解耦。
2. **不可外部化理由**：桌面侧栏头部的自适应双端对齐布局及窗口原生物理标题属于 L4 外壳表现机制。
3. **通用不变量声明**：品牌文本仅在 `!collapsed` 时渲染且强制单行截断保护（`text-overflow: ellipsis`），不附带眉标、版本号 Badge 或副标题。
4. **>= 2 正交场景验证**：
   - **正例**：展开态左侧顶部显示 `ChemShield` 与收起按钮左右对齐，窗口标题栏显示 `ChemShield`。
   - **异构例**：传入更长/更短的 `brandName` 或切换为 `collapsed=true` 紧凑模式，侧栏宽度稳定不变形、无溢出。
   - **边界/反例**：未传 `brandName` 时头部自动右对齐仅显示折叠按钮；`check-ui-slop.mjs` 静态审计 0 违规。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L4]` `src/config/navigation.ts`、`src/components/SidebarNav.tsx`、`src/styles/tokens.css`、`src/App.tsx`、`index.html`、`src-tauri/tauri.conf.json`
- **保持现状承诺清单**：
  - `src/components/SubNavBar.tsx`、`src-tauri/src/`、`schemas/`、`docs/` 保持不变。
