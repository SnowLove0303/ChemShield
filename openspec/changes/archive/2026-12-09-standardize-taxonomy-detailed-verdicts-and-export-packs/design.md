# Design: Standardize Taxonomy, Detailed Verdicts & Export Market Packs

## Architecture & L0–L4 Layering
- **L0**: Canonical `limit_text` optional string field on rule specification schema (`schemas/regulation-pack.schema.json`).
- **L1 (`schemas/regulations/*.json`, `schemas/sources/*.md`, `schemas/manifest.json`)**:
  - Standardize `country_region` (6 values) and `industry` (7 orthogonal values) across all 18 packs (12 existing + 6 new).
  - Populate concrete `limit_text` for every rule where `limit_value` is `null` and a non-mass limit exists (NSRL/MADL `ug/day`, nickel release `ug/cm²/周`, formaldehyde emission `mg/m³`, VOC `g/L`).
  - Author 6 new regulation packs + expand `CN_VOC_STANDARDS` + build 18 authoritative source documents in `schemas/sources/*.md`.
- **L2 (`src-tauri/src/core/report.rs`) — Class D Axiom 85 Universality Proof**:
  1. *Context-stripped*: Zero regulation codes, country names, CAS numbers, or unit-specific business prose in `core/report.rs`.
  2. *Cannot be externalized*: Selecting `limit_display` from `(limit_value, limit_unit, limit_text, rule_mode)` and formatting non-truncated conditional explanations with `limit_display` + `scope` is a pure structural formatting primitive.
  3. *Universal invariant*: For any rule where `limit_value` is `None` and `limit_text` is `Some(non_empty)`, `format_rule_limit` returns `limit_text` verbatim; `build_conditional_explanation` always includes both `limit_display` (when concrete) and `scope` so no exposure/release threshold is hidden.
  4. *Orthogonal variants*: Works identically for Prop 65 `ug/day`, REACH `ug/cm²/周` / `mg/m³`, VOC `g/L`, or any future domain unit without touching L2.
- **L3 (`src-tauri/src/infra/db/repo.rs`, `src-tauri/src/domain/regulation_pack.rs`, `src-tauri/src/domain/report_service.rs`)**:
  - Persist `limit_text` inside existing `regulation_rules.rule_meta_json` (`RuleMeta.limit_text`, exact 5 SQLite tables preserved, zero schema DDL change needed).
- **L4 (`src/services/regulations.ts`, `src/components/RegulationDetailView.tsx`, `src/components/ComplianceReportView.tsx`)**:
  - Display `rule.limit_text` in `RegulationDetailView.tsx` limit column when `limit_value === null`.
  - In `ComplianceReportView.tsx`, always show the concrete limit (`limit_display`) and detailed explanation/scope directly in the verdict cell instead of replacing it with a generic `control_type` prefix that hides the numeric exposure/release limit.

## File Change Ledger (Dual Ledger)
### Intended Changes (Causal)
- `schemas/regulation-pack.schema.json`, `schemas/regulations/*.json` (12 updated + 6 new), `schemas/sources/*.md` (18 authoritative source docs), `schemas/manifest.json`, `scripts/build_authoritative_sources.py`, `scripts/build_export_packs.py`, `scripts/import_source_doc.py`: L1 taxonomy standardization, `limit_text` extraction, and 6 new export packs + CN GB expansion.
- `src-tauri/src/infra/db/repo.rs`, `src-tauri/src/domain/regulation_pack.rs`, `src-tauri/src/domain/report_service.rs`: Persist/load `RuleMeta.limit_text` in `rule_meta_json`.
- `src-tauri/src/core/report.rs`: Add `limit_text` to `ReportRuleSpec`, pass into `format_rule_limit` and `build_conditional_explanation` + unit tests + independent `/ortho-audit`.
- `src-tauri/tests/regulation_pack_tests.rs`, `src-tauri/tests/api_service_tests.rs`: Update taxonomy assertions & add end-to-end tests for all 6 new export packs + concrete `limit_text` verdicts.
- `src/services/regulations.ts`, `src/components/RegulationDetailView.tsx`, `src/components/ComplianceReportView.tsx`: Display concrete `limit_text` and full detailed verdict explanation.

### Preserved As-Is
- `src-tauri/src/core/cas.rs`: Pure CAS checksum & interval math untouched.
- `src-tauri/src/infra/db/schema.sql`: Exact 5 SQLite tables untouched (reuses `rule_meta_json`).
- `src-tauri/src/domain/project_service.rs`, `src-tauri/src/domain/sync.rs`: Project isolation & hot-sync untouched.
- `src/utils/casBatchParser.ts`: Smart batch paste recognizer untouched.
