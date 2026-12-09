# Design: Primary-Nav Name-to-CAS Lookup Module

- **Layering**:
  - `L1`: High-frequency coatings abbreviations appended/merged into `schemas/catalogs/iecsc_cas_catalog.tsv` + `manifest.json`.
  - `L3/Infra`: Offline ranked search (`exact > alias exact > prefix > substring`) in `src-tauri/src/infra/db/catalog.rs`, joining `compliance.db` rule counts for controlled-risk badges; online PubChem + Wikidata lookup in `src-tauri/src/domain/online_cas_lookup.rs` (zero L2 `core/` changes, zero `compliance.db` schema changes).
  - `L4`: Peer primary nav module `cas-lookup` (`名称查 CAS`) in `src/App.tsx` rendering `src/components/CasLookupView.tsx`, handing off selected CAS rows to `CasCheckView` via `launchContext`.
