## 1. Backend HTTP Gateway & Shared Bootstrap (L3)
- [x] 1.1 Extract shared `schemas/` discovery + general regulation/catalog seeding SSOT (`src-tauri/src/domain/bootstrap.rs`) and `list_available_regulations_with_facets` (`report_service.rs`), wiring both `lib.rs` and `chemshield_api.rs` cleanly.
- [x] 1.2 Extend `chemshield_api` with `POST /api/cas/validate`, read-only `POST /api/cas/resolve-names`, facets on `GET /api/regulations`, `--data-dir` auto-seed support, and safe `--web-dir` static asset serving.

## 2. Web Mode Lockdown & Browser Transport (L4)
- [x] 2.1 Add `src/utils/runtimeMode.ts`, shared `src/services/httpClient.ts`, and HTTP fallback routes in `src/services/{cas,regulations,report}.ts`; add `/api` dev proxy in `vite.config.ts` and `"build:web"` (`VITE_APP_MODE=web`, `dist-web`) in `package.json`.
- [x] 2.2 Lock `App.tsx`, `CasCheckView.tsx`, `ComplianceReportView.tsx`, and `SubstanceNameCell.tsx` in Web mode to show ONLY the stateless CAS screening workflow (hiding projects/archive, enterprise docs, regulation manager, CAS lookup, catalog writes, and app updater) while keeping Excel download, PDF browser print, paste, and file drop working seamlessly.

## 3. Testing, Audit & Deployable Web Package
- [x] 3.1 Add integration & unit tests in `src-tauri/tests/api_service_tests.rs` (new endpoints, clean `--data-dir` bootstrap, `--web-dir` SPA + path-traversal rejection) and `tests/export_and_sds.test.ts`; run `pnpm test`, `pnpm build`, `pnpm build:web`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and independent OrthoAudit.
- [x] 3.2 Package clean standalone Web server bundle in `output/chemshield-web/` (`chemshield_api.exe`, `web/`, general `schemas/`, startup script `start-web.bat`) without touching Desktop `ChemShield.exe` capabilities; archive OpenSpec, validate strict, commit & push `origin main`.
