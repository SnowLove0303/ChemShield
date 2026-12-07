## MODIFIED Requirements
### Requirement: EU RoHS 与 中国 RoHS 10 项及子物质标杆数据包
The project MUST provide `schemas/regulations/eu_rohs.json` and `schemas/regulations/cn_rohs.json` tagged with `industry = "电子电器"` and full standardized `profile` overview metadata written in plain, readable compliance wording covering all 10 restricted RoHS items (Cd at 100 ppm; Pb, Hg, Cr(VI), PBB, PBDE, DEHP, BBP, DBP, DIBP at 1000 ppm) and their verified sub-substance CAS entries, with concise standard identifiers in `version`, homogeneous material scope, and clear exemption notes.

#### Scenario: 欧盟与中国 RoHS 标杆包完整入库与跨组穿透
- **WHEN** 将 `eu_rohs.json` 与 `cn_rohs.json` 导入 SQLite 并按国家（`EU` / `CN`）与行业（`电子电器`）检索
- **THEN** 两部法规均完整入库（含精炼标准号及通俗易懂的五要素 `profile` 说明）且各自关联 10 个核心受控组别及全部子物质规则；同时命中铅和六价铬的化合物（如 `7758-97-6`）同时关联 `ELM_PB` 与 `ELM_CR6` 且不产生主键冲突。
