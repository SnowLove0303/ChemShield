# Design: 精密科技切角风 SVG 文字标设计

## 1. 架构分层定位（L0–L4）
- **L4 交互表现层（`src/components/BrandWordmark.tsx`）**：纯静态几何矢量 `<svg>` 组件，不引入任何外部字体文件或业务数据依赖。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L4 Vector Component)**：`BrandWordmark` 封装精密几何 SVG 路径，仅通过 `className` 与 `label` 暴露外部控制。
- **Class 归属**：纯 L4 视觉组件替换，零 L1/L2/L3 改动。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：矢量文字标独立于任何化学法规或业务流程，可任意缩放嵌入不同容器。
2. **不可外部化理由**：定制 45° 机械切角字形路径与双色梯度 SVG defs 属于专用矢量图形定义，必须由前端 SVG 组件承载。
3. **通用不变量声明**：使用语义色板（`#0F172A` + `#0284C7` -> `#0369A1`），严禁紫黑发光滤镜等 AI-Slop 效果；提供 `role="img"` 与 `aria-label` 无障碍标签。
4. **>= 2 正交场景验证**：
   - **正例**：展开态侧栏顶部清晰渲染 `ChemShield` 矢量文字标，无锯齿、无折行。
   - **异构例**：高分屏 DPI 缩放（125%/150%/200%）或侧栏收起切换时保持零变形与干净隐藏。
   - **边界/反例**：`check-ui-slop.mjs` 静态检查必须 0 违规。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L4]` `src/components/BrandWordmark.tsx`、`src/components/SidebarNav.tsx`、`src/styles/tokens.css`、`src/App.tsx`
- **保持现状承诺清单**：
  - `src/components/SubNavBar.tsx`、`src/config/navigation.ts`、`src-tauri/`、`schemas/`、`docs/` 保持不变。
