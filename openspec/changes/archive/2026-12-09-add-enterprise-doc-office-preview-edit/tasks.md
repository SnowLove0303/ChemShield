# Tasks: In-App Office Preview & Editing

- [x] 1. Install `docx-preview`, `xlsx`, `jszip`, and `docx` frontend packages.
- [x] 2. Add `read_enterprise_doc_attachment_base64` and `update_enterprise_doc_attachment_base64` in `src-tauri/src/domain/enterprise_docs.rs` + Tauri commands in `src-tauri/src/lib.rs` + unit test.
- [x] 3. Implement `src/components/EnterpriseDocOfficeViewer.tsx` supporting PDF, DOCX (preview + edit write-back), XLSX/XLS (multi-sheet preview + cell edit write-back), ZIP tree preview, and legacy DOC fallback.
- [x] 4. Integrate `EnterpriseDocOfficeViewer` into `src/components/EnterpriseDocsView.tsx` and add styles in `src/styles/tokens.css`.
- [x] 5. Run full verification (`npm run build`, `check-ui-slop.mjs`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate --all --strict`), archive change, and push to `main`.
