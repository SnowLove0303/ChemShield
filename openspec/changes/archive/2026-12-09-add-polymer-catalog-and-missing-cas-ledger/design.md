# Design: Backend Missing-CAS Ledger in `cas_catalog.db`

- **Storage Isolation**: `cas_missing_names` lives in the companion system database `cas_catalog.db` (zero changes to `compliance.db`'s strict 5-table schema or L2 `core/` logic).
- **Zero-Noise Validation**: Every candidate CAS passes `normalize_cas` before insertion; invalid strings are discarded; CAS numbers with an existing non-empty `name_zh` in `cas_catalog` are skipped.
- **Auto-Resolution**: Both `upsert_manual_cas_name` and `sync_catalog_from_tsv_reader` mark matching `cas_missing_names` rows as `RESOLVED` with timestamp once a Chinese name exists.
- **Zero Frontend Intrusion**: Recording happens silently in backend Tauri commands (`lookup_cas_catalog_names` and `evaluate_compliance_batch`); no UI prompts or extra buttons are added.
