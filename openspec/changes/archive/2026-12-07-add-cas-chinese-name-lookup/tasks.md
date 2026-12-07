## 1. CAS 中文名称三层解析与报告/录入台集成
- [x] 1.1 生成 L1 离线词典 `schemas/catalogs/iecsc_cas_catalog.tsv`（38,517 条），并在 `src-tauri/src/infra/db/catalog.rs` 实现 `cas_catalog.db` 建表、单事务批灌入、批量检索与 `MANUAL`/联网缓存写入。
- [x] 1.2 在 `src-tauri/src/core/report.rs` 增加 `CasNameMetadata`、`evaluate_compliance_report_with_catalog` 及 `substance_name_zh` / `substance_name_en` / `substance_name_source` 字段；在 `src-tauri/src/lib.rs` 串联跨全法规库 + `cas_catalog.db` 查询并暴露 `resolve_cas_names`、`save_cas_catalog_entry` 命令。
- [x] 1.3 更新 `src/services/cas.ts`（含 Wikidata/PubChem 联网查名称客户端）、`src/services/report.ts`、`src/components/ComplianceReportView.tsx`、`src/components/CasCheckView.tsx` 与 `src/styles/tokens.css`：报告展示中文名称列（含「联网查名称」与「补充中文名」），录入台同步回显中文名称。
- [x] 1.4 预灌入 `output/cas_catalog.db` 与 `output/schemas/catalogs/iecsc_cas_catalog.tsv`；运行 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`openspec validate --all --strict`，并渲染无头 Edge 报告预览核对中文名称列排版。
- [x] 1.5 构建 Release 并自动关闭旧进程更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
