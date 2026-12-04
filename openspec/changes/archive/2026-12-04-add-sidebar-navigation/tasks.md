## 1. Vite + React + TypeScript 前端底座与导航栏实现
- [x] 1.1 配置 `package.json`（React、Vite、TS、Lucide 图标）、`vite.config.ts`、`tsconfig.json`、`index.html` 与 `src-tauri/tauri.conf.json`（清理旧 `frontend/` 并将 `dist/` 加入 `.gitignore`）。
- [x] 1.2 实现 `src/styles/tokens.css`（Semantic Palette + 8pt 网格 + 五态 + 原生表面抛光）、`src/config/navigation.ts` 与 `src/components/SidebarNav.tsx`。
- [x] 1.3 实现 `src/App.tsx` 与 `src/main.tsx`（左侧导航栏 + 右侧纯空白 `<main>` 工作台），编写静态/行为自检并跑通 `tsc --noEmit`、`pnpm build`、`guard:ui-slop`。
- [x] 1.4 跑通 `cargo clippy`、`cargo test` 与 Release `.exe` 编译，同步 `output/universal-compliance-shell.exe` 并归档 OpenSpec。
