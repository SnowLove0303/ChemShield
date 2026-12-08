# Proposal: Smart CAS Batch Text & Table Recognizer (`add-smart-cas-batch-parser`)

## Why
Entering chemical formula CAS numbers, concentrations, units, and material notes row by row is slow and error-prone when users copy real-world MSDS/SDS ingredient tables, Excel/Word sheets, or free-text lists (such as `化学品名称	CAS编号	含量%（w/w）` followed by rows where `%` is only declared in the header).

## What Changes
- Build a pure L3 boundary normalization module (`src/utils/casBatchParser.ts`) that parses arbitrary pasted tabular (TSV/CSV/pipe/multi-space) and unstructured free-text chemical ingredient lists into normalized `CasInputRow[]` with transparent skipped-line diagnostics:
  - Header-aware unit inheritance (`含量%（w/w）`, `质量分数(%)`, `ppm`, `mg/kg`, `wt%`, etc.) so rows omitting repeated units inherit the exact declared column unit.
  - Column-role structural inference (distinguishing row-index columns `01`/`1.`, CAS column, concentration column, standalone unit column, and material/chemical name columns).
  - Full-width/Unicode normalization (`０-９`, `．`, `％`, `－`/`—`/`–`/`~`/`～`/`至`/`to`, `≤`/`≥`/`＜`/`＞`/`±`, `CAS:`/`CAS No.` prefixes) and multi-CAS-per-line extraction.
  - Zero-loss safety: preserves CAS-shaped tokens with invalid check digits so existing L2 validation flags them visibly instead of dropping them, and reports skipped non-CAS lines transparently.
- Add a clean, minimal-prose **「批量识别」** modal/panel with live parse preview (`已识别 N 条 / 跳过 M 行` + preview table), default fallback unit selector, and **「覆盖表格」 / 「追加到末尾」** actions inside `CasCheckView.tsx`, plus automatic multi-line `onPaste` interception directly on the CAS table.
- Keep `src-tauri/src/core/*` (`L2`) 100% untouched.
