## ADDED Requirements

### Requirement: EU REACH SVHC 253 项高度关注物质（SVHC）标准数据包
The project MUST provide `schemas/regulations/eu_reach_svhc.json` conforming to `schemas/regulation-pack.schema.json`, representing the EU REACH Candidate List of SVHCs (253 entries as of batch 36 / 2026-02-04, `code = "EU_REACH_SVHC"`, `country_region = "EU"`, `industry = "通用"`, `version = "EC 1907/2006 (2026-02 第36批 · 253项)"`) with full standardized `profile` overview metadata (covering Article 33, Article 7(2), SCIP obligations, and the 18 no-single-CAS UVCB/family entries), four Article 57 hazard classification groups (`GRP_SVHC_CMR`, `GRP_SVHC_PBT_VPVB`, `GRP_SVHC_ED`, `GRP_SVHC_ELOC`), and **344** deduplicated checksum-valid CAS `BLACKLIST` rules (`317` unique official CAS numbers + `27` unique representative parent/member CAS numbers from the 18 family entries) each enforced at `1000.0 ppm` (`0.1% w/w`), with all missing SVHC CAS names also available in the offline Chinese chemical name catalog without overwriting existing `IECSC` or `MANUAL` records.

#### Scenario: EU REACH SVHC 数据包幂等导入、正己烷与 BPAF 精准预警及中文名称覆盖
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/eu_reach_svhc.json` 后，对第 36 批新增的 `110-54-3`（正己烷）与 `1478-61-1`（BPAF 代表母体）分别执行低浓度（`0.05 %`）与高浓度（`0.2 %`）比对并查询中文名
- **THEN** 法规包零源码改动幂等导入 4 个危害分组与 344 条有效 CAS 规则；高浓度触发 `超标`，低浓度触发 `受限警示` 并附带 `0.1% (1000 ppm)` 与 Article 57 理由/家族说明；全量 344 个 CAS 均稳定解析出简体中文名称。
