# Change: Support Undisclosed / Trade-Secret CAS Entries (Scheme A) Across Ingestion, Validation, Report & Export

## Why
Real supplier MSDS/SDS documents (such as `BL-8129A msds_CN 冠志.pdf` Section 3.2: `封闭型脂肪族聚异氰酸酯 | 商业机密 | 35-45%`) frequently disclose major polymer or proprietary components with `商业机密` (or `CBI` / `Trade Secret` / `Confidential`) in the CAS column. Previously, batch/file parsers silently discarded these rows and L2 `core::cas` blocked manual entry with an error, causing up to 45% of a formulation to vanish from compliance reports. Under Scheme A, undisclosed CAS placeholders must be accepted cleanly at ingestion/validation while explicitly surfacing `缺 CAS 待核实` warnings across reports, archived history, and Excel/PDF exports without breaking known-CAS evaluation or confusing standard check-digit error checks.

## What Changes
1. **L1 Pluggable Undisclosed Token Schema**:
   - Add `schemas/undisclosed-cas-tokens.json` defining recognized trade-secret/undisclosed CAS placeholders (e.g., `商业机密`, `保密`, `未公开`, `未披露`, `不公开`, `无CAS`, `缺CAS`, `CBI`, `Trade Secret`, `Confidential`, `Proprietary`, `Undisclosed`, `Withheld`) so L2/L3 code carries zero hardcoded business literals.
2. **L2 Pure Core Support (`core::cas` & `core::report`)**:
   - Add `CasSubjectKind` (`StandardCas`, `Undisclosed`) on `ValidatedCasRow` (`#[serde(default)]`) and allow undisclosed tokens via IoC-injected/L1 token matcher: `status = Warning`, `status_label = "缺 CAS"`, `can_run_check = true`, exempt from cross-row CAS duplicate warnings, while preserving strict check-digit/format errors for invalid numeric CAS (`7439-92-2`) or empty CAS with concentration.
   - Add `CheckOutcome::MissingCas` (`label_zh = "缺 CAS 待核实"`, `severity_rank = 4`) and `missing_cas_count: usize` (`#[serde(default)]`) on `RegulationSectionSummary` & `ComplianceReportSummary`:
     - Undisclosed ingredients never match `rules_by_cas` (neither `PASS`, `NOT_LISTED`, nor `FAIL`), deterministically emit `MissingCas` with clear missing-CAS explanation, trigger `OverallVerdict::Risk` (`"存在缺 CAS 待核实项"`) when no higher failure exists, and keep standard CAS rows evaluated normally.
3. **L3 ACL Parsers, Project Snapshots & Exporters**:
   - Update `casBatchParser.ts` (consuming the shared L1 JSON tokens) to capture undisclosed CAS placeholders in CAS table columns and concentration-bearing freetext lines while rejecting prose false positives (such as `"本文件含商业机密"` without concentration or CAS column anchor).
   - Update `project_service.rs`, `catalog.rs` (skip undisclosed tokens from CAS missing-name telemetry), `complianceDisplay.ts`, `reportExportModel.ts`, `reportExcelExporter.ts`, `reportPdfExporter.ts`, `ComplianceReportView.tsx`, and `ProjectRecordsView.tsx` to render and export `缺 CAS` KPI counts and warning callouts consistently.

## Impact
- Affected specs: `cas-input-validation`, `compliance-report`.
- Backward compatibility: All new JSON/Rust fields use `#[serde(default)]` so existing SQLite project snapshots deserialize without migration.
