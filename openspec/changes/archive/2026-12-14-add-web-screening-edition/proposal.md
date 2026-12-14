# Proposal: ChemShield Web Screening Edition (`CAS 输入与报告核查` Only)

## Why
Users want to share a zero-install Web edition of ChemShield accessible from any browser while strictly restricting exposed capabilities to the CAS compliance screening workflow (`CAS input/batch/file recognition -> general regulation & scenario selection -> compliance report & export`), with zero access to desktop project archives, enterprise private documents, regulation pack management, or CAS lookup sub-apps.

## What Changes
1. **Stateless Web HTTP Server & Clean General-Layer Bootstrap (`src-tauri/src/bin/chemshield_api.rs` & `domain/`)**:
   - Extract shared L1 seed helper from `lib.rs` (avoiding duplicated `schemas/` seeding logic) so `chemshield_api serve` can auto-initialize general-layer `compliance.db` + `cas_catalog.db` cleanly from `schemas/` when given `--data-dir <dir>` (never shipping personal project records or enterprise docs).
   - Add read-only Web API endpoints reusing existing core/domain functions:
     - `POST /api/cas/validate` (`validate_cas_batch_with_tokens`)
     - `POST /api/cas/resolve-names` (`resolve_cas_metadata_combined`, strictly read-only)
     - Extend `GET /api/regulations` with `facets` (`list_regulation_facets`)
   - Serve built Web SPA static files (`--web-dir <dist>`) with canonical path-traversal protection and correct MIME types (`.html`, `.js`/`.mjs`, `.css`, `.woff2`, `.svg`, `.json`).
2. **Strict Web Runtime Lockdown & Browser Transport (`src/`)**:
   - Add `src/utils/runtimeMode.ts` (`isWebOnlyMode()`, true when `!isTauri() || import.meta.env.VITE_APP_MODE === "web"`).
   - Wire HTTP transport in `src/services/cas.ts`, `src/services/regulations.ts`, and `src/services/report.ts` when `!isTauri()`, plus Vite dev proxy `/api -> http://127.0.0.1:18080`.
   - Lock down `src/App.tsx` in Web mode to render ONLY the top Web header + `CasCheckView` (no `SidebarNav` to `records`, `regulations`, `enterprise-docs`, `cas-lookup`, and no `UpdateCenterModal`).
   - Hide desktop project binding, auto-archive switches, archive buttons, and shared catalog DB write triggers in `CasCheckView.tsx`, `ComplianceReportView.tsx`, and `SubstanceNameCell.tsx` when running in Web mode.
   - Add `pnpm build:web` (`vite build --mode web`) producing `dist-web/` and a portable web server package command/directory (`output/chemshield-web/`) bundling `chemshield_api.exe`, `dist-web/`, and general `schemas/`.

## Scope & Boundaries
- L2 Core (`src-tauri/src/core/*.rs`) has zero runtime modifications (`git diff == 0`).
- Desktop (`pnpm tauri build`) retains 100% of existing features (`records`, `regulations`, `enterprise-docs`, `cas-lookup`, `UpdateCenterModal`).
- Web mode performs zero server-side formula retention and never writes user inputs or missing CAS feedback into shared server DBs.
