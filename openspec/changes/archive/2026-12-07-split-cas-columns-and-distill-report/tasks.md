## 1. 拆分 CAS 状态列并精简报告冗余说明
- [x] 1.1 在 `src-tauri/src/core/cas.rs` 与 `src/services/cas.ts` 为 `ValidatedCasRow` 新增结构化 `status_label` 与 `assessment_summary` 字段并补充单测。
- [x] 1.2 在 `src/components/CasCheckView.tsx` 与 `src/styles/tokens.css` 将「输入检测状态」拆分为 `中文名称`、`校验结果`、`核算口径` 三列，列宽分布合理无换行挤压。
- [x] 1.3 在 `src/components/ComplianceReportView.tsx` 与 `src/styles/tokens.css` 砍除报告中文列常规英文/来源占行与结论列重复说明句，保留必要风险/条件提示及缺失中文名补录能力。
- [x] 1.4 使用无头 Edge 渲染拆分后的录入台与精简报告双图核对；运行 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`openspec validate --all --strict`。
- [x] 1.5 构建 Release 并自动关闭旧进程更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
