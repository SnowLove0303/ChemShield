## 1. 数据审计、清洗与法规包构建（Swarm reg-packer）
- [x] 1.1 `[ISSUE-01][ISSUE-02]` 读取 `05_BSBL_01_受限物质总表(1726条_已修复日期并全量补全CAS).csv` 并交叉对照 `BSBL-物质限制清单-2026-08-27.db`，修复错期 CAS（如 `1960-11-7 → 60-11-7`）、剥离括号注释入 `scope`、拆分 323 行复合 CAS 单元格并严格执行 CAS 校验位门禁，隔离无法解析单一 CAS 的纯大类/EC 条目并在 `profile` 说明
- [x] 1.2 `[ISSUE-03][ISSUE-04][ISSUE-05][ISSUE-06]` 清洗重建 Annex I 断页分类对齐 35 个整洁 BSBL 组别（`GRP_BSBL_*`），展开父子限值、`同上`/`适用组限值` 相对引用及 `μg/kg → ppm` 单位换算，按 A1/B1/C1/D 口径保留全部不同材质/来源分情景规则且消除重复键值冲突，输出 `schemas/regulations/bsbl.json`（通过 `regulation-pack.schema.json` 校验）及清洗审计报告 `docs/bsbl_cleaning_report.json`
- [x] 1.3 将 `BSBL` 清洗后新增合法 CAS 缺失的简体中文与英文名称无损追加至 `schemas/catalogs/iecsc_cas_catalog.tsv` 并幂等更新 `output/cas_catalog.db`（绝不覆盖现有 `IECSC` / `MANUAL`）

## 2. 入库同步、集成测试与全链路核销
- [x] 2.1 运行 `import_packs` 将 `schemas/regulations/bsbl.json` 幂等导入 `output/compliance.db` 并同步复制至 `output/schemas/`
- [x] 2.2 在 `src-tauri/tests/regulation_pack_tests.rs` 补充 `bsbl.json` 真实包集成校验测试（幂等入库、CAS/单位全合规、`CONDITIONAL` 监控与多情景共存在内）并执行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 2.3 使用同源 SQLite 验证 `BSBL` 规则、分组、`μg/kg → ppm` 数值与新增 CAS 中文名覆盖；完成 `openspec archive`、`openspec validate --all --strict` 并提交 Git
