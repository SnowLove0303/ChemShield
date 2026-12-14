# Design: ChemShield Web Screening Edition

## 1. Tri-Partite Architectural Separation (L0-L4 & Class A-D)
- **Engine Primitives (L2 Pure Core — `src-tauri/src/core/*.rs`)**:
  - Zero code edits (`git diff == 0`). `validate_cas_batch_with_tokens` and `evaluate_compliance_report_with_tokens` are invoked identically by Desktop IPC (`lib.rs`) and Web HTTP (`chemshield_api.rs`).
- **Pluggable Schema & Shared Bootstrap (L1 / L3 — `src-tauri/src/domain/bootstrap.rs` & `chemshield_api.rs`)**:
  - Extract cohesive SSOT helpers in `src-tauri/src/domain/` (`ensure_general_databases_seeded` + `list_available_regulations_with_facets`) so Desktop (`lib.rs`) and Web (`chemshield_api.rs`) share identical general-layer seeding (`schemas/regulations/*.json` + `schemas/catalogs/iecsc_cas_catalog.tsv`) without duplicating SQL/file discovery logic (`Axiom 97`).
  - HTTP static handler canonicalizes requested paths under `web_dir` and rejects `..` / out-of-root escapes (`fail-closed`).
  - `POST /api/cas/resolve-names` uses `resolve_cas_metadata_combined` in read-only mode (zero writes to `compliance.db` or `cas_catalog.db`).
- **Interface & Transport (L4 — `src/`)**:
  - `src/utils/runtimeMode.ts` acts as SSOT for `isWebOnlyMode()` (`!isTauri() || import.meta.env.VITE_APP_MODE === "web"`).
  - Service layer (`src/services/httpClient.ts` shared helper reused by `cas.ts`, `regulations.ts`, `report.ts`) calls `/api/*` in browser runtime with typed error handling.
  - UI components (`App.tsx`, `CasCheckView.tsx`, `ComplianceReportView.tsx`, `SubstanceNameCell.tsx`) gate desktop-only persistence controls (`projects`, `enterprise-docs`, `regulations` library management, `cas-lookup`, `UpdateCenterModal`, catalog DB editing) behind `!isWebOnlyMode()`.
  - Client-side PDF/Excel/Word/CSV parsing (`sdsFileParser.ts`), batch paste (`casBatchParser.ts`), Excel export (`Blob`), and PDF print export (`fallbackBrowserPrintHtml`) run 100% locally in the visitor's browser without uploading user files to any server directory.

## 2. Axiom 85 4D Universality Proof
- **Context Stripping**: Web runtime mode (`isWebOnlyMode()`) and HTTP API transport mirror the exact existing compliance data contracts with zero hardcoded regulation IDs, sample CAS tokens, or customer names.
- **Non-Externalizability Check**: Transport switching (`IPC vs HTTP`), static SPA routing (`chemshield_api`), and UI route pruning are architectural capability boundaries rather than declarative policy tables.
- **Universal Invariant**: Any general regulation pack and CAS catalog seeded into SQLite (`compliance.db` + `cas_catalog.db`) works identically over Desktop IPC or Web HTTP REST without diverging evaluation outcomes or mutating user isolation boundaries.
- **Orthogonal Scenarios (`>= 2`)**:
  1. Pure Browser File Drop + Multi-Regulation Check + Excel Export: drag `BL-8129A msds_CN 冠志.pdf` or paste formulas in Chrome/Edge -> validates via `/api/cas/validate` -> checks 35 general regulations via `/api/check` -> downloads `.xlsx` in browser with zero server persistence.
  2. Strict Boundary Isolation Probe: Web runtime cannot navigate to `records`, `enterprise-docs`, `regulations` management, or `cas-lookup`, and `chemshield_api` exposes zero project/enterprise/mutation endpoints.

## 3. Dual Authorization Lists

### Proposed Changes (with Causal Role)
1. **Shared Seeding & Facets SSOT (L3)**: `src-tauri/src/domain/bootstrap.rs` (new cohesive module), `src-tauri/src/domain/mod.rs`, `src-tauri/src/domain/report_service.rs`, `src-tauri/src/lib.rs` (reuse shared seeding helper).
2. **Web HTTP API & Static Server (L3/L4)**: `src-tauri/src/bin/chemshield_api.rs` (add `POST /api/cas/validate`, `POST /api/cas/resolve-names`, facets in `GET /api/regulations`, `--web-dir`, `--data-dir` clean bootstrap, safe static file server).
3. **Browser Mode & HTTP Transport (L4)**: `src/utils/runtimeMode.ts`, `src/services/httpClient.ts`, `src/services/{cas,regulations,report}.ts`, `vite.config.ts`, `package.json` (`build:web` outputting `dist-web`).
4. **Web UI Lockdown (L4)**: `src/App.tsx`, `src/components/{CasCheckView,ComplianceReportView,SubstanceNameCell}.tsx`, `src/styles/tokens.css` (web top-bar pill styling).
5. **Verification & Portable Web Bundle**: `src-tauri/tests/api_service_tests.rs` (test new endpoints, `--web-dir` static serving + traversal guard, clean `--data-dir` seeding) and `tests/export_and_sds.test.ts` (verify `isWebOnlyMode` / HTTP error handling & legacy `.doc` graceful web message).

### Explicit Keep-Unchanged Commitments
- Zero modifications to `src-tauri/src/core/*.rs` runtime evaluation or CAS checksum logic.
- Zero modifications to Desktop `ChemShield.exe` capabilities (`records`, `enterprise-docs`, `regulations`, `cas-lookup`, `updater` stay intact when running in Tauri without `VITE_APP_MODE=web`).
- Zero server-side storage of visitor formulas, SDS uploads, or enterprise documents.
