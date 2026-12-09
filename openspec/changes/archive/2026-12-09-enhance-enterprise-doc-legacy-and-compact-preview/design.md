# Design: Legacy `.doc` Cascade Preview & Compact Zoomable Reader

## Architecture
- **Backend (`src-tauri/src/domain/enterprise_docs.rs`)**:
  - Extend `EnterpriseDocAttachmentPayload` with `effective_format: String` and `converted_from_doc: bool`.
  - Extend `UpdateEnterpriseDocAttachmentInput` with `target_file_name: Option<String>` so editing a legacy `.doc` upgrades it cleanly to `.docx` in the workspace attachment folder.
  - Cache headless `.doc -> .docx` conversions under `enterprise_docs/.preview_cache/<doc_id>_<size>_<mtime>.docx` so repeat views load instantaneously.
  - On Windows, spawn subprocesses with `CREATE_NO_WINDOW (0x08000000)` to prevent any terminal window flash.
- **Frontend (`EnterpriseDocsView.tsx` + `EnterpriseDocOfficeViewer.tsx` + `tokens.css`)**:
  - Unify reader header, attachment controls, zoom toolbar, and edit actions into a compact single-row header bar.
  - Apply native Chromium/WebView2 `zoom` + `Ctrl + Wheel` listener + auto-fit width calculation so Word/Excel/Text previews scale smoothly with accurate scrollbars.
- **Layering**: L4 UI + workspace domain only; zero changes to L2 `core/` or SQLite `schema.sql`.
