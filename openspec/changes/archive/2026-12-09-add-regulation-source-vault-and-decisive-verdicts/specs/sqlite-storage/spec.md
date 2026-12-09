## ADDED Requirements
### Requirement: Authoritative Source Document Storage in Regulations Table
The local SQLite database MUST preserve the exact 5-table architecture (`projects`, `evaluation_results`, `regulations`, `substance_groups`, `regulation_rules`) and store authoritative regulation source documents in a nullable `regulations.source_docs_json TEXT` column migrated idempotently.

#### Scenario: Authoritative source documents stored in regulations table
- **WHEN** `init_db` runs on a fresh or legacy database
- **THEN** `regulations` contains a nullable `source_docs_json TEXT` column without adding a sixth table
- **AND** existing rows remain intact while newly imported or synced packs populate `source_docs_json` with their structured authoritative source documents.
