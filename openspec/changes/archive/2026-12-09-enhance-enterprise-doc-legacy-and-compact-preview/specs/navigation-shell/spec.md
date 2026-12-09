## ADDED Requirements

### Requirement: Legacy Word Document Preview and Compact Zoomable Reader
The Enterprise Compliance Document Library (`企业法规库`) SHALL support in-app preview and editing for legacy `.doc` files via magic-byte sniffing, cached silent local conversion to `.docx`, and a pure-Rust offline text fallback on machines without Office installed, and SHALL present all document previews inside a compact single-bar reader header with interactive zoom controls (`-`, `%` reset, `+`, fit-width, and `Ctrl + Wheel`).

#### Scenario: Legacy `.doc` files preview and edit seamlessly inside the compact zoomable reader
- **WHEN** the user selects a legacy `.doc` document in `企业法规库`
- **THEN** the application renders a high-fidelity preview via cached silent local conversion (or falls back to pure-Rust offline text extraction on bare machines), provides a single compact top control bar with convenient zoom controls, and upgrades the saved file to `.docx` when edited in-app.
