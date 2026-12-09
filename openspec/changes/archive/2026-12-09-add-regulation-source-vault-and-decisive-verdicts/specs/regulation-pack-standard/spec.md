## ADDED Requirements
### Requirement: Regulation Pack Metadata and Authoritative Source Documents
Each regulation pack MUST support optional `regulation.source_documents` referencing authoritative clause-by-clause source documents stored in `schemas/sources/*.md` and verified via SHA-256 in `schemas/manifest.json`.

#### Scenario: Pack import loads authoritative source documents and forbids vague boilerplate
- **WHEN** a regulation pack with `source_documents` is imported or hot-synced
- **THEN** the importer validates and persists the source documents into `regulations.source_docs_json` for report citation and MCP/API retrieval without displaying raw full-text in the desktop UI
- **AND** all 12 bundled packs contain concrete per-category limits or explicit ban/obligation criteria with zero generic placeholder boilerplate.
