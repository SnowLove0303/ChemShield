## 1. L1 Schema & L2 Core Primitives (`core::cas`, `core::report`)
- [x] 1.1 Add L1 `schemas/undisclosed-cas-tokens.json` schema file and load it via `core::cas` (`CasSubjectKind`, `validate_cas_batch`, suppressing false duplicate warnings on `Undisclosed` while keeping bogus/empty CAS errors intact).
- [x] 1.2 Add `CheckOutcome::MissingCas` (`缺 CAS 待核实`) and `missing_cas_count` (`#[serde(default)]`) in `core::report`, updating `tally_outcome`, `compute_overall_verdict`, and unit tests.

## 2. L3 Services, Parsers & Export Sync
- [x] 2.1 Update `project_service.rs`, `catalog.rs` (skip undisclosed tokens), `casBatchParser.ts`, and `sdsFileParser.ts` (allow L1 undisclosed tokens in CAS columns / concentration-backed freetext while guarding prose sentences).
- [x] 2.2 Update `complianceDisplay.ts`, `reportExportModel.ts`, `reportExcelExporter.ts`, `reportPdfExporter.ts`, `CasCheckView.tsx`, `ComplianceReportView.tsx`, and `ProjectRecordsView.tsx` to render `缺 CAS` badges, summary notices, and exports.

## 3. Verification & Deployment
- [x] 3.1 Verify on real `BL-8129A msds_CN 冠志.pdf` extraction + mixed/CBI-only/error cases; run `pnpm test`, `pnpm build`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and independent OrthoAudit review.
- [x] 3.2 Archive OpenSpec, validate strict, commit & push to `origin main`, rebuild `ChemShield.exe` locally and verify SHA-256.
