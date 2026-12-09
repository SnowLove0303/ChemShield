## ADDED Requirements

### Requirement: Granular Audience Scenario Selector and Report Folding Controls
The regulation picker modal SHALL provide a 6-level granular `适用对象` dropdown and aligned `产品领域` dropdown without isolated contact checkboxes, and the compliance report view (by-regulation mode) SHALL provide a single toggle button (`全部展开` / `全部折叠`) plus a helper action (`仅展开受控项`) that expands only regulations with controlled hits.

#### Scenario: User filters scenario and toggles regulation section folding
- **WHEN** the user selects a granular audience profile and runs a multi-regulation check
- **THEN** the report allows toggling all regulation sections expanded or collapsed via a single button and expanding only controlled regulations via `仅展开受控项`.
