## 1. 第二页 F 型视觉重构与说明书通俗化改进
- [x] 1.1 用通俗直白短句重写 `schemas/regulations/cn_rohs.json` 与 `eu_rohs.json` 的 `version`、`effective_date`、`source_ref` 及五要素说明，并使用 `import_packs` 重导刷新 `output/compliance.db`。
- [x] 1.2 重构 `src/components/RegulationDetailView.tsx` 与 `src/styles/tokens.css`：顶栏极简统计、身份标签归并主行、标准号/机构/日期分槽对齐、五要素改为去框化左对齐行式清单、组头移除显眼编码胶囊。
- [x] 1.3 使用无头 Edge 在 `1280×760` 与 `1024×720` 下渲染改进前后对比截图核对视觉呼吸感与可读性；运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
