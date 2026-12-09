# Tasks: Add Authoritative Regulation Source Vault & Decisive Verdicts

- [x] 1. Extend `schemas/regulation-pack.schema.json` and `scripts/generate_manifest.py` to support `regulation.source_documents` and SHA-256 verification of `schemas/sources/*.md`.
- [x] 2. Author and verify comprehensive authoritative source documents under `schemas/sources/*.md` for all 12 regulations, plus `scripts/import_source_doc.py` for importing additional local PDF/Word/Markdown source files.
- [x] 3. Eliminate vague boilerplate across `schemas/regulations/hsf_001.json` (all 171 rules) and audit all 12 packs for misclassified bans or vague `scope` wording; regenerate `schemas/manifest.json` and verify `check_pack_readability.py` + `generate_manifest.py --check`.
- [x] 4. Add idempotent `regulations.source_docs_json TEXT` migration in `src-tauri/src/infra/db/{schema.sql,mod.rs,repo.rs}` (preserving exact 5 tables) and wire `source_documents` loading in `src-tauri/src/domain/{regulation_pack.rs,sync.rs}`.
- [x] 5. Implement pure `ScenarioMatchState` in `src-tauri/src/core/report.rs` (Class D, zero business literals) so explicit scenario matches on zero-tolerance scenario bans emit decisive `CheckOutcome::Fail`, plus unit tests and independent `/ortho-audit` review.
- [x] 6. Expose `get_regulation_source_docs` and `search_regulation_source_docs` in `src-tauri/src/lib.rs` and `src-tauri/src/bin/chemshield_api.rs` (CLI + HTTP) for report citations and future Agent MCP integration (hidden from desktop UI).
- [x] 7. Update `src/components/RegulationDetailView.tsx` and `src/components/ComplianceReportView.tsx` to replace generic `条件限制` badges with concrete `control_type` labels and clear non-compliance vs obligation hierarchy.
- [x] 8. Run full verification (`npm run build`, `check-ui-slop.mjs`, `check-anti-hardcoding.mjs`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate --all --strict`), archive change, and commit.
