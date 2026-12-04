# Change: 为 ChemShield 制作精密科技切角矢量文字标（SVG Wordmark）

## Why
替换侧栏左上角的普通系统字体文本，采用手写精密几何切角矢量 SVG 文字标呈现 `ChemShield`（深石板 `#0F172A` 撞色海蓝 `#0284C7`，带 45° 机械切角与水滴棱形 `i` 点），提升品牌辨识度并保证在任意 Windows 高分屏缩放下保持矢量锐利。

## What Changes
- **新增矢量文字标组件（`src/components/BrandWordmark.tsx`）**：纯手写几何切角矢量 `<svg>` 路径构建 `ChemShield` 定制字形，支持 `aria-label` 无障碍可读与自适应高度。
- **接入侧栏品牌位（`src/components/SidebarNav.tsx`、`src/styles/tokens.css`、`src/App.tsx`）**：在展开态 `.sidebar-header` 渲染矢量文字标，收起态自动隐藏保持单折叠按钮居中。
- **重编与验收**：跑通 `pnpm build`、`check-ui-slop.mjs`、`pnpm tauri build --no-bundle` 与 `cargo test`。
