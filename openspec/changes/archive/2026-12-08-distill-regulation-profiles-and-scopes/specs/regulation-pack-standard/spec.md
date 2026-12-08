## MODIFIED Requirements

### Requirement: 欧盟 REACH 法规附录 XVII（2026 最新版 Entry 01–83）权威完整标准数据包
The project MUST provide `schemas/regulations/eu_reach_annex_xvii.json` conforming to `schemas/regulation-pack.schema.json` representing the consolidated EU REACH Annex XVII (`code = "EU_REACH_ANNEX_XVII"`, `country_region = "EU"`, `industry = "通用,涂料油墨,胶粘剂,高分子材料,纺织皮革,电子电器"`, `version = "EC 1907/2006 (截至 2026-11 (EU) 2026/2593 · Entry 01–83 现行79项)"`), written with concise plain-Chinese `profile` wording (free of internal engine enum names and keeping `2026/2593` and non-CAS scope coverage clear) and succinct human-readable `scope` phrases without pipe-delimited duplication walls, covering all 79 active entries across 32 statutory/category groups and **3,755** checksum-valid CAS rules (`2,892` unique valid CAS).

#### Scenario: Annex XVII 全量幂等入库、多条目穿透与水性涂料典型 CAS 精准核查
- **WHEN** 导入 `schemas/regulations/eu_reach_annex_xvii.json` 与同步后的中文词库并核查水性配方典型物质及多条款重叠情景（如 `117-81-7` + `84-74-2` 触发 `Entry 51` `GROUP_SUM`、`50-00-0` 甲醛同时命中 `Entry 28/72/77`、`822-06-0` 六亚甲基二异氰酸酯触发 `Entry 74` 培训条件、`7440-02-0` 镍或无机铵盐触发无质量限值 `CONDITIONAL`）
- **THEN** 全部 79 项现行条款、分组与 3,755 条规则零 `duplicate rule key` 与零非法 CAS 报错幂等入库且与既有 4 部法规完全共存；`profile` 与 `scope` 精简通俗可读；`Entry 51` 多邻苯加超触发 `GroupAggregationWarning`；`Entry 77` 空气仓释放条件不误报 `0 ppm Fail`；`Entry 72` 不同限值物质不触发跨物质虚假加和报错。

### Requirement: EU REACH SVHC 253 项高度关注物质（SVHC）标准数据包
The project MUST provide `schemas/regulations/eu_reach_svhc.json` conforming to `schemas/regulation-pack.schema.json` (`code = "EU_REACH_SVHC"`, `country_region = "EU"`, `industry = "通用"`, `version = "EC 1907/2006 (2026-02 第36批 · 253项)"`) with plain-Chinese concise `profile` metadata (preserving `第 33` 条、`SCIP` and the `18 项` family entries note without developer jargon), succinct `SVHC #编号 · 核心危害` `scope` phrases, 4 Article 57 groups, and **344** checksum-valid CAS `BLACKLIST` rules at `1000.0 ppm`.

#### Scenario: EU REACH SVHC 数据包幂等导入、正己烷与 BPAF 精准预警及中文名称覆盖
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/eu_reach_svhc.json` 后，对第 36 批新增的 `110-54-3`（正己烷）与 `1478-61-1`（BPAF 代表母体）分别执行低浓度（`0.05 %`）与高浓度（`0.2 %`）比对并查询中文名
- **THEN** 法规包零源码改动幂等导入 4 个危害分组与 344 条有效 CAS 规则；高浓度触发 `超标`，低浓度触发 `受限警示` 并附带 `0.1% (1000 ppm)` 与精简 `SVHC` 范围说明；全量 344 个 CAS 均稳定解析出简体中文名称。

### Requirement: bluesign® BSBL v8.0 清洗规范化标准数据包
The project MUST provide `schemas/regulations/bsbl.json` conforming to `schemas/regulation-pack.schema.json` (`code = "BSBL"`, `country_region = "GLOBAL"`, `industry = "通用,纺织皮革,高分子材料,化学助剂"`, `version = "v8.0 (2026-08-27)"`) with concise plain-Chinese `profile` wording (noting non-CAS/EC families including `466-490-7` without engine jargon), clean `GRP_BSBL_*` groups without pagination artifacts, and succinct Chinese material/scenario `scope` phrases without repetitive test-method/pipe-wall concatenation while preserving distinct multi-scenario rule keys (`1,403` rules across `1,356` unique valid CAS).

#### Scenario: BSBL v8.0 数据包零源码改动入库、单位归一化与多情景/监控精准判定
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/bsbl.json` 至 SQLite 并检索全球/纺织皮革法规及典型多情景/监控/微克级 CAS（如 `111-41-1` AEEA 多场景、`60-00-4` EDTA 监控、`250 μg/kg → 0.25 ppm` 条目）
- **THEN** 全包零 `duplicate rule key` 与零非法 CAS 报错幂等入库，`Annex I` 无断页组名，`BSBL` 与其余 4 部法规完全共存隔离，所有新增 CAS 在离线词库可查出简体中文名且清单表格适用范围精简直观。
