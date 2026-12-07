# Change: 移除「下一步」按钮箭头图标

## Why
主按钮文本已精简为 `下一步`，去掉多余右箭头图标可保持桌面工具栏按钮风格纯文字统一与极简克制。

## What Changes
- 在 `src/components/CasCheckView.tsx` 中移除 `ArrowRight` 图标引用与渲染，`下一步` 按钮仅保留纯文字标签。

## Impact
- L4 纯视觉微调；L2 校验核心与数据库零变更。
