# Design: In-App Office Preview & Editing for Enterprise Docs

## Architecture
- **L2**: Untouched (`core/*` unchanged).
- **L3 (`src-tauri/src/domain/enterprise_docs.rs`, `src-tauri/src/lib.rs`)**: Pure base64 encode/decode helpers + atomic write-back of attachment bytes inside `<workspace_data_dir>/enterprise_docs/attachments/`, preserving path-traversal guards and 30 MB limit.
- **L4 (`src/components/EnterpriseDocOfficeViewer.tsx`, `src/components/EnterpriseDocsView.tsx`)**: Lazy/on-demand client-side rendering using `docx-preview`, `xlsx`, `jszip`, `docx`, and native WebView2 PDF `Blob` URLs (`URL.revokeObjectURL` on cleanup to prevent memory leaks).
