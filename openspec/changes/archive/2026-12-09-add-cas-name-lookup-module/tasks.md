# Tasks: Primary-Nav Name-to-CAS Lookup Module (Phase 1)

- [x] 1. Create OpenSpec and inspect `src/App.tsx` primary navigation architecture.
- [x] 2. Enrich `iecsc_cas_catalog.tsv` + local `cas_catalog.db` with coatings/waterborne abbreviations; implement offline ranked search, batch search, controlled-regulation count enrichment, and online PubChem/Wikidata fallback in Rust + unit tests.
- [x] 3. Add peer primary nav module `名称查 CAS` in `src/App.tsx` and build `src/components/CasLookupView.tsx` + styles in `src/styles/tokens.css` (single instant search, batch name lookup, online fallback + cache, copy CAS, and one-click `加入检测`).
- [x] 4. Run full verification (`npm run build`, `check-ui-slop.mjs`, `DOT_COUNT=0`, `cargo clippy`, `cargo test`, `openspec validate --all --strict`), archive OpenSpec, push to `main`, and replace-install local `output/ChemShield.exe`.
