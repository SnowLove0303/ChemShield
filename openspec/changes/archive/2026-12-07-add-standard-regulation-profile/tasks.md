## 1. 法律法规标准化说明结构、数据重构与第二页说明卡片实现
- [x] 1.1 更新 `schemas/regulation-pack.schema.json` 与 `docs/regulation-pack-standard.md`，新增可选标准 `regulation.profile` 契约定义。
- [x] 1.2 在 `src-tauri/src/infra/db/schema.sql`、`mod.rs`、`repo.rs` 与 `domain/regulation_pack.rs` 增加 `RegulationProfile` 模型、`regulations.profile_json` 幂等迁移与读写清洗；在 `db_schema_tests.rs` 与 `regulation_pack_tests.rs` 补充旧库 `profile_json` 迁移与结构化说明测试。
- [x] 1.3 更新 `schemas/regulations/eu_rohs.json` 与 `cn_rohs.json`（提纯 `version` 并填全 `profile` 身份及五要素），运行 `cargo test` 与 `import_packs` 重导刷新 `output/compliance.db`。
- [x] 1.4 更新 `src/services/regulations.ts`、`src/components/RegulationDetailView.tsx` 与 `src/styles/tokens.css`，渲染标准化说明卡片（含 `收起/展开说明`、副行元数据、通栏`适用情形`与 `2×2` 四要素、缺省降级）。
- [x] 1.5 使用无头 Edge 渲染第二页标准化说明卡片展开/收起视觉截图核对，运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.6 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
