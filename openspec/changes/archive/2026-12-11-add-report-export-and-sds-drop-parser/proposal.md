# Change: One-Click Compliance Report Export (Excel/PDF) & Drag-Drop SDS/Formula File Parser

## Why
Currently, ChemShield users can view compliance results inside the desktop UI and paste text into the batch recognizer, but still have to manually screenshot/copy tables when delivering compliance summaries to QA, sales, or customers, and must manually open supplier SDS PDFs or BOM spreadsheets to copy-paste ingredient lists. Adding one-click Excel/PDF report export and direct drag-drop file parsing closes the last-mile workflow gap for R&D and compliance engineers.

## What Changes
1. **REQ-01 — One-Click Compliance Report Export (`.xlsx` & `.pdf`)**:
   - Extract a unified L3 export normalization model (`src/utils/reportExportModel.ts`) supporting both live `ComplianceReport` (`ComplianceReportView`) and archived `EvaluationHistoryDetail` (`ProjectRecordsView`).
   - Add pure client-side multi-sheet Excel (`.xlsx`) workbook generation (`src/utils/reportExcelExporter.ts`, powered by existing `xlsx`) with Overview, Substance Matrix, Regulation Details, and Group Warnings sheets.
   - Add formal A4 paginated CJK HTML-to-PDF rendering (`src/utils/reportPdfExporter.ts` + Rust Tauri command `export_report_pdf_file` / `write_binary_export_file`) paired with native OS Save-As dialog (`tauri-plugin-dialog`) so users get a clean, vector-text Chinese PDF in one click, with scope choice (`全部明细` vs `仅受控与警示项`).
2. **REQ-02 — Drag-Drop & File-Picker SDS/BOM Parser (PDF/Excel/Word/CSV/TXT)**:
   - Add an L3 format-extraction adapter (`src/utils/sdsFileParser.ts`) normalizing `.xlsx/.xls/.csv` (UTF-8 + GB18030 fallback), `.docx` (`jszip` + XML table/paragraph extraction), `.doc` (reusing existing `parseLegacyDocBytes`), `.pdf` (`pdfjs-dist` coordinate-aware row/column reconstruction + scanned-PDF detection), and `.txt/.md/.tsv` into Tab-delimited lines, filtered by CAS check-digit arithmetic, and fed directly into the SSOT `parseCasBatchText`.
   - Wire both Tauri v2 native OS file drop (`onDragDropEvent` + Rust `read_local_files_base64`), HTML5 drop fallback, and a toolbar `导入文件` picker into `CasCheckView` with append/overwrite confirmation when rows already exist.
3. **REQ-03 — Explicit Scope Exclusion**:
   - Do NOT modify `CasLookupView` Phase 2 (international inventory lookups) or add ChemShield MCP server endpoints in this change.

## Impact
- Affected specs: `compliance-report`, `cas-input-validation`.
- Zero changes to L2 regulatory rules (`src-tauri/src/core/`) or SQLite DDL (`schema.sql`).
- New npm deps: `pdfjs-dist`, `@tauri-apps/plugin-dialog`; new Cargo dep: `tauri-plugin-dialog` (and `base64` or clean lightweight encoder if not already in tree).
