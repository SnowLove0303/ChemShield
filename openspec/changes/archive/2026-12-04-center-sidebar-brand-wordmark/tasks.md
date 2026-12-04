## 1. 左侧栏品牌文字标居中对齐微调（对应 [ISSUE-01]）
- [x] 1.1 在 `src/styles/tokens.css` 调整 `.sidebar-brand` 弹性居中对齐规则，使展开态 `ChemShield` 向头部中间靠拢并与右侧收起按钮保持均衡间距。
- [x] 1.2 使用无头 Edge 渲染完整 `192px` 侧栏头部与 `合规筛查` 对齐截图，人工核对居中视觉效果。
- [x] 1.3 运行 `pnpm tauri build --no-bundle`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 自动关闭占用进程并同步更新 `output/universal-compliance-shell.exe`，随后归档 OpenSpec 并提交 Git。
