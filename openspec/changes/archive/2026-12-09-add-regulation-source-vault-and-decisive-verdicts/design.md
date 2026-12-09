# Design: Authoritative Regulation Source Vault & Decisive Verdicts

## Architecture & L0–L4 Layering
- **L0**: Standard `source_documents` JSON schema contract and `ScenarioMatchOutcome` structural enum (`Universal`, `ExplicitMatch`, `NoProfile`, `Disjoint`).
- **L1 (`schemas/sources/*.md`, `schemas/regulation-pack.schema.json`, `schemas/regulations/*.json`, `schemas/manifest.json`)**:
  - Each of the 12 regulations gets a structured authoritative source document in `schemas/sources/<code_lower>.md` detailing official citations, full entry/clause requirements, tiered limit tables, exemption schedules, and test/calculation methods.
  - Each regulation pack references its source document(s) via optional `regulation.source_documents` (metadata + `path` or inline `content_markdown`), hashed in `schemas/manifest.json`.
  - Clean `HSF_001` (all 171 rules) and audit all 12 packs to remove vague boilerplate (`原规范仅提供...`, `未设统一...`) and ensure every banned substance uses `BLACKLIST` + `BAN` while tiered/scenario rules have explicit concrete conditions.
- **L2 (`src-tauri/src/core/report.rs`) — Class D Axiom 85 Universality Proof**:
  1. *Context-stripped*: Zero regulation codes, country names, CAS literals, or domain-specific strings in `core/report.rs`.
  2. *Cannot be externalized*: Distinguishing whether a rule's `applicable_tags` matched *explicitly* against an active `ScenarioProfile` vs passively when no profile was supplied (`ScenarioMatchState::{MatchedExplicitly, MatchedPassively, NotApplicable}`) is a pure set-theoretic evaluation primitive.
  3. *Universal invariant*: Given any rule with `limit_value == None`, non-empty `applicable_tags`, and `is_zero_tolerance_when_applicable` (derived structurally from L1 `rule_mode`/`control_type` flag or explicit `limit_value == Some(0.0)`):
     - If `ScenarioMatchState::NotApplicable` → `CheckOutcome::NotApplicable`.
     - If `ScenarioMatchState::MatchedExplicitly` and `bounds > 0` → `CheckOutcome::Fail` (decisive non-compliance).
     - If `ScenarioMatchState::MatchedPassively` (caller did not specify scenario) → `CheckOutcome::ReviewRequired` with the concrete scope text.
  4. *Orthogonal variants*: Holds identically for EU REACH Annex XVII skin-contact bans, ZDHC MRSL process bans, and any custom textile/automotive/medical regulation pack with `dimension:value` tags.
- **L3 (`src-tauri/src/infra/db/*`, `src-tauri/src/domain/regulation_pack.rs`, `src-tauri/src/domain/sync.rs`, `src-tauri/src/bin/chemshield_api.rs`)**:
  - Preserve exact 5 SQLite tables; add nullable `regulations.source_docs_json TEXT` with idempotent `ALTER TABLE` migration.
  - Load referenced `schemas/sources/*.md` into `regulations.source_docs_json` during import & hot-sync (verified by SHA-256 in `manifest.json`).
  - Expose read-only query APIs (`get_regulation_source_docs`, `search_regulation_source_docs`) for report citations and future Agent MCP integration (NOT rendered in desktop UI).
- **L4 (`src/components/RegulationDetailView.tsx`, `src/components/ComplianceReportView.tsx`, `src-tauri/src/lib.rs`)**:
  - Hide raw `source_docs_json` from desktop UI views.
  - Display `control_type` label instead of generic `条件限制` in `RegulationDetailView.tsx` and sharpen `EXPOSURE_LABEL` / `SCENARIO_BAN` / `FAIL` visual hierarchy in `ComplianceReportView.tsx`.

## File Change Ledger (Dual Ledger)
### Intended Changes (Causal)
- `schemas/regulation-pack.schema.json`, `schemas/sources/*.md` (12 authoritative source docs), `schemas/regulations/*.json`, `schemas/manifest.json`, `scripts/generate_manifest.py`, `scripts/enrich_rule_metadata.py`, `scripts/import_source_doc.py`: L1 source corpus + rule de-vagueness cleanup.
- `src-tauri/src/infra/db/schema.sql`, `src-tauri/src/infra/db/mod.rs`, `src-tauri/src/infra/db/repo.rs`: Idempotent `regulations.source_docs_json TEXT` column + read/search queries (exact 5 tables preserved).
- `src-tauri/src/domain/regulation_pack.rs`, `src-tauri/src/domain/sync.rs`: Parse/validate/sync `source_documents` into `regulations.source_docs_json`.
- `src-tauri/src/core/report.rs`: Pure `ScenarioMatchState` + decisive `Fail` on explicit scenario match for zero-tolerance scenario bans + unit tests.
- `src-tauri/src/lib.rs`, `src-tauri/src/bin/chemshield_api.rs`, `src-tauri/tests/*`: Expose `get_regulation_source_docs` & `search_regulation_source_docs` CLI/HTTP/Tauri endpoints + integration tests.
- `src/components/RegulationDetailView.tsx`, `src/components/ComplianceReportView.tsx`: Eliminate generic `条件限制` badge when `control_type` is present; clarify `EXPOSURE_LABEL` & `FAIL` display.

### Preserved As-Is
- `src-tauri/src/core/cas.rs`: Pure CAS checksum & interval math untouched.
- `src-tauri/src/domain/project_service.rs`: Project isolation, archive toggle, and clear-all untouched.
- `src/utils/casBatchParser.ts`: Smart batch paste recognizer untouched.
- Desktop UI `RegulationDetailView.tsx` / `RegulationLibraryView.tsx` layout: Raw source documents intentionally NOT rendered in UI.
