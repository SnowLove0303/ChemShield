## 1. Dependencies & Native Desktop Bridge
- [x] 1.1 Install `pdfjs-dist` and `@tauri-apps/plugin-dialog`, add `tauri-plugin-dialog = "2"` (and `dialog:default` capability) in `src-tauri`, and expose safe Tauri commands for reading dropped files, saving binary `.xlsx` files, and rendering A4 HTML to `.pdf`.
- [x] 1.2 Add deterministic PDF binary generation via Windows Edge headless (`msedge --headless=new --print-to-pdf`) with `WebView2 PrintToPdf` / browser print fallback and clean temp-file cleanup.

## 2. L3 Export Pipeline (Excel & PDF)
- [x] 2.1 Implement unified `ReportExportDocument` normalizer (`src/utils/reportExportModel.ts`) supporting both live `ComplianceReport` and archived `EvaluationHistoryDetail` (full and sanitized snapshots), respecting scope (`all` vs `controlled_or_issues`).
- [x] 2.2 Implement multi-sheet `.xlsx` exporter (`src/utils/reportExcelExporter.ts`) and A4 print-ready CJK HTML/PDF generator (`src/utils/reportPdfExporter.ts`) + export buttons/dropdown in `ComplianceReportView` and `ProjectRecordsView`.

## 3. L3 SDS / BOM Drag-Drop & File-Picker Parser
- [x] 3.1 Implement `src/utils/sdsFileParser.ts` supporting `.xlsx/.xls/.csv` (UTF-8 + GB18030), `.docx` (XML table/paragraph traversal), `.doc` (reusing `parseLegacyDocBytes`), `.pdf` (coordinate-aware X/Y table/line reconstruction + scanned-PDF warning), and `.txt/.md/.tsv`, with CAS check-digit filtering before `parseCasBatchText`.
- [x] 3.2 Wire `导入文件` button, HTML5 drop fallback, and Tauri v2 `onDragDropEvent` drop overlay into `CasCheckView` with append/overwrite choice when existing CAS rows are present.

## 4. Verification & Deployment
- [x] 4.1 Add automated frontend unit/integration tests (`reportExportModel`, `sdsFileParser` across Excel/CSV/DOCX/DOC/PDF coordinates/scanned-PDF, and CAS check-digit filtering) plus Rust tests (`cargo clippy --all-targets -- -D warnings`, `cargo test`, `pnpm build`).
- [x] 4.2 Archive OpenSpec change, validate strict, commit & push to `origin main`, rebuild local `ChemShield.exe`, sync/replace and relaunch for verification.
