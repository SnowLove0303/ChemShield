## 1. L4 字体升级与视觉减负令牌
- [x] 1.1 引入现代无衬线与等宽字体资产并在 `src/main.tsx` 与 `src/styles/tokens.css` 配置 `Inter + Noto Sans SC + JetBrains Mono / Cascadia Mono` 字体栈及柔和护眼对比度令牌
- [x] 1.2 移除 `.cas-status-dot`、`.rpt-status-dot`、`.rpt-verdict-dot` 等行内重复装饰圆点样式，改用克制字色与轻量边线区分风险层级

## 2. L2 / L4 去符号化与少字提纯
- [x] 2.1 在 `src/components/CasCheckView.tsx` 清理表头 `*` 与 `（选填）` 括号，仅保留第 1 行极简引导占位符（第 2 行起留白），移除弹窗底栏冗余长句并精简操作按钮标签
- [x] 2.2 在 `src-tauri/src/core/report.rs` 与 `src/components/ComplianceReportView.tsx` 精简状态短词（`超标`/`待核实`/`受控`/`达标`/`未受控`）、去除 `#` 编号符与重复行内风险说明（详述移至原生 `title` 悬停披露），同步精简 `RegulationLibraryView.tsx` 与 `RegulationDetailView.tsx` 冗余说明字样

## 3. 验证、双分辨截图审验与发布
- [x] 3.1 运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 3.2 使用无头 Edge 分别在 `1000x760` 与 `1440x900` 下对输入表与报告页截图并直读真图审验字体质感、无符号干扰与轻简阅读体验，更新 `output\ChemShield.exe`
- [x] 3.3 完成 `openspec archive` 与 `openspec validate --all --strict` 校验并提交 Git
