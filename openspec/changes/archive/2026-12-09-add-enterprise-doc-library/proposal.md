# Change: Add Enterprise Non-CAS Document Library (`企业法规库`)

## Why
Users frequently manage non-CAS regulatory and customer compliance documents — such as Conflict Minerals declarations (3TG), RoHS/HF/environmental management guarantee letters, customer self-declarations, customer quality standards, and compliance surveys — that do not map to CAS concentration rules in the public regulation library. These private documents need a dedicated, workspace-isolated repository in the navigation bar for storing, browsing, searching, importing original files, and editing structured text.

## What Changes
1. **Navigation Shell (`src/config/navigation.ts`, `src/App.tsx`)**: Add a `企业法规库` (`enterprise-docs`) tab alongside `CAS输入与核查报告`, `项目记录`, and `法规库`.
2. **L3 Workspace-Isolated Storage (`src-tauri/src/domain/enterprise_docs.rs`, `src-tauri/src/lib.rs`)**:
   - Store enterprise documents cleanly inside each workspace's isolated `data_dir/enterprise_docs/` (`index.json` + `attachments/`), keeping the exact 5 SQLite tables untouched and guaranteeing per-user/per-workspace privacy isolation.
   - Support CRUD (`list`, `get`, `save`, `delete`), batch file import (saving original `.docx`/`.doc`/`.pdf`/`.xlsx`/`.md`/`.txt` attachments + automatic UTF-8 text extraction for `.md`/`.txt`), and native OS open (`open_enterprise_doc_attachment`).
3. **L4 Desktop View (`src/components/EnterpriseDocsView.tsx`, `src/services/enterpriseDocs.ts`, `src/styles/tokens.css`)**:
   - Clean split-pane library: category filter + keyword search + document list on the left; metadata header + inline Markdown/text viewer & editor + original file attachment bar on the right; plus one-click "+ 新建文档" and "导入本地文件" (multi-file).
