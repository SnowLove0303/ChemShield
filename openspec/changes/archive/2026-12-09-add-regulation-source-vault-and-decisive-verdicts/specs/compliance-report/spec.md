## ADDED Requirements
### Requirement: Decisive Compliance Verdicts and Source Document Retrieval
The compliance report engine MUST emit decisive `FAIL` outcomes when a caller's active `ScenarioProfile` explicitly matches a zero-tolerance scenario prohibition and concentration is above zero, and the service layer MUST expose read/search access to stored authoritative regulation source documents.

#### Scenario: Explicit scenario match on scenario ban produces FAIL
- **WHEN** a user supplies a `ScenarioProfile` that explicitly matches all tagged dimensions of a zero-tolerance scenario-ban rule and the substance concentration exceeds 0 ppm
- **THEN** the evaluator emits `CheckOutcome::Fail` rather than `CheckOutcome::ReviewRequired`.

#### Scenario: Agent MCP / API queries stored authoritative source documents
- **WHEN** a caller invokes `get_regulation_source_docs` or `search_regulation_source_docs` via Rust domain API, CLI, or HTTP
- **THEN** the service returns matching authoritative source document sections and official citations from SQLite without exposing raw full-text clutter in the desktop UI.
