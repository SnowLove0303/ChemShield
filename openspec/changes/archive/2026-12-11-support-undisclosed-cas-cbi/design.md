# Design: Undisclosed / Trade-Secret CAS Handling (Scheme A)

## 1. Tripartite Separation (三元分账：Engine Primitives / Pluggable Schema / Sample Fixtures)
- **Pluggable Schema (`L1` — `schemas/undisclosed-cas-tokens.json`)**:
  - Declarative JSON list of case-insensitive undisclosed CAS placeholder tokens (`商业机密`, `保密`, `未公开`, `未披露`, `不公开`, `无CAS`, `缺CAS`, `CBI`, `Trade Secret`, `Confidential`, `Proprietary`, `Undisclosed`, `Withheld`, `Secret`).
  - Zero substance names, customer names, or supplier names stored in L1 or L2.
- **Engine Primitives (`L2` — `src-tauri/src/core/cas.rs`, `core/report.rs`)**:
  - `CasSubjectKind` (`StandardCas` | `Undisclosed`) and `validate_cas_batch_with_tokens(rows, undisclosed_tokens)`: parameterized subject classifier injected with L1 token slice (`&[&str]`).
  - `CheckOutcome::MissingCas` in `core::report`: orthogonal outcome variant handled purely by `CasSubjectKind::Undisclosed` dispatch before rule matching.
- **Boundary ACL & Presentation (`L3` / `L4`)**:
  - `casBatchParser.ts`: Structural table-column / freetext-concentration extraction using the same L1 JSON token table (`schemas/undisclosed-cas-tokens.json`).
  - `ComplianceReportView.tsx`, `ProjectRecordsView.tsx`, `reportExportModel.ts`, `reportExcelExporter.ts`, `reportPdfExporter.ts`: Render `缺 CAS 待核实` badges, banner callouts, and Excel/PDF rows uniformly via `complianceDisplay.ts`.
- **Blind-Test Verification**: Swapping `schemas/undisclosed-cas-tokens.json` for an orthogonal placeholder token (e.g., `"REDACTED_ID"`) requires `git diff == 0` in `core/` and `casBatchParser.ts` logic to classify and report it properly.

## 2. Class A–D Triage & Axiom 85 4-Dimensional Universality Proof
- **Class A / Class B**: None — placeholder tokens live in L1 JSON (`schemas/undisclosed-cas-tokens.json`).
- **Class C (L3 ACL Ingestion)**: `casBatchParser.ts` / `sdsFileParser.ts` normalize SDS tabular cells and concentration-paired prose expressions while guarding against non-ingredient prose sentences containing `"保密"`/`"商业机密"`.
- **Class D (Missing L2 Core Primitives — `CasSubjectKind::Undisclosed` & `CheckOutcome::MissingCas`)**:
  1. **Situation Stripping**: Holds even if `BL-8129A msds_CN 冠志.pdf` and all 35 built-in regulations are deleted; applies to any mixture or SDS globally where an ingredient's CAS is legally withheld as CBI.
  2. **Why Not Externalizable**: `core::cas` check-digit validation and `core::report` compliance verdict state machine (`CheckOutcome`, `OverallVerdict`, duplicate suppression, `rules_by_cas` dispatch) are procedural Rust enums/algorithms that must model `Undisclosed` as a distinct semantic state rather than coercing it into `PASS` or `FAIL`.
  3. **Universal Invariant**: Every input row partitions strictly into `{ Empty, InvalidError, StandardCas, Undisclosed }` — `Undisclosed` rows are allowed to proceed without false duplicate collisions, never bypass missing-CAS risk disclosure (`CheckOutcome::MissingCas` + `OverallVerdict::Risk`), and never pollute numeric CAS lookup/missing-name ledgers.
  4. **>= 2 Orthogonal Verification Scenarios**:
     - Variant 1: Mixed SDS PDF (`BL-8129A`-style: 1 `商业机密` 35-45% polymer + 3 valid numeric CAS) evaluated across blacklist & whitelist regulations.
     - Variant 2: Multi-row CBI formula (two different resins both marked `CBI` / `Trade Secret`) verifying zero false-positive duplicate-CAS warnings alongside `OverallVerdict::Risk`, vs an all-gibberish/bad-checksum input (`7439-92-2`) still blocked with `can_run_check = false`.

## 3. Bidirectional Counter-Examples
- **False-Positive Probe**: Page-header sentence `"本报告涉及商业机密，禁止外传"` without concentration or CAS column must NOT be parsed as an ingredient row; two separate rows both marked `商业机密` must NOT warn `"CAS 重复"`.
- **False-Negative Probe**: A row with `CAS = "Confidential"` + `"35-45%"` in an Excel/PDF Section 3 table, or a formula where known CAS pass while 40% resin is `商业机密`, MUST NOT be dropped or report `"未见超标"`.
