# Change: 在左侧导航栏顶部与窗口标题植入品牌名 ChemShield

## Why
响应用户对系统英文命名（`ChemShield`）及界面左上角品牌位（侧栏头部空白区）的明确诉求，将 `ChemShield` 配置化植入一级侧栏顶部与桌面窗口标题栏，同时保持零副标题、零解释文本的极简工业界面风格。

## What Changes
- **配置化品牌名（`src/config/navigation.ts`）**：导出通用应用品牌配置 `APP_BRAND_NAME = "ChemShield"`。
- **侧栏品牌位布局（`src/components/SidebarNav.tsx` + `src/styles/tokens.css`）**：在 `.sidebar-header` 左侧渲染 `brandName`（仅展开态显示，收起态自动隐藏保证仅剩折叠按钮不溢出），与右侧折叠开关形成对齐。
- **窗口标题对齐（`index.html` + `src-tauri/tauri.conf.json`）**：将应用窗口 `title` 设为 `"ChemShield"`。
- **构建与验证**：跑通前端打包、`check-ui-slop.mjs`、`cargo test` 与 `pnpm tauri build --no-bundle`。
