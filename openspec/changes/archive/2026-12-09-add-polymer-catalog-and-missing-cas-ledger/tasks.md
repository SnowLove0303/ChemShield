# Tasks: Polymer CAS Catalog Backfill & Silent Backend Missing-CAS Ledger

- [x] 1. Create OpenSpec and inspect catalog hooks.
- [x] 2. Enrich `schemas/catalogs/iecsc_cas_catalog.tsv` with common coating/polymer/resin CAS numbers (incl. `9009-54-5`) and regenerate `schemas/manifest.json`.
- [x] 3. Implement `cas_missing_names` table, silent auto-recording, auto-resolution, incremental startup seeding, and unit tests in `src-tauri/src/infra/db/catalog.rs` and `src-tauri/src/lib.rs`.
- [x] 4. Run full verification (`cargo clippy`, `cargo test`, `openspec validate --all --strict`), sync local `cas_catalog.db`, archive OpenSpec, push to `main`, and replace-install local `output/ChemShield.exe`.
