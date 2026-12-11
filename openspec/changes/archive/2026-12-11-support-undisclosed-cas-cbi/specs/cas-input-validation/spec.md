## ADDED Requirements

### Requirement: Undisclosed / Trade-Secret CAS Input & Parser Recognition
The CAS validator (`core::cas`) and L3 batch/file parsers (`casBatchParser`, `sdsFileParser`) MUST accept L1-configured undisclosed CAS placeholders (`schemas/undisclosed-cas-tokens.json`, such as `商业机密`, `保密`, `CBI`, `Trade Secret`, `Confidential`) in the CAS field as `CasSubjectKind::Undisclosed` (`status = Warning`, `status_label = "缺 CAS"`, `can_run_check = true`) without triggering cross-row duplicate-CAS warnings among separate undisclosed components, while continuing to reject empty CAS rows with concentrations, malformed numeric CAS check digits, and non-ingredient prose sentences.

#### Scenario: Importing a supplier SDS with a trade-secret polymer and valid solvent CAS entries
- **WHEN** a supplier SDS containing `封闭型脂肪族聚异氰酸酯 | 商业机密 | 35-45%` alongside `67-64-1 | 0.1-1%` and `7732-18-5 | 55-65%` is parsed or entered manually
- **THEN** all rows including `商业机密` are preserved in the CAS input table with `can_run_check = true`, `商业机密` displays `缺 CAS`, and numeric checksum errors (e.g. `7439-92-2`) remain blocked.
