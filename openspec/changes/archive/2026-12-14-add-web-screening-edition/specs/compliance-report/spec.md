## ADDED Requirements

### Requirement: Browser HTTP Compliance Screening API and Zero-Retention Static Host
The standalone server `chemshield_api` SHALL support seeding general built-in regulations and the CAS catalog from `schemas/` into an isolated `--data-dir` (without enterprise docs or project history), expose read-only screening endpoints (`GET /api/regulations` with facets, `POST /api/cas/validate`, read-only `POST /api/cas/resolve-names`, and `POST /api/check`), and safely serve static Web frontend bundles via `--web-dir` with canonical path-traversal rejection.

#### Scenario: Web visitor runs full CAS check from browser with zero server retention
- **GIVEN** `chemshield_api serve --data-dir <clean_dir> --web-dir dist-web` started on a clean directory
- **WHEN** a browser visitor pastes formulas or drops an SDS file, validates CAS rows via `/api/cas/validate`, fetches catalog names via `/api/cas/resolve-names`, selects regulations from `/api/regulations`, and runs `/api/check`
- **THEN** full compliance outcomes (including `MISSING_CAS` alerts) are returned and exportable as `.xlsx` or printable PDF in-browser, while the server writes zero user project records, zero uploaded files, and zero missing-CAS telemetry
