## ADDED Requirements

### Requirement: Clean Compliance Report Columns Without Material Remark Clutter
The compliance report tables SHALL omit the standalone `原料 / 备注` column to maximize horizontal readability for `中文名称`, `法规限值`, and `核查结论`, while the CAS input table retains an optional `原料名` column populated with concise material names during batch paste.

#### Scenario: Compliance report renders without standalone material remark column
- **WHEN** a compliance report is displayed in by-regulation or by-substance mode
- **THEN** the table omits the `原料 / 备注` column and dedicates full horizontal space to substance name, limits, and verdicts.
