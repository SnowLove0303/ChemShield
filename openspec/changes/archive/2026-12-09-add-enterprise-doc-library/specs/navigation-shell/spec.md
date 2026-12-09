## ADDED Requirements
### Requirement: Enterprise Non-CAS Document Library Navigation & Workspace Isolation
The navigation bar MUST expose a `企业法规库` (`enterprise-docs`) workspace tab allowing users to store, browse, search, import local files, and edit non-CAS compliance documents (such as conflict minerals declarations, guarantee letters, and customer specifications) stored privately inside the active user workspace directory.

#### Scenario: User creates, edits, imports, and searches enterprise compliance documents
- **WHEN** a user opens `企业法规库` and creates a structured compliance document or imports a local file
- **THEN** the document and optional original attachment are persisted inside the active workspace's isolated `enterprise_docs/` folder without modifying the 5 SQLite tables
- **AND** the user can filter by category, search by keyword, edit metadata and content inline, open the original attachment, or delete the document.
