## ADDED Requirements

### Requirement: Peer Primary Navigation Module for Name-to-CAS Lookup
The desktop application SHALL provide a top-level primary navigation module `名称查 CAS` peer to `合规筛查`, offering instant offline ranked search over the local CAS catalog (Chinese name, English name, and industry abbreviations), controlled-regulation hit counts, batch name-to-CAS resolution, online authoritative lookup fallback (PubChem / Wikidata) with local caching, and one-click handoff into the compliance screening input table.

#### Scenario: Searching by Chinese name or industry abbreviation and sending to compliance check
- **WHEN** the user switches to `名称查 CAS` in the primary navigation bar and enters a chemical name or abbreviation (single or batch)
- **THEN** the application returns ranked CAS matches with controlled-regulation counts, allows online authoritative fallback if unmatched offline, and lets the user send selected CAS numbers directly into `合规筛查` for testing.
