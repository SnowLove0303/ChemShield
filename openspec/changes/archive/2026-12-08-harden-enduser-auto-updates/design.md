# Design: Harden End-User Update Delivery & Auto-Sync

## Architecture & L0–L4 Layering
- **L0**: Minisign signature verification enforced inside `tauri_plugin_updater::Update::install(&bytes)`. Zero changes to constants/schemas.
- **L1 (`schemas/update-sources.json`, `openspec/`)**: Update `updater_endpoints` and `manifest_base_urls` to prioritize reachable mirrors (`gh-proxy.com`, `cdn.jsdelivr.net`) alongside official GitHub URLs, removing TLS-broken `ghfast.top`.
- **L2 (`src-tauri/src/core/*`)**: **ZERO DIFF** (`0` edits).
- **L3 (`src-tauri/src/domain/sync.rs`, `src-tauri/src/lib.rs`)**:
  - `detect_install_runtime_mode()` checks `!cfg!(debug_assertions)` and sibling `uninstall.exe` next to `current_exe()`, cleanly returning `"installed"` or `"portable"` without tying it to isolated data directory paths.
  - `SyncState::default()` sets `auto_sync_rules = true` (user can still turn OFF and persist `false` via `sync_state.json`).
  - `check_app_update` sets explicit HTTP timeout (`10s`) on `updater_builder()` so unreachable endpoints fail fast and move to fallback endpoints; exposes `download_url: Option<String>` in `AppUpdateCheckResult`.
  - `sync::build_download_candidates(raw_url, custom_base_url, sources)` derives direct + mirror `.exe` URLs purely from `L1` `schemas/update-sources.json` (plus user custom mirror), and `install_app_update` downloads from the first reachable source (with `app-update-progress` emission) then calls `update.install(&bytes)` so Minisign signature verification remains mandatory before NSIS execution.
- **L4 (`src/App.tsx`, `src/services/sync.ts`, `src/components/UpdateCenterModal.tsx`)**:
  - `UpdateCenterModal` keeps strict minimal-prose layout (`法规库`, `客户端`, collapsed `更新设置`) and adds `离线` indicator when `appCheck?.offline_reason` is set, plus direct download URL + copy-link button when `available && !isInstalled`.
  - `App.tsx` triggers `runUpdateCheck(true)` after creating/switching/deleting a workspace, and shows `离线` in header pill whenever either `ruleCheck` or `appCheck` reports offline/unreachable while no updates are pending.

## File Change Ledger (Causal vs Preserved)
### Intended Changes
- `schemas/update-sources.json`: Remove broken `ghfast.top`, include reachable `gh-proxy.com` mirror fallback.
- `src-tauri/src/domain/sync.rs`: Flip `default_auto_sync()` -> `true`, add pure URL candidate builder `build_download_candidates`, add unit test.
- `src-tauri/src/lib.rs`: Add `detect_install_runtime_mode()`, expose `download_url` on `AppUpdateCheckResult`, set `10s` check timeout & fallback `.exe` download + `update.install(&bytes)` in `install_app_update`.
- `src/services/sync.ts`, `src/App.tsx`, `src/components/UpdateCenterModal.tsx`: Type `download_url`, trigger check on workspace change, display accurate client offline state and portable direct link + copy button.

### Preserved As-Is
- `src-tauri/src/core/*` (`L2` engine): Zero touch.
- `src-tauri/src/infra/db/schema.sql`: Exact 5-table schema preserved.
- `schemas/regulations/*.json` & `schemas/catalogs/iecsc_cas_catalog.tsv`: Read-only seeds untouched; only `manifest.json` regenerated if needed via `generate_manifest.py`.
