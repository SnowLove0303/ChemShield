## 1. L1 Schema, Pack Validator & Reclassification
- [x] 1.1 Add `PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, and `LABEL_AND_USE` to `schemas/regulation-pack.schema.json` and `ALLOWED_CONTROL_TYPES` in `src-tauri/src/domain/regulation_pack.rs` (retaining `TRAINING_OR_PROCESS` for legacy compatibility).
- [x] 1.2 Reclassify `cn_controlled_chemicals_three_lists.json` & `tw_tccsca_controlled.json` -> `PERMIT_AND_FILING`, `us_voc_epa_scaqmd.json` (NMP) -> `OCCUPATIONAL_CONTROL`, and `eu_reach_annex_xvii.json` (Entry 74) -> `LABEL_AND_USE`; sync `scripts/build_four_wechat_packs.py`, `scripts/build_export_packs.py`, and `scripts/enrich_rule_metadata.py`; regenerate and verify `schemas/manifest.json`.

## 2. L4 Display SSOT & Deduplication
- [x] 2.1 Update `src/utils/complianceDisplay.ts` (`CONTROL_TYPE_LABELS`, `CONTROL_TYPE_LIMIT_DISPLAY`, `CONTROL_TYPE_ACTION_PREFIX`) for all three refined categories and update legacy `TRAINING_OR_PROCESS` display fallback away from `工艺/培训要求`.
- [x] 2.2 Deduplicate `src/components/RegulationDetailView.tsx` by importing shared formatting helpers from `src/utils/complianceDisplay.ts`.

## 3. Verification, Audit & Archive
- [x] 3.1 Add tests covering `PERMIT_AND_FILING`, `OCCUPATIONAL_CONTROL`, `LABEL_AND_USE`, and `manifest.json` verification (`python scripts/generate_manifest.py --check`, `pnpm test`, `pnpm build`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, independent OrthoAudit).
- [x] 3.2 Archive OpenSpec change, validate strict, commit & push to `origin main`, rebuild `ChemShield.exe` locally with SHA-256 check.
