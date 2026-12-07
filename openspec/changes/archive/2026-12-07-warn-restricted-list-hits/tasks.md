## 1. L2 规则引擎受限警示判定与汇总升级
- [x] 1.1 在 `src-tauri/src/core/report.rs` 为 `CheckOutcome` 增加 `RestrictedWarn`（`"受限警示"`），在 `evaluate_single_rule` 中对非 `WHITELIST` 的未超限命中统一返回 `RestrictedWarn` 并输出精简管控说明；同步保留 `WHITELIST` 准用为 `Pass`
- [x] 1.2 为 `RegulationSectionSummary` 与 `ComplianceReportSummary` 增加 `warn_count` 并在 `compute_overall_verdict` 中将仅有 `RestrictedWarn` 的批次升级为警示判定（`"含受限物质（暂未超限）"`），补充并更新 `report.rs` 单元测试覆盖

## 2. L4 报告展示、筛选联动与样式更新
- [x] 2.1 在 `src/services/report.ts` 与 `src/components/ComplianceReportView.tsx` 对齐 `RESTRICTED_WARN`、`warn_count`、顶部统计条、筛选器（`仅警示/超标`）及所有受限命中行（含 `RESTRICTED_WARN` / `CONTROLLED_QUALITATIVE` / `RISK` / `FAIL`）行内直接展示精简说明
- [x] 2.2 在 `src/styles/tokens.css` 为 `[data-outcome="RESTRICTED_WARN"]` 配置琥珀色警示行边线/底色及行内说明排版样式，保持 `未受控` 行干净无冗余

## 3. 全链路验证、实拍审验与归档
- [x] 3.1 运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 3.2 使用无头 Edge 分别渲染含 `受限警示（未超限）`、`超标`、`未受控` 混合报告截图并直读审验，重新构建更新 `output\ChemShield.exe`
- [x] 3.3 完成 `openspec archive` 与 `openspec validate --all --strict` 校验并提交 Git
