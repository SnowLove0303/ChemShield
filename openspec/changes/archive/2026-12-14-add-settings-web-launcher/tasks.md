## 1. Shared HTTP Server SSOT & Desktop Lifecycle (L3)
- [x] 1.1 Extract HTTP routing, static SPA serving, and `WebServerController` (`start` / `stop` / `status` + LAN IP probe) into `src-tauri/src/domain/web_server.rs` and refactor `chemshield_api.rs` to delegate to it without duplication.
- [x] 1.2 Wire `WebServerState` into `src-tauri/src/lib.rs` with isolated `<base_data_dir>/web_portal_runtime` general DB seeding, `get_web_server_status` / `start_web_server` / `stop_web_server` / `open_external_url` commands, clean `RunEvent::Exit` shutdown, and `tauri.conf.json` / `package.json` `web/` resource bundling.

## 2. Desktop Settings Modal & Web Quick-Start UI (L4)
- [x] 2.1 Add `src/services/webServer.ts` and `src/components/SettingsModal.tsx` with extensible modal sidebar navigation starting with `Web 服务` (port, LAN scope, quick start/stop, live URLs with copy and browser open).
- [x] 2.2 Add Desktop-only `"设置"` button (with running badge) to `App.tsx` `SubNavBar` `rightSlot` and clean `.settings-*` styles in `src/styles/tokens.css`.

## 3. Verification, Audit & Delivery
- [x] 3.1 Add tests for `WebServerController` start/HTTP/stop lifecycle (`api_service_tests.rs`) and port/URL validation (`export_and_sds.test.ts`); run `pnpm test`, `pnpm build:all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and independent OrthoAudit.
- [x] 3.2 Archive OpenSpec, validate strict, commit & push to `origin main`, rebuild `ChemShield.exe` (`pnpm tauri build --no-bundle`) + refresh `output/ChemShield.exe` & `output/web/`, and verify SHA-256.
