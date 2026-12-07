## 1. L1 法规数据包构建与离线词库增补（Swarm reg-packer）
- [x] 1.1 由 `reg-packer` 基于 `docs/svhc_253_research.json` 按方案 A 构建并校验 `schemas/regulations/eu_reach_svhc.json`（含 `profile`、4 大 Article 57 危害分组与 344 条去重合法 CAS 规则，统一 `1000.0 ppm`、`BLACKLIST`，覆盖第 36 批 253 项官方物质及 18 项无 CAS 家族代表物质/说明）
- [x] 1.2 将 344 个 SVHC CAS 中离线字典尚未覆盖的条目的标准简体中文名与英文名无损追加至 `schemas/catalogs/iecsc_cas_catalog.tsv` 并同步更新 `output/cas_catalog.db`（绝不覆盖现有 `IECSC` / `MANUAL`）

## 2. 数据库导入、集成测试与全链路验证
- [x] 2.1 运行 `import_packs` 将 `schemas/regulations/eu_reach_svhc.json` 幂等导入 `output/compliance.db` 并同步 `output/schemas/`
- [x] 2.2 在 `src-tauri/tests/regulation_pack_tests.rs` 补充 `eu_reach_svhc.json` 真实包集成校验测试并运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 2.3 使用 `ChemShield` 同源 SQLite 查询确认 `EU_REACH_SVHC` 344 条规则与最新第 36 批（`110-54-3` 正己烷、`1478-61-1` BPAF）在法规库、CAS 输入与报告中均正常命中并展示中文名称；完成 `openspec archive`、`openspec validate --all --strict` 并提交 Git
