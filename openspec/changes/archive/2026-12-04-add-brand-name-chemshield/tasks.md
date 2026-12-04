## 1. 品牌名 ChemShield 植入与构建
- [x] 1.1 在 `src/config/navigation.ts` 定义 `APP_BRAND_NAME = "ChemShield"`，更新 `index.html` 与 `src-tauri/tauri.conf.json` 窗口标题。
- [x] 1.2 更新 `src/components/SidebarNav.tsx`、`src/styles/tokens.css` 与 `src/App.tsx`，在展开态侧栏顶部左侧渲染 `brandName`（含单行截断保护与零多余修饰）。
- [x] 1.3 运行 `pnpm build`、`check-ui-slop.mjs`、`pnpm tauri build --no-bundle`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 同步更新 `output/universal-compliance-shell.exe`、桌面快捷方式更名为 `ChemShield.lnk` 并归档 OpenSpec。
