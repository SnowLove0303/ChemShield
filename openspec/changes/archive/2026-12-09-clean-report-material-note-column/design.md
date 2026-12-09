# Design: Plan A Material Note Cleanup

- Pure L4 UI + client-side paste parser cleanup (`ComplianceReportView.tsx`, `CasCheckView.tsx`, `casBatchParser.ts`). Zero L2 `core/` or SQLite changes; backend `material_note` field remains optional and backward-compatible.
