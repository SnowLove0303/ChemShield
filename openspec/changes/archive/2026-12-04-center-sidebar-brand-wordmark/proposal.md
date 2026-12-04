# Change: Center Sidebar Brand Wordmark in Expanded Header

## Why
当前展开态左侧栏顶部的 `ChemShield` 矢量文字标在 `.sidebar-header` 内紧贴左侧（视觉左边距约 `14px`，而与右侧收起按钮图标间留白约 `30px`），整体重心略偏左。应用户「稍微往中间靠一靠」的排版诉求，将品牌插槽在右侧收起按钮固定锚位的左侧可用空间内居中均衡排布，提升顶部品牌区与下方导航项的视觉平衡度。

## What Changes
- 更新 L4 样式令牌层中 `.sidebar-brand` 的弹性对齐规则，使其在保持 `.sidebar-toggle` 右侧固定位置的前提下于可用空间内居中（并保留左侧视觉呼吸平衡），不修改任何 L2 Core / L3 ACL / Rust 代码，且收起态隐藏逻辑与空白画布边界保持不变。
- 更新 `navigation-shell` 规范描述，将展开态侧栏顶部品牌文字标由「偏左显示」细化为「在收起开关左侧可用区域内均衡居中显示」。

## Impact
- Affected specs: `navigation-shell`
- Affected code: `src/styles/tokens.css`（纯 L4 展示层布局样式，L2 Core 零改动）
