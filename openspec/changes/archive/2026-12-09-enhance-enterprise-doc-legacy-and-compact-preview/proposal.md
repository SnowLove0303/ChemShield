# Proposal: Legacy `.doc` Preview/Edit & Compact Zoomable Reader

## Why
1. Enterprise compliance folders contain legacy Word 97–2003 `.doc` documents (e.g., supplier declarations and chemical introduction forms) that currently fall back to external open only.
2. The right-hand reader pane stacks three separate header bars plus a bottom footer (~220 px vertical chrome), leaving insufficient vertical area for document reading, and lacks quick zoom controls.

## What Changes
1. Add three-tier `.doc` preview support in `src-tauri/src/domain/enterprise_docs.rs`:
   - Tier 0: Magic-byte sniffing (ZIP-backed `.docx` disguised as `.doc`).
   - Tier 1: Cached silent headless `.doc -> .docx` conversion (`soffice` -> Windows COM `Word.Application` / `KWPS.Application`) stored under `<workspace>/enterprise_docs/.preview_cache/`.
   - Tier 2: Pure-Rust offline fallback text extraction (RTF/HTML/OLE2 binary) when no local Office suite is installed.
2. Support saving edited `.doc` documents as upgraded `.docx` attachments atomically via `target_file_name`.
3. Collapse the right-hand reader chrome into a single compact header bar (~42 px), hide auto-generated redundant attachment summaries, remove the redundant bottom timestamp strip, and add zoom controls (`-`, `%` reset, `+`, fit-width, plus `Ctrl + Wheel`).
