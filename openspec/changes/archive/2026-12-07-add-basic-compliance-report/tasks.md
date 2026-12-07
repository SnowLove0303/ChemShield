## 1. 基础合规核查报告引擎、接口与交互视图
- [x] 1.1 新增 `src-tauri/src/core/report.rs` 并在 `src-tauri/src/core/mod.rs` 导出：实现多法规×CAS 纯内存比对、定性定量分流、四种规则模式统一处理及同组/同 CAS 加和警示纯函数，补充完整正反例单元测试。
- [x] 1.2 扩展 `src-tauri/src/infra/db/repo.rs` 与 `src-tauri/src/lib.rs`：新增只读批量法规规则读取与 `generate_compliance_report` Tauri 命令（零原始输入持久化）。
- [x] 1.3 新增 `src/services/report.ts` 与 `src/components/ComplianceReportView.tsx`，重构 `src/components/CasCheckView.tsx` 与 `src/styles/tokens.css` 串联「开始检测 → 基础核查报告（总览、筛选、双视角、同组提醒）→ 返回修改 CAS / 重选法规」完整闭环。
- [x] 1.4 渲染无头 Edge 报告页面截图核对排版；运行 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 与 `openspec validate --all --strict`。
- [x] 1.5 构建 Release 并自动关闭旧进程更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
