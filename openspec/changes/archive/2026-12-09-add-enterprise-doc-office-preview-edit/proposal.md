# Change: Add In-App PDF, Word (.docx), Excel (.xlsx/.xls), and ZIP Preview & Editing to Enterprise Document Library

## Why
Most enterprise compliance documents stored in `企业法规库` are `.pdf`, `.docx`, `.xlsx`/`.xls`, or `.zip` files. Users need native in-app high-fidelity preview and direct editing with write-back (without needing heavy server-side Office suites) so they can inspect and update guarantee letters, conflict minerals forms, and customer Excel surveys directly inside ChemShield.

## What Changes
1. **L3 Attachment Read & Write-Back (`src-tauri/src/domain/enterprise_docs.rs`, `src-tauri/src/lib.rs`)**:
   - Add `read_enterprise_doc_attachment_base64` and `update_enterprise_doc_attachment_base64` (atomic write-back updating size & timestamp) inside the active workspace's isolated `enterprise_docs/` directory.
2. **L4 Office Viewer & Editor (`src/components/EnterpriseDocOfficeViewer.tsx`, `src/components/EnterpriseDocsView.tsx`, `src/services/enterpriseDocs.ts`, `src/styles/tokens.css`)**:
   - PDF: native WebView2 embedded Blob iframe preview (zoom/search/print).
   - Word (`.docx`): `docx-preview` high-fidelity layout preview + inline text editor with `.docx` write-back (`docx`).
   - Excel (`.xlsx` / `.xls`): SheetJS (`xlsx`) multi-sheet grid preview + interactive cell editing + add-row + `.xlsx` write-back.
   - ZIP (`.zip`): `jszip` archive file tree preview.
   - Legacy `.doc`: friendly native-open fallback + metadata/summary editing.
