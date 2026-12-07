## 1. 支持含量符号/区间输入与区间合规判定原语
- [x] 1.1 在 `src-tauri/src/core/cas.rs` 实现 `NormalizedConcentration`、`ConcentrationInputKind`、`LimitComplianceOutcome`、`parse_optional_concentration_bounds` 与 `evaluate_concentration_limit`，补充全覆盖正反例单元测试。
- [x] 1.2 更新 `src/services/cas.ts` 类型定义与 `src/components/CasCheckView.tsx` 含量输入提示及软键盘约束，支持自由键入 `1-5`、`＞40`、`≤0.05` 等符号。
- [x] 1.3 运行 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`openspec validate --all --strict`，并渲染无头 Edge 截图校验多类含量状态文案展示。
- [x] 1.4 重新构建并自动关闭旧进程更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
