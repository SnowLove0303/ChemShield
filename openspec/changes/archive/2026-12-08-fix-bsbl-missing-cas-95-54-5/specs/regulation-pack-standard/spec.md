## ADDED Requirements

### Requirement: BSBL 源表全量合法 CAS 100% 集合完整度覆盖
`schemas/regulations/bsbl.json` MUST cover 100% (`1,356` unique checksum-valid CAS across `1,403` scenario rules) of all checksum-valid CAS entries present across both the BSBL Main List and Annex I in the archived source CSV (including `95-54-5` o-Phenylenediamine recovered from Main List group row 23 under `GRP_BSBL_AMINES` at `150.0 ppm`), without introducing any `METRIC:` placeholder or invalid CAS checksum.

#### Scenario: 补录 95-54-5 邻苯二胺后与源表全量合法 CAS 集合完全一致
- **WHEN** 将更新后的 `schemas/regulations/bsbl.json` 导入 SQLite 并核对源 CSV 全部合法 CAS 集合及 `95-54-5`
- **THEN** `BSBL` 写入 `1,403` 条规则（覆盖 `1,356` 个唯一合法 CAS，0 缺失），且 `95-54-5`（邻苯二胺）按 `150.0 ppm` 正常触发合规检查。
