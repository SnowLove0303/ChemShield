## 1. 将比对法规选择移入下一步模态弹窗（对应 [ISSUE-01]）
- [x] 1.1 重构 `src/components/CasCheckView.tsx`：移除顶部常驻法规勾选面板，主页专注全高结构化 CAS 输入检测表与 `下一步：选择法律法规` 按钮；新增无障碍模态弹窗（`Esc`/遮罩关闭、待核查 CAS 摘要、国家/行业筛选、多选勾选、`取消` 与 `确认并开始检测`）。
- [x] 1.2 在 `src/styles/tokens.css` 清理旧 `.cas-target-*` 布局约束并新增弹窗遮罩、对话框主体与勾选行五态样式。
- [x] 1.3 使用无头 Edge 渲染主画面全高录表与「选择法律法规」弹窗双态截图人工核对；运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
