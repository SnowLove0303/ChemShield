# Tasks: Remove Report Material-Note Column & Extract Concise Raw Material Name Only

- [x] 1. Create OpenSpec and locate all `material_note` render/parse sites.
- [x] 2. Remove `原料 / 备注` column from `ComplianceReportView.tsx`, simplify input label in `CasCheckView.tsx`, and keep only concise raw material name in `casBatchParser.ts`.
- [x] 3. Run `npm run build`, `node scripts/test_cas_batch_parser.mjs`, `check-ui-slop.mjs`, `openspec validate --all --strict`, archive OpenSpec, push to `main`, and replace-install local `output/ChemShield.exe`.
