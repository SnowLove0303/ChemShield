## ADDED Requirements

### Requirement: bluesign® BSBL v8.0 清洗规范化标准数据包
The project MUST provide `schemas/regulations/bsbl.json` conforming to `schemas/regulation-pack.schema.json`, cleaned from the archived BSBL v8.0 source (`code = "BSBL"`, `country_region = "GLOBAL"`, `industry = "通用,纺织皮革,高分子材料,化学助剂"`, `version = "v8.0 (2026-08-27)"`), including:
- Full standardized `profile` metadata documenting BSBL scope, non-CAS family/EC exclusions (zero `METRIC:` placeholders), material-specific scopes, and calculation notes;
- Clean chemical substance groups (`GRP_BSBL_*`) consolidating both the BSBL Main List and the de-torn Annex I Compilation without any broken PDF pagination prefixes (`(续)`, `+ ...开始`);
- Strictly checksum-verified single-CAS rules covering both Main List entries and Annex I individual members inheriting their governing category/parent limits, with multi-CAS cells split cleanly, all concentrations normalized to `ppm` (`mg/kg` 1:1, `μg/kg` ÷ 1000), relative references (`同上`, `适用组限值`, parent-child `—`) expanded, multi-scenario limits for the same CAS preserved via explicit `scope` disambiguation, `Usage ban`/`Usage restriction` mapped to `BLACKLIST`, `Monitoring`/usage-monitoring rules mapped to `CONDITIONAL`, and every covered BSBL CAS enriched with a non-empty simplified Chinese name in the offline catalog without overwriting existing `IECSC` or `MANUAL` entries.

#### Scenario: BSBL v8.0 数据包零源码改动入库、单位归一化与多情景/监控精准判定
- **WHEN** 使用 `import_packs` 导入 `schemas/regulations/bsbl.json` 至 SQLite 并检索全球/纺织皮革法规及典型多情景/监控/微克级 CAS（如 `111-41-1` AEEA 多场景、`60-00-4` EDTA 监控、`250 μg/kg → 0.25 ppm` 条目）
- **THEN** 全包零 `duplicate rule key` 与零非法 CAS 报错幂等入库，`Annex I` 无断页组名，`BSBL` 与 `EU_ROHS`/`CN_ROHS`/`EU_REACH_SVHC` 完全共存隔离，所有新增 CAS 在离线词库可查出简体中文名且无需修改 `src/` 或 `src-tauri/src/` 任何代码。
