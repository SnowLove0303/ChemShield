## ADDED Requirements

### Requirement: Bundled WeChat-Derived 4 Regulation Packs & 2 Incremental Upgrades
The system SHALL bundle 4 additional authoritative L1 regulation packs (`CN_HJ_ECOLABEL_COATINGS`, `CN_CONTROLLED_CHEMICALS_THREE_LISTS`, `US_EU_FCM_COATINGS`, `TW_TCCSCA_CONTROLLED`) alongside their Markdown source documents (bringing total bundled regulations from 31 to 35), AND SHALL include the 2026-08 `IOS-MAT-0207` amendment substances (`111-76-2`, `15625-89-5`) in `IKEA_IOS_MAT` and the SGS 254th potential SVHC warning substance (`108-46-3`) in `EU_REACH_SVHC`, without modifying L2 engine logic or SQLite DDL.

#### Scenario: Import and evaluate 4 new packs and 2 incremental upgrades
- **WHEN** `CN_HJ_ECOLABEL_COATINGS`, `CN_CONTROLLED_CHEMICALS_THREE_LISTS`, `US_EU_FCM_COATINGS`, `TW_TCCSCA_CONTROLLED`, `IKEA_IOS_MAT`, and `EU_REACH_SVHC` are imported into SQLite and evaluated against representative formulations
- **THEN** all 4 new packs and 2 upgraded packs import idempotently with valid CAS numbers, 0 readability violations, and accurate threshold verdicts (including HJ 2537-2014 formaldehyde/glycol ether limits, China precursor/explosive/severely-restricted chemical hits, EU 2024/3190 BPA food-contact ban, Taiwan TCCSCA toxic/PFAS controls, IKEA `111-76-2`/`15625-89-5`, and SVHC `108-46-3` potential SVHC warning).
