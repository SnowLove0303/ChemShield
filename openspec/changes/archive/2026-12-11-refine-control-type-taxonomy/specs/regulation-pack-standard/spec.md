## ADDED Requirements

### Requirement: Orthogonal Non-Numeric `control_type` Action Taxonomy
The L1 regulation pack schema and importer SHALL support distinct non-numeric obligation categories (`PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, and `LABEL_AND_USE`) alongside `LIMIT`, `BAN`, `SCENARIO_BAN`, `EXPOSURE_LABEL`, `TIERED_LIMIT`, and `CUSTOMER_LIST`, while preserving read compatibility with legacy `TRAINING_OR_PROCESS` records. Bundled China precursor/explosive chemical packs and Taiwan TCCSCA concern rules SHALL declare `PERMIT_AND_FILING`, US TSCA NMP risk rules SHALL declare `OCCUPATIONAL_CONTROL`, and EU REACH Annex XVII Entry 74 diisocyanate rules SHALL declare `LABEL_AND_USE`, with `schemas/manifest.json` matching every SHA-256 hash.

#### Scenario: Permit, occupational, and labeling packs import with exact SHA-256 manifest verification
- **GIVEN** updated L1 packs for CN controlled chemicals, TW TCCSCA, US VOC/TSCA, and EU REACH Annex XVII
- **WHEN** `scripts/generate_manifest.py --check` and Rust pack importers validate the packs
- **THEN** all rule `control_type` values pass `ALLOWED_CONTROL_TYPES` and every SHA-256 digest in `schemas/manifest.json` verifies cleanly
