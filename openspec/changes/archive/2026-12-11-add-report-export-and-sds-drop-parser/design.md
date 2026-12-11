# Design: Report Export (Excel/PDF) & SDS/Formula Drag-Drop Parser

## 1. Tripartite Separation (三元分账：Engine Primitives / Pluggable Schema / Sample Fixtures)
- **Engine Primitives (`L2` / Pure Format & Geometry Primitives)**:
  - `src-tauri/src/core/cas.rs` & `src-tauri/src/core/report.rs` remain untouched (`git diff == 0` in `src-tauri/src/core/`).
  - Pure structural algorithms in `src/utils/`: CAS check-digit validator (`isValidCasCheckDigit`), coordinate-based PDF X/Y line-column reconstruction (`reconstructPdfLinesFromTextItems`), DOCX XML `<w:tbl>` / `<w:p>` traversal, CSV UTF-8/GB18030 decoding, unified `ReportExportDocument` projector, and A4 HTML/XLSX renderers. Zero regulation/customer/product literals.
- **Pluggable Policy & Templates (`L1` / Export Sheet & Document Templates)**:
  - Sheet column schemas, outcome display labels, and A4 print layout tokens live in declarative descriptor tables rather than scattered UI conditionals.
- **Boundary ACL & Native Bridge (`L3` / `L4`)**:
  - `src-tauri/src/lib.rs`: Thin Tauri commands `read_local_files_base64`, `write_binary_export_file`, and `export_html_to_pdf_file` (with explicit extension allowlist validation, temp-file cleanup, and Edge/WebView2 PDF generation).
  - `src/components/CasCheckView.tsx`, `ComplianceReportView.tsx`, `ProjectRecordsView.tsx`: Thin presentation, native drag-overlay state, append/overwrite prompt, and export menu triggers.

## 2. Class A–D Triage & Axiom 85 4-Dimensional Universality Proof
- **Class A / Class B (Instance/Regulation Policy)**: None. Zero hardcoded regulation codes, supplier formats (no "Akzo/Nippon/BASF" regex branches), or substance names in parsers or exporters.
- **Class C (Boundary Dirty Input Normalization — L3 ACL)**:
  - All external supplier SDS PDFs, GBK CSVs, legacy `.doc` files, merged-cell `.xlsx` sheets, and malformed PDF text streams are normalized in L3 (`sdsFileParser.ts` + `casBatchParser.ts`) into canonical `CasInputRow[]` before crossing into `core::cas` / `core::report`.
- **Class D (Universal Export & File-Ingestion Infrastructure — L3/L4)**:
  1. **Situation Stripping**: Works identically if all 55 WeChat sample files and all 35 built-in regulations are swapped out for arbitrary custom datasets.
  2. **Why Not Externalizable to L1 JSON**: File binary decoding (ZIP/XML/CFB/PDF streams), OS file drop events, OS Save-As dialogs, and XLSX/PDF binary serialization are procedural I/O capabilities rather than declarative thresholds.
  3. **Universal Invariant**: Every file parser reduces heterogeneous document containers to `(line_text, optional \t columns)` using structural/coordinate invariants + modulo-10 CAS check-digit verification; every exporter projects any `ComplianceReport` or `EvaluationHistoryDetail` through one `ReportExportDocument` interface so live and archived reports never diverge.
  4. **>= 2 Orthogonal Verification Scenarios**: Verified across heterogeneous supplier SDS PDFs (multi-column Section 3 tables, scanned image PDFs), multi-sheet `.xlsx`/GBK `.csv`, `.docx`/legacy `.doc` tables, plus both live `ComplianceReport` and sanitized/full archived `EvaluationHistoryDetail` exports into `.xlsx` and `.pdf`.

## 3. Human-in-the-Loop & Agent Equivalence (Axiom 89)
- Interactive file drop / file-dialog flows sit strictly in L4 UI; underlying pure TypeScript parsers (`parseSdsFileBytes`, `buildReportWorkbook`, `buildComplianceReportHtml`) and headless Rust commands accept explicit byte/path payloads directly so automated Vitest/Rust tests and CLI/API workflows exercise the exact same export/parsing logic without requiring GUI interaction.
