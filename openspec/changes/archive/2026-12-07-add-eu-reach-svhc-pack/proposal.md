# Change: 扩充欧盟 REACH SVHC（253 项）授权候选清单 L1 法规数据包与离线名录词条

## Why
当前系统仅内置欧盟 RoHS 2.0 与中国 RoHS 两部电子电器法规，尚未覆盖化学品及出口供应链最核心的通用法规 **欧盟 REACH 高度关注物质（SVHC）授权候选清单（截至 2026-02-04 第 36 批共 253 项）**。完成 [svhc_253_research.json](file:///F:/项目/通用级法律法规系统/docs/svhc_253_research.json) 调研并经用户裁定方案 A 后，须以纯 L1 数据包方式接入系统，做到零源码改动即可实现 `0.1% w/w (1000 ppm)` 筛查、Art.33/SCIP 义务预警与全部冷门 SVHC CAS 中文名覆盖。

## What Changes
- **L1 通用法规数据包 (`schemas/regulations/eu_reach_svhc.json`)**：
  - 依据 `schemas/regulation-pack.schema.json` 与 `docs/svhc_253_research.json`，由 Swarm `reg-packer` 生成完整 L1 法规数据包 `EU_REACH_SVHC`（`country_region: "EU"`、`industry: "通用"`、`version: "EC 1907/2006 (2026-02 第36批 · 253项)"`）；
  - 按 ECHA Article 57 四大核心危害分类定义共享组别：`GRP_SVHC_CMR`（致癌/致突变/生殖毒性）、`GRP_SVHC_PBT_VPVB`（持久性/生物蓄积性/毒性）、`GRP_SVHC_ED`（内分泌干扰特性）、`GRP_SVHC_ELOC`（等效高度关注危害）；
  - 采用用户确认的 **方案 A**：展开 235 个官方含 CAS 条目的 **317 个去重合法 CAS 号** 以及 18 个无单一 CAS 家族条目的 **27 个不重复代表性母体/成员 CAS 号**（合计 **344** 条合法 `BLACKLIST` 规则，统一 `limit_value: 1000.0`, `limit_unit: "ppm"`，各规则 `scope` 注明列入日期、Article 57 理由与家族归属），并将那 18 项无单一官方 CAS 家族完整清单及 Art.33/Art.7(2)/SCIP 合规口径清晰记录在标准化 `regulation.profile` 中。
- **L1 离线词库与数据库同步 (`schemas/catalogs/iecsc_cas_catalog.tsv`, `output/cas_catalog.db`, `output/compliance.db`, `output/schemas/`)**：
  - 补充 344 个 SVHC CAS 中尚未被离线词库收录条目的简体中文名称与官方英文名称至 `iecsc_cas_catalog.tsv` 与 `output/cas_catalog.db`（绝不覆盖现有 `IECSC` 或 `MANUAL` 条目）；
  - 通过既有 `import_packs` CLI 幂等导入 `eu_reach_svhc.json` 至 `output/compliance.db` 并同步 `output/schemas/`；
  - 补充 `regulation_pack_tests.rs` 集成测试校验 `eu_reach_svhc.json` 幂等导入、344 CAS 合法性及与 `EU_ROHS` 共存隔离性。

## Impact
- L1：`schemas/regulations/eu_reach_svhc.json`、`schemas/catalogs/iecsc_cas_catalog.tsv`、`output/compliance.db`、`output/cas_catalog.db`、`output/schemas/`
- Test：`src-tauri/tests/regulation_pack_tests.rs`
- Zero-Touch：`src-tauri/src/core/`、`src-tauri/src/infra/`、`src/` 业务逻辑均零改动。
