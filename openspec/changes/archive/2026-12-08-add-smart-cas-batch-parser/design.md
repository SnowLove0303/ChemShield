# Design: Smart CAS Batch Text & Table Recognizer

## Architecture & L0–L4 Layering
- **L0**: Standard CAS pattern (`\d{2,7}-\d{2}-\d`) and SI/mass units (`%`, `ppm`, `mg/kg`).
- **L1**: `openspec/` specs and regression fixtures.
- **L2 (`src-tauri/src/core/*`)**: **ZERO DIFF** (`0` edits). All downstream check-digit validation, range/operator math, and compliance calculation continue to run through `validate_cas_batch`.
- **L3 (`src/utils/casBatchParser.ts`)**: Pure, deterministic, dependency-free boundary normalization (ACL) module transforming dirty clipboard text into `{ rows: ParsedCasBatchRow[], skippedLines: SkippedLineInfo[], detectedHeaderUnit: ConcentrationUnit | null, mode: "tabular" | "freetext" | "mixed" }`.
  - **Stage 1 — Unicode & Delimiter Normalization**: Normalizes full-width digits/punctuation/operators (`０-９`, `．`, `％`, `＜`, `＞`, `≤`, `≥`, `～`, `—`, `–`, `－`) while preserving raw line text for diagnostics.
  - **Stage 2 — Tabular Column Structure Detection**: Detects consistent delimited rows (TSV `\t`, pipe `|`, CSV `,`/`;`, or 2+ space-aligned columns). Identifies the header row (if present before first CAS row), extracts declared unit from concentration header cell (`mg/kg` > `ppm` > `%`/`w/w`/`wt%`), identifies `casCol`, ignores pure monotonic index columns (`1, 2, 3` or `01, 02, 03`), locates `contentCol` & optional `unitCol`, and joins remaining descriptive cells (e.g. `化学品名称`) into `material_note`.
  - **Stage 3 — Free-Text / Multi-CAS Line Extraction**: For non-tabular lines or lines containing multiple CAS tokens, splits cleanly around CAS anchors, strips prefixes (`CAS:`, `CAS No.`, `CAS号：`), ignores leading list numbering (`1.`, `(1)`, `01 `), extracts concentration expressions (`0.05-0.15`, `30~40`, `30至40`, `<50`, `<=0.1`, `>=10`, `10±2`, scientific/decimal numbers) paired with attached/adjacent units (`%`, `wt%`, `w/w`, `ppm`, `mg/kg`), leaves `content_raw = null` for qualitative/non-numeric tokens (`ND`, `trace`, `痕量`, `余量`, omitted), and maps cleaned remaining text into `material_note`.
- **L4 (`src/components/CasCheckView.tsx`, `src/styles/tokens.css`)**:
  - Toolbar button **「批量识别」** opens a clean modal with a large `<textarea>`, fallback unit selector (`%` / `ppm` / `mg/kg`, automatically annotated when header unit is detected), live preview table of recognized rows, collapsible skipped-lines list, and **「追加到表格」** / **「覆盖表格」** actions.
  - Direct `onPaste` on table inputs: when pasted text contains multiple lines (`\n`) or tabs (`\t`) and yields `>= 1` parsed CAS row, intercepts cleanly and populates/appends rows directly without garbling a single cell.

## File Change Ledger (Causal vs Preserved)
### Intended Changes
- `src/utils/casBatchParser.ts` (new): Pure L3 batch CAS text & table recognizer.
- `scripts/test_cas_batch_parser.mjs` (new): Automated Node test suite verifying 18+ real-world & adversarial cases (including the user's exact `聚氨酯分散体 / 去离子水 / 三乙胺` header-unit table).
- `src/components/CasCheckView.tsx`: Wire **「批量识别」** modal with live preview + direct multi-line `onPaste` handler.
- `src/styles/tokens.css`: Minimal styles for `.cas-paste-modal`, `.cas-paste-textarea`, `.cas-paste-preview` (zero `-card` nesting, zero UI-slop violations).

### Preserved As-Is
- `src-tauri/src/core/*` (`L2`), `src-tauri/src/infra/*`, `src-tauri/src/domain/*`, `src-tauri/src/lib.rs`, `schemas/*`: Zero touch.
