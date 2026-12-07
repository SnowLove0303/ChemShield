# regulation-pack-standard Specification

## Purpose
定义可插拔外部法律法规数据包（JSON）的通用标准契约、CAS 入口校验位门禁、幂等事务导入行为以及作为标杆的欧盟 RoHS / 中国 RoHS 10 项及其子物质数据范围。

## Requirements

### Requirement: 通用可插拔法规数据包标准与 CAS 校验门禁
The importer MUST load external regulation JSON packs conforming to `schemas/regulation-pack.schema.json` (including optional structured `regulation.profile` metadata covering `authority`, `status`, `effective_date`, `source_ref`, `applicable_scenarios`, `controlled_objects`, `core_requirements`, `exemption_rules`, and `calculation_method`), MUST validate every CAS entry using standard check-digit arithmetic in L2 `core::cas` (allowing explicit non-CAS metric keys only when prefixed with `METRIC:`), and MUST atomically upsert the regulation, standardized profile, shared substance groups, and rules into SQLite without modifying engine source code for new regulations.

#### Scenario: 异构外部法规包零源码改动幂等导入
- **WHEN** 使用通用导入器先后导入不同国家、行业和规则模式的外部 JSON 数据包（包括携带完整 `profile` 或省略可选 `profile` 字段、以及共享同一 `substance_groups.code` 的多部法规）
- **THEN** 共享组别按 `code` 幂等复用不冲突，标准化 `profile` 准确入库并在重复导入时幂等更新，无需改动 Rust 核心源码。

#### Scenario: 非法 CAS 校验位或缺失组别引用被拦截
- **WHEN** 外部法规包中存在校验位错误的 `cas_no` 或引用了未定义的 `group_code`
- **THEN** 导入器在入库前报错拒绝整包写入（事务回滚），数据库不残留半截脏数据。

### Requirement: EU RoHS 与 中国 RoHS 10 项及子物质标杆数据包
The project MUST provide `schemas/regulations/eu_rohs.json` and `schemas/regulations/cn_rohs.json` tagged with `industry = "电子电器"` and full standardized `profile` overview metadata written in plain, readable compliance wording covering all 10 restricted RoHS items (Cd at 100 ppm; Pb, Hg, Cr(VI), PBB, PBDE, DEHP, BBP, DBP, DIBP at 1000 ppm) and their verified sub-substance CAS entries, with concise standard identifiers in `version`, homogeneous material scope, and clear exemption notes.

#### Scenario: 欧盟与中国 RoHS 标杆包完整入库与跨组穿透
- **WHEN** 将 `eu_rohs.json` 与 `cn_rohs.json` 导入 SQLite 并按国家（`EU` / `CN`）与行业（`电子电器`）检索
- **THEN** 两部法规均完整入库（含精炼标准号及通俗易懂的五要素 `profile` 说明）且各自关联 10 个核心受控组别及全部子物质规则；同时命中铅和六价铬的化合物（如 `7758-97-6`）同时关联 `ELM_PB` 与 `ELM_CR6` 且不产生主键冲突。

### Requirement: EU REACH SVHC 253 项高度关注物质（SVHC）标准数据包
The project MUST provide `schemas/regulations/eu_reach_svhc.json` conforming to `schemas/regulation-pack.schema.json`, representing the EU REACH Candidate List of SVHCs (253 entries as of batch 36 / 2026-02-04, `code = "EU_REACH_SVHC"`, `country_region = "EU"`, `industry = "通用"`, `version = "EC 1907/2006 (2026-02 第36批 · 253项)"`) with full standardized `profile` overview metadata (covering Article 33, Article 7(2), SCIP obligations, and the 18 no-single-CAS UVCB/family entries), four Article 57 hazard classification groups (`GRP_SVHC_CMR`, `GRP_SVHC_PBT_VPVB`, `GRP_SVHC_ED`, `GRP_SVHC_ELOC`), and **344** deduplicated checksum-valid CAS `BLACKLIST` rules (`317` unique official CAS numbers + `27` unique representative parent/member CAS numbers from the 18 family entries) each enforced at `1000.0 ppm` (`0.1% w/w`), with all missing SVHC CAS names also available in the offline Chinese chemical name catalog without overwriting existing `IECSC` or `MANUAL` records.

#### Scenario: EU REACH SVHC 数据包幂等导入、正己烷与 BPAF 精准预警及中文名称覆盖
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/eu_reach_svhc.json` 后，对第 36 批新增的 `110-54-3`（正己烷）与 `1478-61-1`（BPAF 代表母体）分别执行低浓度（`0.05 %`）与高浓度（`0.2 %`）比对并查询中文名
- **THEN** 法规包零源码改动幂等导入 4 个危害分组与 344 条有效 CAS 规则；高浓度触发 `超标`，低浓度触发 `受限警示` 并附带 `0.1% (1000 ppm)` 与 Article 57 理由/家族说明；全量 344 个 CAS 均稳定解析出简体中文名称。
