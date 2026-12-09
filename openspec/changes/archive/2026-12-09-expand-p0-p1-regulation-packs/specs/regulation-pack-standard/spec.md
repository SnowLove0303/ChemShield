## ADDED Requirements

### Requirement: P0 and P1 Enterprise and Toy/Coating Regulation Packs
The bundled L1 regulation library SHALL include 23 authoritative regulation packs adding `PPG_RMIR_RSL`, `CHEMSEC_SIN_LIST`, `IKEA_IOS_MAT`, `MATTEL_HASBRO_BV`, and `EU_EN71_3`, and upgrading `CN_VOC_STANDARDS` with `GB 30981.2-2025` (effective 2026-06-01), each accompanied by an authoritative Markdown source document under `schemas/sources/`.

#### Scenario: Importing and evaluating all 23 regulation packs idempotently
- **WHEN** `import_packs` loads the 23 bundled packs into SQLite
- **THEN** all 5 new packs and the upgraded `CN_VOC_STANDARDS` pack import without errors, expose their authoritative source documents, and evaluate concrete CAS thresholds accurately.
