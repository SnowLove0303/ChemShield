## ADDED Requirements

### Requirement: Action-Specific Regulatory Mechanism Display Without Irrelevant Training Labels
Compliance reports, exports, and regulation detail views SHALL render `PERMIT_AND_FILING` as `许可与备案监管`, `OCCUPATIONAL_CONTROL` as `职业防护控制`, and `LABEL_AND_USE` as `标签与使用规范`, with matching action prefixes (`须落实法定许可、备案及台账管理`, `须落实职业暴露防护与限值管理`, `须落实工业使用包装警示与合规规范`) driven from a single SSOT formatter, while preserving Entry 74 training details inside the rule scope text.

#### Scenario: Precursor filing and TSCA NMP rules do not display unrelated training wording
- **GIVEN** a chemical hit on China Second-Class Precursor Acetone/Acetic Anhydride (`PERMIT_AND_FILING`) and US TSCA NMP (`OCCUPATIONAL_CONTROL`)
- **WHEN** rendered in compliance report, regulation detail, or exported reports
- **THEN** the items display `许可与备案监管` and `职业防护控制` respectively without showing `工艺/培训要求`
