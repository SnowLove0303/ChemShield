## ADDED Requirements

### Requirement: Explicit Missing-CAS Risk Disclosure in Compliance Reports & Exports
The compliance report engine (`core::report`), project archive snapshots (`project_service`), desktop report views, and Excel/PDF exporters MUST evaluate `CasSubjectKind::Undisclosed` ingredients deterministically as `CheckOutcome::MissingCas` (`缺 CAS 待核实`), tally `missing_cas_count`, escalate overall verdict away from `Pass` (`存在缺 CAS 待核实项`) when no stricter failure exists, render an explicit warning callout listing undisclosed ingredients, and include the exact `缺 CAS 待核实` status and explanation in `.xlsx` and `.pdf` exports while evaluating all valid numeric CAS rows normally.

#### Scenario: Reporting and exporting a formulation containing trade-secret ingredients alongside clean CAS entries
- **WHEN** a formulation containing `封闭型脂肪族聚异氰酸酯` (`商业机密`, `35-45 %`) and safe solvent `7732-18-5` (`55-65 %`) is evaluated, archived, and exported to Excel/PDF
- **THEN** `7732-18-5` receives its normal regulatory verdict, `商业机密` renders and exports as `缺 CAS 待核实` with explicit missing-CAS guidance, and the overall verdict warns of undisclosed CAS components rather than reporting `未见超标`.
