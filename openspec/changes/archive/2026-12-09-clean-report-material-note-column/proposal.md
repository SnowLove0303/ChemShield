# Proposal: Remove Report Material-Note Column & Extract Concise Raw Material Name Only

## Why
The `原料 / 备注` column in compliance reports consumes significant horizontal width and displays verbose pasted remarks, squeezing `法规限值` and `核查结论`.

## What Changes
1. Remove the `原料 / 备注` column from `ComplianceReportView.tsx` tables to give full horizontal space to `中文名称`, `法规限值`, and `核查结论`.
2. Simplify the optional input column label in `CasCheckView.tsx` to `原料名`.
3. Tighten `src/services/casBatchParser.ts` so batch pasting extracts only the concise raw material name (the first short name segment, discarding trailing remark columns).
