## 1. 优化法规选择弹窗信息层级、可移动、搜索与单列展示
- [x] 1.1 在 `src/components/CasCheckView.tsx` 重构弹窗为 4 层精简结构，增加标题栏视口内拖拽移动、关键词搜索过滤及重置拖拽偏移逻辑。
- [x] 1.2 在 `src/styles/tokens.css` 清理多余 `.cas-modal-summary` 样式，改为单列一行一条法规不折行布局并补充搜索框与拖拽手柄五态交互样式。
- [x] 1.3 使用无头 Edge 渲染主视图与更新后弹窗截图人工核对；运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 重新构建并自动关闭旧进程更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
