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

### Requirement: bluesign® BSBL v8.0 清洗规范化标准数据包
The project MUST provide `schemas/regulations/bsbl.json` conforming to `schemas/regulation-pack.schema.json`, cleaned from the archived BSBL v8.0 source (`code = "BSBL"`, `country_region = "GLOBAL"`, `industry = "通用,纺织皮革,高分子材料,化学助剂"`, `version = "v8.0 (2026-08-27)"`), including:
- Full standardized `profile` metadata documenting BSBL scope, non-CAS family/EC exclusions (zero `METRIC:` placeholders), material-specific scopes, and calculation notes;
- Clean chemical substance groups (`GRP_BSBL_*`) consolidating both the BSBL Main List and the de-torn Annex I Compilation without any broken PDF pagination prefixes (`(续)`, `+ ...开始`);
- Strictly checksum-verified single-CAS rules covering both Main List entries and Annex I individual members inheriting their governing category/parent limits, with multi-CAS cells split cleanly, all concentrations normalized to `ppm` (`mg/kg` 1:1, `μg/kg` ÷ 1000), relative references (`同上`, `适用组限值`, parent-child `—`) expanded, multi-scenario limits for the same CAS preserved via explicit `scope` disambiguation, `Usage ban`/`Usage restriction` mapped to `BLACKLIST`, `Monitoring`/usage-monitoring rules mapped to `CONDITIONAL`, and every covered BSBL CAS enriched with a non-empty simplified Chinese name in the offline catalog without overwriting existing `IECSC` or `MANUAL` entries.

#### Scenario: BSBL v8.0 数据包零源码改动入库、单位归一化与多情景/监控精准判定
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/bsbl.json` 至 SQLite 并检索全球/纺织皮革法规及典型多情景/监控/微克级 CAS（如 `111-41-1` AEEA 多场景、`60-00-4` EDTA 监控、`250 μg/kg → 0.25 ppm` 条目）
- **THEN** 全包零 `duplicate rule key` 与零非法 CAS 报错幂等入库，`Annex I` 无断页组名，`BSBL` 与 `EU_ROHS`/`CN_ROHS`/`EU_REACH_SVHC` 完全共存隔离，所有新增 CAS 在离线词库可查出简体中文名且无需修改 `src/` 或 `src-tauri/src/` 任何代码。

### Requirement: BSBL 源表全量合法 CAS 100% 集合完整度覆盖
`schemas/regulations/bsbl.json` MUST cover 100% (`1,356` unique checksum-valid CAS across `1,403` scenario rules) of all checksum-valid CAS entries present across both the BSBL Main List and Annex I in the archived source CSV (including `95-54-5` o-Phenylenediamine recovered from Main List group row 23 under `GRP_BSBL_AMINES` at `150.0 ppm`), without introducing any `METRIC:` placeholder or invalid CAS checksum.

#### Scenario: 补录 95-54-5 邻苯二胺后与源表全量合法 CAS 集合完全一致
- **WHEN** 将更新后的 `schemas/regulations/bsbl.json` 导入 SQLite 并核对源 CSV 全部合法 CAS 集合及 `95-54-5`
- **THEN** `BSBL` 写入 `1,403` 条规则（覆盖 `1,356` 个唯一合法 CAS，0 缺失），且 `95-54-5`（邻苯二胺）按 `150.0 ppm` 正常触发合规检查。

### Requirement: L1 法规清单索引与多源安全热更新机制
The system MUST enforce LF (`\n`) line endings across all files under `schemas/` via `.gitattributes` (`schemas/** text eol=lf`) and `scripts/generate_manifest.py` so local Windows/Linux builds and GitHub Raw/CDN responses produce identical byte-for-byte `sha256` digests, MUST publish `schemas/manifest.json` (generated from active L1 regulation JSON packs and the CAS catalog TSV with exact `sha256` digests) alongside `schemas/update-sources.json`, and MUST provide an L3 sync service supporting multi-source fallback (custom user mirror URL first, then ordered CDN/mirror endpoints), strict SHA-256 verification prior to database mutation, atomic idempotent regulation re-import without modifying `projects`, `evaluation_results`, or `MANUAL` CAS catalog entries, and non-blocking graceful degradation when offline.

#### Scenario: 多源法规热更新与离线/篡改安全防护
- **WHEN** 远端 `manifest.json` 出现新版法规包或新增法规包时，客户端执行检查并触发热更新；或遇到断网、主源不可达或下载内容 SHA-256 不匹配
- **THEN** 有可用镜像时自动切换备用源校验并热导入最新法规与词典且保留全部用户项目记录与 `MANUAL` 别名；断网或校验失败时安全拦截回滚且不阻塞主界面使用。

#### Scenario: 跨平台检出与 GitHub Raw 拉取字节零换行漂移
- **WHEN** 在 Windows 工作区运行 `scripts/generate_manifest.py --check` 并对比远端 `raw.githubusercontent.com` 返回的法规 JSON 与 `iecsc_cas_catalog.tsv` SHA-256 摘要
- **THEN** 本地工作区文件、`manifest.json` 记录摘要与远端 HTTP 响应体字节完全一致（全部为 `\n`），热更新下载零 SHA-256 误报失败。

### Requirement: 欧盟 REACH 法规附录 XVII（2026 最新版 Entry 01–83）权威完整标准数据包
The project MUST provide `schemas/regulations/eu_reach_annex_xvii.json` conforming to `schemas/regulation-pack.schema.json` representing the consolidated EU REACH Annex XVII (`code = "EU_REACH_ANNEX_XVII"`, `country_region = "EU"`, `industry = "通用,涂料油墨,胶粘剂,高分子材料,纺织皮革,电子电器"`, `version = "EC 1907/2006 (截至 2026-11 (EU) 2026/2593 · Entry 01–83 现行79项)"`), including:
- Full standardized 9-field `profile` metadata detailing regulatory authority, all 2024–2026 amendments (including `(EU) 2024/1328` D4/D5/D6, `(EU) 2024/2462` PFHxA, `(EU) 2025/660` PAHs, `(EU) 2025/1090` DMAC/NEP, `(EU) 2025/1731` CMR update, `(EU) 2025/1988` PFAS firefighting foam, and 2026 updates), general calculation/exemption rules, and the 11 no-single-CAS/formula entries (`03`, `25`, `40`, `78`, `82`, and open families `18`, `47`, `68`, `75`, `79`, plus unnumbered App.1–6 salts) without inventing fake CAS numbers or `METRIC:` placeholders;
- Statutory substance groups cleanly separating aggregate sum restrictions (`GROUP_SUM` for Entry 20 tri/DBT/DOT organotins, Entry 46a NPE, Entry 51 phthalates, Entry 52 phthalates, Entry 68 C9–C14 PFCAs/related, Entry 73 TDFAs, Entry 79 PFHxA/related; and `kind = "ELEMENT"` for Entry 23 Cd, Entry 47 Cr(VI), Entry 63 Pb) from per-substance classification categories (`kind = "GROUP"` with `BLACKLIST` or `CONDITIONAL`);
- Strictly checksum-verified CAS rules (`2,892` unique valid CAS across `3,755` entry-scenario rules covering Entries 01–83 active restrictions including CMR Appendices 1–6, PAHs, heavy metals, diisocyanates, NMP/DMF/DMAC/NEP, formaldehyde, siloxanes D4–D6, PFAS, and clothing/tattoo appendices) preserving overlapping multi-entry restrictions via explicit `Entry XX` `scope` disambiguation without duplicate rule keys;
- Full coverage of simplified Chinese and English substance names for all newly introduced Annex XVII CAS numbers in `schemas/catalogs/iecsc_cas_catalog.tsv` without overwriting existing `IECSC` or `MANUAL` records, plus refreshed `schemas/manifest.json` digests.

#### Scenario: Annex XVII 全量幂等入库、多条目穿透与水性涂料典型 CAS 精准核查
- **WHEN** 导入 `schemas/regulations/eu_reach_annex_xvii.json` 与同步后的中文词库并核查水性配方典型物质及多条款重叠情景（如 `117-81-7` + `84-74-2` 触发 `Entry 51` `GROUP_SUM`、`50-00-0` 甲醛同时命中 `Entry 28/72/77`、`822-06-0` 六亚甲基二异氰酸酯触发 `Entry 74` 培训条件、`7440-02-0` 镍或无机铵盐触发无质量限值 `CONDITIONAL`）
- **THEN** 全部 79 项现行条款、分组与 3,755 条规则零 `duplicate rule key` 与零非法 CAS 报错幂等入库且与既有 4 部法规完全共存；`Entry 51` 多邻苯加超触发 `GroupAggregationWarning`；`Entry 77` 空气仓释放条件不再因 `limit_value = null` 误报 `0 ppm Fail`；`Entry 72` 不同限值物质不触发跨物质虚假加和报错；全量 2,892 个唯一 CAS 均可解析出简体中文名称并同步更新 `schemas/manifest.json`。
