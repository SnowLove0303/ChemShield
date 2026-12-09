# Tasks: Legacy `.doc` Preview/Edit & Compact Zoomable Reader

- [x] 1. Add three-tier `.doc` preview conversion/cache/fallback and `.doc -> .docx` save-upgrade support in `src-tauri/src/domain/enterprise_docs.rs` + unit tests.
- [x] 2. Update `src/services/enterpriseDocs.ts` types for `effective_format`, `converted_from_doc`, and `target_file_name`.
- [x] 3. Refactor `EnterpriseDocsView.tsx`, `EnterpriseDocOfficeViewer.tsx`, and `tokens.css` into a compact single-bar reader with zoom controls (`-`/`%`/`+`/fit-width + `Ctrl+Wheel`) and full `.doc` preview/edit support.
- [x] 4. Run full verification (`npm run build`, `check-ui-slop.mjs`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate --all --strict`), archive OpenSpec, push to `main`, and replace-install local `output/ChemShield.exe`.
