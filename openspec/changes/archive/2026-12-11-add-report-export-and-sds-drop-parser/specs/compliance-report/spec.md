## ADDED Requirements

### Requirement: One-Click Compliance Report Export (Excel & PDF)
The compliance report workspace (`ComplianceReportView`) and archived evaluation detail view (`ProjectRecordsView`) MUST provide one-click export to both multi-sheet Excel (`.xlsx`) workbooks and A4 formatted Chinese PDF (`.pdf`) reports via native OS save dialogs (with browser download/print fallback in non-desktop runtimes), projecting both live reports and archived snapshots (full or sanitized) through a single L3 normalizer with user-selectable export scope (`全部明细` or `仅受控与警示项`).

#### Scenario: Exporting a multi-regulation compliance report to Excel and PDF
- **WHEN** a user views a live compliance report (or an archived evaluation snapshot) and chooses to export as Excel (`.xlsx`) or PDF (`.pdf`) with either full rows or controlled/issue rows only
- **THEN** the Excel workbook contains structured sheets for overview summary, per-substance overview, per-regulation itemized verdicts, and group aggregation warnings matching UI counts 1:1, and the PDF report renders clean CJK typography with zero text truncation or corrupted glyphs.
