## ADDED Requirements
### Requirement: Canonical Regulation Taxonomy and Non-Mass Limit Text
All bundled regulation packs MUST use the canonical 6-market `country_region` taxonomy and 7-category orthogonal `industry` taxonomy, and rules governed by non-mass limits (such as exposure safe harbors, release rates, or VOC g/L limits) MUST populate `limit_text` with concrete numeric thresholds.

#### Scenario: Exposure and release rules carry explicit limit_text
- **WHEN** a regulation pack defines rules regulated by daily exposure (`ug/day`), surface release (`ug/cm²/周`), emission (`mg/m³`), or volume concentration (`g/L`)
- **THEN** `limit_text` records the exact statutory threshold and is persisted in `regulation_rules.rule_meta_json` without adding new SQLite tables.
