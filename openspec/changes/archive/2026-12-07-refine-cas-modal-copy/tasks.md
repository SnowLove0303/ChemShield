## 1. 精简 CAS 主按钮与法规弹窗操作文案
- [x] 1.1 在 `src/components/CasCheckView.tsx` 将主按钮改为 `下一步`，弹窗标题改为 `选择比对法规`，弹窗确认按钮改为 `开始检测` 并精简底部提示。
- [x] 1.2 使用无头 Edge 预览精简后的主界面与弹窗截图，运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.3 重新构建 Release 并同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
