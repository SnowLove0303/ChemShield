# Tasks: Add Enterprise Non-CAS Document Library

- [x] 1. Implement `src-tauri/src/domain/enterprise_docs.rs` with workspace-isolated CRUD, base64 attachment import, path-traversal protection, and unit tests.
- [x] 2. Wire Tauri commands (`list_enterprise_docs`, `get_enterprise_doc`, `save_enterprise_doc`, `import_enterprise_doc_file`, `delete_enterprise_doc`, `open_enterprise_doc_attachment`) in `src-tauri/src/lib.rs`.
- [x] 3. Add `企业法规库` navigation item in `src/config/navigation.ts` and route in `src/App.tsx`.
- [x] 4. Build `src/services/enterpriseDocs.ts`, `src/components/EnterpriseDocsView.tsx`, and styles in `src/styles/tokens.css`.
- [x] 5. Run full verification (`npm run build`, `check-ui-slop.mjs`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate --all --strict`), archive change, and commit.
