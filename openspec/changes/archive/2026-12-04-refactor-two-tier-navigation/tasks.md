## 1. 一二级导航重构与构建交付
- [x] 1.1 更新 `src/config/navigation.ts`（一级仅留 `合规筛查`，配置 `CAS输入与核查报告`、`项目记录`、`法规库` 三个二级子项）。
- [x] 1.2 新增通用二级导航组件 `src/components/SubNavBar.tsx` 并扩展 `src/styles/tokens.css`（五态完备 + 8pt 间距）。
- [x] 1.3 更新 `src/App.tsx` 联动一二级路由与纯空白 `<main>`，跑通 `pnpm build` 与 `check-ui-slop.mjs`。
- [x] 1.4 运行 `pnpm tauri build --no-bundle`、`cargo test`、同步 `output/universal-compliance-shell.exe` 并归档 OpenSpec。
