# regulation-pack-standard Specification

## Purpose
定义可插拔外部法律法规数据包（JSON）的通用标准契约、CAS 入口校验位门禁、幂等事务导入行为以及作为标杆的欧盟 RoHS / 中国 RoHS 10 项及其子物质数据范围。

## Requirements

### Requirement: 通用可插拔法规数据包标准与 CAS 校验门禁
The importer MUST load external regulation JSON packs conforming to `schemas/regulation-pack.schema.json` (including optional structured `regulation.profile` metadata covering `authority`, `status`, `effective_date`, `source_ref`, `applicable_scenarios`, `controlled_objects`, `core_requirements`, `exemption_rules`, and `calculation_method`, and optional per-rule `control_type` and `applicable_tags` metadata), MUST validate every CAS entry using standard check-digit arithmetic in L2 `core::cas` (allowing explicit non-CAS metric keys only when prefixed with `METRIC:`), MUST atomically upsert the regulation, standardized profile, shared substance groups, and rules (with serialized optional rule metadata) into SQLite without modifying engine source code for new regulations, and all shipped regulation packs (`schemas/regulations/*.json`) MUST pass automated readability verification (`scripts/check_pack_readability.py`) ensuring plain, intelligible Chinese in `profile`, `groups[].name_zh`, and `rules[].scope` free of untranslated English phrases, table-migration lineage notes, row numbers, or opaque regulatory jargon.

#### Scenario: 异构外部法规包零源码改动幂等导入
- **WHEN** 使用通用导入器先后导入不同国家、行业和规则模式的外部 JSON 数据包（包括携带完整 `profile`、`control_type`、`applicable_tags` 或省略可选字段、以及共享同一 `substance_groups.code` 的多部法规）
- **THEN** 共享组别按 `code` 幂等复用不冲突，标准化 `profile` 与规则元数据准确入库并在重复导入时幂等更新，无需改动 Rust 核心源码。

#### Scenario: 非法 CAS 校验位或缺失组别引用被拦截
- **WHEN** 外部法规包中存在校验位错误的 `cas_no` 或引用了未定义的 `group_code`
- **THEN** 导入器在入库前报错拒绝整包写入（事务回滚），数据库不残留半截脏数据。

#### Scenario: 五部内置法规数据包全部通过全中文通俗可读性自动化门禁
- **WHEN** 运行 `python scripts/check_pack_readability.py` 检查全部已发布 L1 法规数据包
- **THEN** 全部 5 部法规的 `profile`、分组名与适用范围均 0 残留英文场景词、0 导表行号/继承注释、0 生僻术语、0 竖线 `|` 与 0 中圆点 `·` 拼接，全部为自然流畅的中文短句，普通业务人员可直接阅读理解。

### Requirement: EU RoHS 与 中国 RoHS 10 项及子物质标杆数据包
The project MUST provide `schemas/regulations/eu_rohs.json` and `schemas/regulations/cn_rohs.json` tagged with `industry = "电子电器"` and full standardized `profile` overview metadata written in plain, readable compliance wording covering all 10 restricted RoHS items (Cd at 100 ppm; Pb, Hg, Cr(VI), PBB, PBDE, DEHP, BBP, DBP, DIBP at 1000 ppm) and their verified sub-substance CAS entries, with concise standard identifiers in `version`, homogeneous material scope, and clear exemption notes.

#### Scenario: 欧盟与中国 RoHS 标杆包完整入库与跨组穿透
- **WHEN** 将 `eu_rohs.json` 与 `cn_rohs.json` 导入 SQLite 并按国家（`EU` / `CN`）与行业（`电子电器`）检索
- **THEN** 两部法规均完整入库（含精炼标准号及通俗易懂的五要素 `profile` 说明）且各自关联 10 个核心受控组别及全部子物质规则；同时命中铅和六价铬的化合物（如 `7758-97-6`）同时关联 `ELM_PB` 与 `ELM_CR6` 且不产生主键冲突。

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
The project MUST provide `schemas/regulations/eu_reach_annex_xvii.json` conforming to `schemas/regulation-pack.schema.json` representing the consolidated EU REACH Annex XVII (`code = "EU_REACH_ANNEX_XVII"`, `country_region = "EU"`, `industry = "通用,涂料油墨,胶粘剂,高分子材料,纺织皮革,电子电器"`, `version = "EC 1907/2006 (截至 2026-11 (EU) 2026/2593 · Entry 01–83 现行79项)"`), written with concise plain-Chinese `profile` wording (free of internal engine enum names and keeping `2026/2593` and non-CAS scope coverage clear) and succinct human-readable `scope` phrases without pipe-delimited duplication walls, covering all 79 active entries across 32 statutory/category groups and **3,755** checksum-valid CAS rules (`2,892` unique valid CAS).

#### Scenario: Annex XVII 全量幂等入库、多条目穿透与水性涂料典型 CAS 精准核查
- **WHEN** 导入 `schemas/regulations/eu_reach_annex_xvii.json` 与同步后的中文词库并核查水性配方典型物质及多条款重叠情景（如 `117-81-7` + `84-74-2` 触发 `Entry 51` `GROUP_SUM`、`50-00-0` 甲醛同时命中 `Entry 28/72/77`、`822-06-0` 六亚甲基二异氰酸酯触发 `Entry 74` 培训条件、`7440-02-0` 镍或无机铵盐触发无质量限值 `CONDITIONAL`）
- **THEN** 全部 79 项现行条款、分组与 3,755 条规则零 `duplicate rule key` 与零非法 CAS 报错幂等入库且与既有 4 部法规完全共存；`profile` 与 `scope` 精简通俗可读；`Entry 51` 多邻苯加超触发 `GroupAggregationWarning`；`Entry 77` 空气仓释放条件不误报 `0 ppm Fail`；`Entry 72` 不同限值物质不触发跨物质虚假加和报错。

### Requirement: Regulation Pack Metadata and Authoritative Source Documents
Each regulation pack MUST support optional `regulation.source_documents` referencing authoritative clause-by-clause source documents stored in `schemas/sources/*.md` and verified via SHA-256 in `schemas/manifest.json`.

#### Scenario: Pack import loads authoritative source documents and forbids vague boilerplate
- **WHEN** a regulation pack with `source_documents` is imported or hot-synced
- **THEN** the importer validates and persists the source documents into `regulations.source_docs_json` for report citation and MCP/API retrieval without displaying raw full-text in the desktop UI
- **AND** all 12 bundled packs contain concrete per-category limits or explicit ban/obligation criteria with zero generic placeholder boilerplate.

### Requirement: Canonical Regulation Taxonomy and Non-Mass Limit Text
All bundled regulation packs MUST use the canonical 6-market `country_region` taxonomy and 7-category orthogonal `industry` taxonomy, and rules governed by non-mass limits (such as exposure safe harbors, release rates, or VOC g/L limits) MUST populate `limit_text` with concrete numeric thresholds.

#### Scenario: Exposure and release rules carry explicit limit_text
- **WHEN** a regulation pack defines rules regulated by daily exposure (`ug/day`), surface release (`ug/cm²/周`), emission (`mg/m³`), or volume concentration (`g/L`)
- **THEN** `limit_text` records the exact statutory threshold and is persisted in `regulation_rules.rule_meta_json` without adding new SQLite tables.

### Requirement: P0 and P1 Enterprise and Toy/Coating Regulation Packs
The bundled L1 regulation library SHALL include 23 authoritative regulation packs adding `PPG_RMIR_RSL`, `CHEMSEC_SIN_LIST`, `IKEA_IOS_MAT`, `MATTEL_HASBRO_BV`, and `EU_EN71_3`, and upgrading `CN_VOC_STANDARDS` with `GB 30981.2-2025` (effective 2026-06-01), each accompanied by an authoritative Markdown source document under `schemas/sources/`.

#### Scenario: Importing and evaluating all 23 regulation packs idempotently
- **WHEN** `import_packs` loads the 23 bundled packs into SQLite
- **THEN** all 5 new packs and the upgraded `CN_VOC_STANDARDS` pack import without errors, expose their authoritative source documents, and evaluate concrete CAS thresholds accurately.

### Requirement: 31-Regulation Global, Regional and Key-Account Compliance Library
The bundled L1 regulation library SHALL include 31 authoritative regulation packs adding `GADSL`, `SONY_SS00259`, `EU_PPWR_PACKAGING`, `CN_GB4806_10_FCM`, `US_CPSIA_ASTM_F963`, `OEKO_TEX_STANDARD_100`, `CN_NEW_POLLUTANTS`, and `JP_CSCL_KR_KREACH`, each aligned to 2025–2026 official revisions with verified CAS check-digits, concrete numeric/ban limits, and an authoritative Markdown source document under `schemas/sources/`.

#### Scenario: Importing and evaluating all 8 newly added 2025–2026 packs
- **WHEN** `import_packs` loads the 8 new global/regional/key-account packs into SQLite
- **THEN** all 8 packs import idempotently with their authoritative source docs and accurately evaluate 2025–2026 thresholds (including EU PPWR 25 ppb PFAS, OEKO-TEX 10 ppm BPA, GB 4806.10-2025 PAA 0.01 ppm, ASTM F963-23 90 ppm lead, Sony SS-00259 24th Ed, and Japan CSCL UV-328/Dechlorane Plus bans).

### Requirement: Bundled WeChat-Derived 4 Regulation Packs & 2 Incremental Upgrades
The system SHALL bundle 4 additional authoritative L1 regulation packs (`CN_HJ_ECOLABEL_COATINGS`, `CN_CONTROLLED_CHEMICALS_THREE_LISTS`, `US_EU_FCM_COATINGS`, `TW_TCCSCA_CONTROLLED`) alongside their Markdown source documents (bringing total bundled regulations from 31 to 35), AND SHALL include the 2026-08 `IOS-MAT-0207` amendment substances (`111-76-2`, `15625-89-5`) in `IKEA_IOS_MAT` and the SGS 254th potential SVHC warning substance (`108-46-3`) in `EU_REACH_SVHC`, without modifying L2 engine logic or SQLite DDL.

#### Scenario: Import and evaluate 4 new packs and 2 incremental upgrades
- **WHEN** `CN_HJ_ECOLABEL_COATINGS`, `CN_CONTROLLED_CHEMICALS_THREE_LISTS`, `US_EU_FCM_COATINGS`, `TW_TCCSCA_CONTROLLED`, `IKEA_IOS_MAT`, and `EU_REACH_SVHC` are imported into SQLite and evaluated against representative formulations
- **THEN** all 4 new packs and 2 upgraded packs import idempotently with valid CAS numbers, 0 readability violations, and accurate threshold verdicts (including HJ 2537-2014 formaldehyde/glycol ether limits, China precursor/explosive/severely-restricted chemical hits, EU 2024/3190 BPA food-contact ban, Taiwan TCCSCA toxic/PFAS controls, IKEA `111-76-2`/`15625-89-5`, and SVHC `108-46-3` potential SVHC warning).

### Requirement: Orthogonal Non-Numeric `control_type` Action Taxonomy
The L1 regulation pack schema and importer SHALL support distinct non-numeric obligation categories (`PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, and `LABEL_AND_USE`) alongside `LIMIT`, `BAN`, `SCENARIO_BAN`, `EXPOSURE_LABEL`, `TIERED_LIMIT`, and `CUSTOMER_LIST`, while preserving read compatibility with legacy `TRAINING_OR_PROCESS` records. Bundled China precursor/explosive chemical packs and Taiwan TCCSCA concern rules SHALL declare `PERMIT_AND_FILING`, US TSCA NMP risk rules SHALL declare `OCCUPATIONAL_CONTROL`, and EU REACH Annex XVII Entry 74 diisocyanate rules SHALL declare `LABEL_AND_USE`, with `schemas/manifest.json` matching every SHA-256 hash.

#### Scenario: Permit, occupational, and labeling packs import with exact SHA-256 manifest verification
- **GIVEN** updated L1 packs for CN controlled chemicals, TW TCCSCA, US VOC/TSCA, and EU REACH Annex XVII
- **WHEN** `scripts/generate_manifest.py --check` and Rust pack importers validate the packs
- **THEN** all rule `control_type` values pass `ALLOWED_CONTROL_TYPES` and every SHA-256 digest in `schemas/manifest.json` verifies cleanly
