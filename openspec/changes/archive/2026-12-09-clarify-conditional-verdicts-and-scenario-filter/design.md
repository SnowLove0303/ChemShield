# Design: Clarify Conditional Verdicts & Scenario Filtering

## Architecture & L0–L4 Layering
- **L0**: Standard enum vocabulary for rule control obligations (`ControlType`) and `dimension:value` tag grammar.
- **L1 (`schemas/regulation-pack.schema.json`, `schemas/regulations/*.json`, `schemas/manifest.json`)**:
  - Optional rule fields:
    - `control_type`: `"LIMIT" | "BAN" | "SCENARIO_BAN" | "EXPOSURE_LABEL" | "TIERED_LIMIT" | "CUSTOMER_LIST" | "TRAINING_OR_PROCESS"`
    - `applicable_tags`: `string[]` (orthogonal `dimension:value` tokens: `audience:consumer|industrial`, `sector:coating_ink|adhesive|electronics|textile_leather|plastic_rubber|wood_water|other_specialized`, `contact:skin_contact|food_or_mouth`). Empty/omitted means universally applicable.
  - Enriched via deterministic script `scripts/enrich_rule_metadata.py` across all 12 packs, verified by `check_pack_readability.py` and `generate_manifest.py --check`.
- **L2 (`src-tauri/src/core/report.rs`) — Class D Axiom 85 Universality Proof**:
  1. *Context-stripped*: Zero regulation codes, country names, CAS literals, or domain-specific strings in `core/report.rs`.
  2. *Cannot be externalized*: Set-intersection applicability matching (`rule_matches_scenario`), `CheckOutcome::NotApplicable` severity ranking (`0`), and structured explanation formatting from `(control_type, limit_display, scope, concentration_bounds)` are core evaluation primitives.
  3. *Universal invariant*: For any rule with `(control_type, applicable_tags)` and any user `ScenarioProfile` map of `dimension -> selected_values`:
     - If a dimension has selected values in `profile` AND tags in `rule.applicable_tags`, the rule applies iff their intersection is non-empty.
     - For boolean contact dimensions (`contact:*`), when the user enables scenario filtering (`profile.active == true`) and does NOT check a specialized contact tag (e.g. `skin_contact`), rules strictly scoped to that contact tag resolve to `NotApplicable`.
  4. *>= 2 orthogonal scenarios*: Works identically across EU REACH Annex XVII (consumer vs industrial / skin-contact / tattoo-ink), US CA Prop 65 (exposure warning label), CN VOC / AfPS GS (tiered sector limits), and HSF-001 (customer controlled list).
- **L3 (`src-tauri/src/infra/db/*`, `src-tauri/src/domain/*`, `src-tauri/src/lib.rs`)**:
  - Exact 5 SQLite tables preserved; add idempotent `ALTER TABLE regulation_rules ADD COLUMN rule_meta_json TEXT`.
  - Pass optional `scenario_profile` through `report_service::execute_compliance_check` and Tauri command `generate_compliance_report` (default `None` preserves 100% backward compatibility for CLI/HTTP API and existing callers).
- **L4 (`src/services/report.ts`, `src/components/CasCheckView.tsx`, `src/components/ComplianceReportView.tsx`, `src/components/RegulationLibraryView.tsx`, `src/styles/tokens.css`)**:
  - Compact optional **产品场景** bar in the regulation picker modal (`CasCheckView.tsx`).
  - Action-first verdict layout in `ComplianceReportView.tsx` (clear outcome + control-type label + primary scope condition + expandable multi-rule detail + quiet `场景不适用` rows hidden in issue/controlled filters).
  - Plain human-readable limit column in `RegulationLibraryView.tsx` for rules without a single numeric limit (e.g., `特定用途禁用`, `按暴露量贴标`, `对照客户规格`).

## File Change Ledger (Causal vs Preserved)
### Intended Changes
- `schemas/regulation-pack.schema.json`, `schemas/regulations/*.json`, `schemas/manifest.json`, `scripts/enrich_rule_metadata.py`: L1 schema & rule metadata enrichment.
- `src-tauri/src/infra/db/schema.sql`, `src-tauri/src/infra/db/mod.rs`, `src-tauri/src/infra/db/repo.rs`, `src-tauri/src/domain/regulation_pack.rs`: Persist/load nullable `rule_meta_json` within the 5-table schema.
- `src-tauri/src/core/report.rs`: Add `ControlType`, `ScenarioProfile`, `CheckOutcome::NotApplicable`, `not_applicable_count`, set-intersection applicability check, and direct non-vague `control_type`-driven explanations + unit tests.
- `src-tauri/src/domain/report_service.rs`, `src-tauri/src/lib.rs`, `src-tauri/tests/regulation_pack_tests.rs`: Thread optional `scenario_profile` and add end-to-end tests.
- `src/services/report.ts`, `src/services/regulations.ts`, `src/components/CasCheckView.tsx`, `src/components/ComplianceReportView.tsx`, `src/components/RegulationLibraryView.tsx`, `src/styles/tokens.css`: Scenario picker UI + clear verdict & library display.

### Preserved As-Is
- `src-tauri/src/core/cas.rs`: Pure CAS checksum & interval math untouched.
- `src-tauri/src/domain/project_service.rs`, `src-tauri/src/domain/sync.rs`: Project isolation, archive toggle, and updater untouched (only ensure `CheckOutcome::NotApplicable` serialization/label compatibility if matched).
- `src/utils/casBatchParser.ts`: Smart batch paste recognizer untouched.
