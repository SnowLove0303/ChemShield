## ADDED Requirements
### Requirement: In-App Office Preview and Editing for Enterprise Documents
The `企业法规库` workspace MUST render embedded previews for `.pdf`, `.docx`, `.xlsx`/`.xls`, and `.zip` attachments and MUST support in-app editing with atomic write-back for `.docx` and `.xlsx` files inside the active isolated workspace.

#### Scenario: User previews PDF and edits Excel/Word attachments in-app
- **WHEN** a user selects an enterprise document with a `.pdf`, `.docx`, `.xlsx`, `.xls`, or `.zip` attachment
- **THEN** the right pane renders the document inline without leaving the app
- **AND** editing cells in `.xlsx` or text in `.docx` and saving persists the updated file back to the workspace's isolated `enterprise_docs/attachments/` directory.
