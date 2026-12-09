# Design: Enterprise Non-CAS Document Library

## Architecture & L0–L4 Layering
- **L1 (Workspace-Local Private Data)**: `<workspace_data_dir>/enterprise_docs/index.json` and `<workspace_data_dir>/enterprise_docs/attachments/<doc_id>_<safe_filename>`. Never bundled into Git or public releases; isolated per workspace.
- **L2**: Untouched (`core/cas.rs`, `core/report.rs` unchanged — zero L2 mutation).
- **L3 (`src-tauri/src/domain/enterprise_docs.rs`)**: Atomic JSON index persistence, filename sanitization (preventing path traversal), base64 decoding for imported attachments, UTF-8 text preview extraction for text/Markdown files, and full-text category/keyword filtering.
- **L4 (`src-tauri/src/lib.rs`, `src/services/enterpriseDocs.ts`, `src/components/EnterpriseDocsView.tsx`, `src/config/navigation.ts`, `src/App.tsx`, `src/styles/tokens.css`)**: Thin IPC commands + split-pane browse/edit/import view with zero `·` middle-dot separators and zero UI-slop.

## File Change Ledger
### Intended Changes
- `src-tauri/src/domain/enterprise_docs.rs`, `src-tauri/src/domain/mod.rs`, `src-tauri/src/lib.rs`: Workspace-isolated enterprise document repository + 6 Tauri commands + unit tests.
- `src/config/navigation.ts`, `src/App.tsx`, `src/services/enterpriseDocs.ts`, `src/components/EnterpriseDocsView.tsx`, `src/styles/tokens.css`: Navigation tab + Enterprise Document Library UI.

### Preserved As-Is
- `src-tauri/src/infra/db/schema.sql`: Exact 5 SQLite tables untouched.
- `src-tauri/src/core/*`: Pure CAS & report engines untouched.
- `schemas/*`: Public 18 regulation packs untouched.
