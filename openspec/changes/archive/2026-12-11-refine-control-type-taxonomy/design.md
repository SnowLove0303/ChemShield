# Design: Orthogonal Regulatory Action Taxonomy (`PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, `LABEL_AND_USE`)

## 1. Tri-Partite Architectural Separation (L0-L4 & Class A-D)
- **Engine Primitives (L2 Pure Core — `src-tauri/src/core/report.rs`)**:
  - `ReportRuleSpec.control_type: Option<String>` and `ComplianceCheckItem.primary_control_type` remain generic string tokens injected from L1 DB rules. Zero hardcoded regulatory business rules or enum switches in L2 (`git diff == 0` in non-test runtime code).
- **Pluggable Schema & L1 Data (`schemas/`, `src-tauri/src/domain/regulation_pack.rs`)**:
  - Extend `schemas/regulation-pack.schema.json` and `ALLOWED_CONTROL_TYPES` with `PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, and `LABEL_AND_USE`, keeping `TRAINING_OR_PROCESS` in allowlists for backward compatibility with older external packs / cached DBs.
  - Update 4 regulation packs and their Python builders (`build_four_wechat_packs.py`, `build_export_packs.py`, `enrich_rule_metadata.py`), then regenerate `schemas/manifest.json` via `scripts/generate_manifest.py` so SHA-256 hashes trigger automatic startup sync into existing user databases.
- **Presentation SSOT (L4 — `src/utils/complianceDisplay.ts` & `src/components/RegulationDetailView.tsx`)**:
  - Define display labels, null-limit fallback strings, and outcome action prefixes in `src/utils/complianceDisplay.ts` as SSOT.
  - Refactor `RegulationDetailView.tsx` to import shared helpers (`formatControlOrMode`, `formatDisplayLimit`) instead of duplicating `CONTROL_TYPE_LIMIT_LABELS`.

## 2. Axiom 85 4D Universality Check
- **Context Stripping**: All new enum categories (`PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, `LABEL_AND_USE`) model universal legal obligation mechanisms independent of any specific country, product, or regulation ID.
- **Non-Externalizability Check**: L1 schemas hold per-rule assignments; L3 allowlist validation enforces schema contract integrity against typos; L4 UI maps protocol codes to human-readable Chinese labels. L2 runtime stays `git diff == 0`.
- **Universal Invariant**: Regulatory control taxonomy distinguishes statutory compliance obligations orthogonally (permitting/filing vs occupational exposure protection vs downstream labeling/use specification) across arbitrary regulations.
- **Orthogonal Scenarios (`>= 2`)**:
  1. Filing/permit mechanism (`CN_CONTROLLED_CHEMICALS`, `TW_TCCSCA_CONTROLLED`): shows `许可与备案监管`.
  2. Occupational exposure control (`US_VOC_EPA_SCAQMD` NMP): shows `职业防护控制`.
  3. Downstream industrial labeling & training obligation (`EU_REACH_ANNEX_XVII` Entry 74): shows `标签与使用规范`.

## 3. Issue Resolution Mapping
- `[ISSUE-01]`: Eliminated irrelevant `"培训"` wording from non-training regulatory clauses while preserving explicit training & label requirements in EU REACH Entry 74 rule scope/explanation and avoiding breakage on historical snapshots.

## 4. Dual Authorization Lists

### Proposed Changes (with Causal Role)
1. **L1 Contract Schema**: `schemas/regulation-pack.schema.json`, `src-tauri/src/domain/regulation_pack.rs` (add 3 orthogonal control types, keep legacy token compatibility).
2. **L1 Regulation Data & Manifest**: `schemas/regulations/{cn_controlled_chemicals_three_lists,tw_tccsca_controlled,us_voc_epa_scaqmd,eu_reach_annex_xvii}.json`, `schemas/manifest.json`, and `scripts/{build_four_wechat_packs,build_export_packs,enrich_rule_metadata}.py` (reclassify rules cleanly & update manifest SHA-256).
3. **L4 Display SSOT**: `src/utils/complianceDisplay.ts`, `src/components/RegulationDetailView.tsx` (unified label tables, remove duplicated map, remap legacy `TRAINING_OR_PROCESS` label away from `工艺/培训要求`).
4. **Tests**: `tests/export_and_sds.test.ts`, `src-tauri/tests/regulation_pack_tests.rs` (verify parsing/import/rendering of `PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, `LABEL_AND_USE`, and zero `"工艺/培训要求"` clutter).

### Explicit Keep-Unchanged Commitments
- **Zero L2 Engine Logic Mutation**: `src-tauri/src/core/report.rs` runtime logic remains untouched.
- **Zero Numerical Limit / Verdict Outcome Change**: Quantitative limits (`limit_value`, `rule_mode`, `CheckOutcome::ReviewRequired`/`Fail`) remain unchanged.
- **Zero Backward-Incompatibility**: Archived project snapshots containing `TRAINING_OR_PROCESS` still load cleanly and render safely without crash or missing labels.
