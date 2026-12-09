## ADDED Requirements

### Requirement: Multiline-Cell Column-Block Paste Alignment
The CAS batch paste parser SHALL detect tab-separated multiline column blocks (both unquoted Word/PDF SDS merged-cell pastes and RFC-4180 quoted Excel multiline cells), transpose them by row index into aligned records before standard parsing, and gracefully skip trade-secret/non-CAS rows while preserving normal row-by-row parsing.

#### Scenario: Pasting a 3-column multiline SDS Section 3 block with a trade-secret row
- **WHEN** a user pastes tab-separated multiline blocks where column 1 lists chemical names, column 2 lists `商业机密` followed by CAS numbers, and column 3 lists concentrations
- **THEN** the parser transposes and aligns each valid CAS row with its corresponding concentration and concise material name while skipping the `商业机密` row cleanly.
