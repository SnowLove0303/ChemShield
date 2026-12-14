# Design: Desktop Settings Modal & Embedded Web Screening Server

## 1. Tri-Partite Separation (L0-L4 & Class A-D)
- **Engine Primitives (L2 Core — `src-tauri/src/core/*.rs`)**: Zero code changes (`git diff == 0`).
- **Shared Server & Isolated Bootstrap (L3 — `src-tauri/src/domain/web_server.rs` & `bootstrap.rs`)**:
  - `web_server.rs` owns HTTP routing (`/api/health`, `/api/regulations` + facets, `/api/cas/validate`, read-only `/api/cas/resolve-names`, `/api/check`, static SPA asset serving with canonical path-traversal checks) and `WebServerController` (spawns listener thread with non-blocking accept + `AtomicBool` shutdown + Drop cleanup).
  - `chemshield_api.rs` delegates `handle_connection` / `serve` directly to `domain::web_server`, maintaining zero duplicated routing logic (`Axiom 97`).
  - Desktop `start_web_server` seeds general-only DBs into `<base_data_dir>/web_portal_runtime` via `bootstrap::ensure_general_databases_seeded` — physically separate from user's Desktop `compliance.db` and `enterprise_docs/`.
- **Desktop Presentation & Transport (L4 — `src/components/SettingsModal.tsx`, `src/services/webServer.ts`, `src/App.tsx`)**:
  - `SettingsModal` uses table-driven `SETTINGS_TABS` (`[{ id: "web", label: "Web 服务", ... }]`) for clean extensibility without monolithic switch duplication.
  - `App.tsx` renders Settings trigger only in Desktop mode (`!webOnlyMode`), shows live Web running indicator dot, and leaves `isWebOnlyMode()` locked cleanly to screening-only view.

## 2. Axiom 85 4D Universality Proof
- **Context Stripping**: `SettingsModal` tab registry and `WebServerController` depend only on standard HTTP/TCP primitives and directory discovery, with zero hardcoded customer/machine paths or project IDs.
- **Non-Externalizability Check**: OS socket binding (`TcpListener`), process-exit shutdown hooks (`RunEvent::Exit`), and interactive modal lifecycle cannot be expressed as static JSON data.
- **Universal Invariant**: Any static SPA bundle in `web/` + general `schemas/` serves identically via CLI (`chemshield_api`) or Desktop launcher (`ChemShield.exe`) while enforcing read-only isolation from desktop user data.
- **Orthogonal Scenarios (`>= 2`)**:
  1. **LAN Quick Share from Desktop**: Click Settings -> Web 服务 -> enable LAN (`0.0.0.0:18080`) -> click Start -> copy LAN URL -> colleague opens Chrome to run SDS/CAS check -> sees 35 general regulations only (zero desktop projects/enterprise docs).
  2. **Port Conflict & App Exit Cleanup**: Bind conflicting port -> returns explicit error message cleanly without crash; start on valid port then close `ChemShield.exe` -> listener thread stops and releases socket on exit.

## 3. Dual Authorization Lists

### Proposed Changes (with Causal Role)
1. **Shared Web HTTP Core (L3)**: `src-tauri/src/domain/web_server.rs` (new SSOT HTTP + controller), `src-tauri/src/domain/mod.rs`, `src-tauri/src/bin/chemshield_api.rs` (delegate to `domain::web_server`).
2. **Desktop Web Launcher & Bundle Config (L3/L4)**: `src-tauri/src/lib.rs` (manage `WebServerState`, Tauri commands, exit cleanup), `src-tauri/tauri.conf.json` (`build:all` + bundle `web/` resource), `package.json` (`build:all` script).
3. **Desktop Settings UI (L4)**: `src/services/webServer.ts`, `src/components/SettingsModal.tsx`, `src/App.tsx`, `src/styles/tokens.css`.
4. **Tests**: `src-tauri/tests/api_service_tests.rs` (test `WebServerController` start -> HTTP `/api/health` -> clean stop -> port re-bindable), `tests/export_and_sds.test.ts` (verify `normalizeWebPort` & Web mode hides Settings trigger).

### Explicit Keep-Unchanged Commitments
- Zero modifications to `src-tauri/src/core/*.rs`.
- Zero changes to existing CAS screening, calculation outcomes, Desktop navigation modules, or Web edition isolation (`isWebOnlyMode()` still exposes only `CAS 输入与核查报告`).
