# Proposal: Clarify Conditional Verdicts & Add Scenario Filtering (`clarify-conditional-verdicts-and-scenario-filter`)

## Why
Across the 12 shipped regulation packs, 3,074 rules are `CONDITIONAL` (1,261 with `limit_value = null`). Currently, `core::report` collapses four distinct legal mechanisms—specific-use bans (e.g. REACH Annex XVII consumer-retail/skin-contact/tattoo-ink bans), exposure/warning-label lists (US CA Prop 65), tiered multi-product limits (CN VOC, AfPS GS), and customer controlled-substance lists without published ppm caps (HSF-001)—into a single vague message (`条件受限（实测 ... / 无单一质量限值），需核实适用条件`). Users cannot quickly tell what actually fails or whether a clause even applies to their product.

## What Changes
- **L1 Schema & Rule Metadata Enrichment**: Extend `schemas/regulation-pack.schema.json` with two optional rule fields: `control_type` (`LIMIT`, `BAN`, `SCENARIO_BAN`, `EXPOSURE_LABEL`, `TIERED_LIMIT`, `CUSTOMER_LIST`, `TRAINING_OR_PROCESS`) and `applicable_tags` (`string[]` using orthogonal `dimension:value` tokens across `audience`, `sector`, and `contact`), and enrich all 12 packs in `schemas/regulations/*.json` + regenerate `schemas/manifest.json`.
- **SQLite 5-Table Preservation**: Add nullable `rule_meta_json TEXT` column to `regulation_rules` via idempotent `ALTER TABLE` migration (preserving the exact 5-table schema).
- **L2 Pure Engine Primitives (Class D, zero business literals)**: Add `CheckOutcome::NotApplicable` (`场景不适用`), optional `ScenarioProfile` set-intersection filtering (`rule_matches_scenario`), and `control_type`-driven direct explanations incorporating concise `scope` directly without vague `"无单一质量限值"` boilerplate.
- **L4 Desktop & Regulation Library UX**:
  - Add an optional, compact **产品场景（可选，自动过滤无关条款）** selector in the check picker modal (`CasCheckView.tsx`).
  - Surface clear control-type labels, direct action-oriented verdict text, expandable multi-rule breakdown, and `场景不适用` count in `ComplianceReportView.tsx` and `RegulationLibraryView.tsx`.
