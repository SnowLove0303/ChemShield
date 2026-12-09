## ADDED Requirements
### Requirement: Concrete Exposure/Release Thresholds in Verdicts and Library
Compliance verdicts and regulation detail tables MUST display the concrete `limit_text` threshold (when `limit_value` is null) alongside full applicable condition detail so users can immediately inspect exact exposure or release limits.

#### Scenario: Prop 65 verdict displays exact NSRL and MADL values
- **WHEN** a substance listed under California Proposition 65 with `limit_text = "NSRL 310 ug/day; MADL 410 ug/day"` is evaluated
- **THEN** both the report limit display and explanation include `NSRL 310 ug/day; MADL 410 ug/day` rather than only a generic label.
