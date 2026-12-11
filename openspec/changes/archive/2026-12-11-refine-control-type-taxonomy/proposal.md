# Proposal: Refine Orthogonal `control_type` Taxonomy Beyond Generic Training Label

## Why
Currently `TRAINING_OR_PROCESS` renders as `工艺/培训要求` (`须落实法定培训/工艺防护`) across four unrelated regulatory obligations:
- China Controlled Chemicals (`cn_controlled_chemicals_three_lists.json`): precursor / explosive precursor police filing and dual-lock ledger controls.
- Taiwan TCCSCA Concerned Chemicals (`tw_tccsca_controlled.json`): operational permits, labeling, and transaction logging.
- US EPA TSCA NMP (`us_voc_epa_scaqmd.json`): occupational exposure engineering / PPE controls and risk limits.
- EU REACH Annex XVII Entry 74 (`eu_reach_annex_xvii.json`): industrial/professional diisocyanate label warnings and user training (`>= 0.1%`).

Grouping filing/ledger, occupational exposure, and labeling obligations under `工艺/培训要求` causes users reviewing precursor or occupational rules to see irrelevant `"培训"` phrasing.

## What Changes
1. Add three semantically distinct L1 `control_type` enum values in `schemas/regulation-pack.schema.json` and `ALLOWED_CONTROL_TYPES` (`src-tauri/src/domain/regulation_pack.rs`):
   - `PERMIT_AND_FILING` (许可与备案监管 / 须落实法定许可、备案及台账管理)
   - `OCCUPATIONAL_CONTROL` (职业防护控制 / 须落实职业暴露工程防护与限值管理)
   - `LABEL_AND_USE` (标签与使用规范 / 须落实工业使用包装警示与合规规范)
2. Keep `TRAINING_OR_PROCESS` accepted in L1 schema/Rust allowlists for backward compatibility with cached SQLite snapshots and older packs, while remapping its UI presentation to `使用规范与防护` so obsolete `"工艺/培训要求"` phrasing is eliminated everywhere.
3. Reclassify the four bundled L1 regulation packs and their generator scripts (`scripts/build_four_wechat_packs.py`, `scripts/build_export_packs.py`, `scripts/enrich_rule_metadata.py`) and regenerate `schemas/manifest.json` so startup manifest reconciliation automatically refreshes existing SQLite DBs.
4. Centralize UI `control_type` formatting in `src/utils/complianceDisplay.ts` (removing duplicate label map in `src/components/RegulationDetailView.tsx`).

## Scope & Boundaries
- L2 core evaluation logic (`src-tauri/src/core/report.rs`) requires zero runtime code changes (`git diff == 0` in non-test code) because `control_type` is already passed cleanly via L1 IoC.
- Preserves backward compatibility with existing archived project history snapshots.
