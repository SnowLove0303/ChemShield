# Proposal: Harden End-User Update Delivery & Auto-Sync (`harden-enduser-auto-updates`)

## Why
Before publishing `v1.0.6` for external end-users on arbitrary Windows machines, an end-to-end audit of the update and sync pipeline revealed 5 blockers:
1. `[ISSUE-01]` After `v1.0.6` isolated workspace path refactoring, `runtime_mode` no longer detects `"installed"` (`uninstall.exe` beside the executable), causing every NSIS-installed user to be misclassified as `"portable"` and permanently lose one-click `"更新并重启"` upgrades.
2. `[ISSUE-02]` When `check_app_update` fails or times out (`offline_reason != null`), `UpdateCenterModal` and `App.tsx` still display green `"已是最新"` / `"已同步"` instead of an offline/check-failed indicator.
3. `[ISSUE-03]` New installs and new isolated workspaces initialize `auto_sync_rules = false`, and workspace switches/creations do not trigger a fresh update check, causing ordinary users to miss newly published regulation packs.
4. `[ISSUE-04]` Default `updater_endpoints` relied on `ghfast.top` (whose TLS handshake fails) and lacked multi-mirror fallback + resilient `.exe` installer download failover (`Update::download` only hits single `download_url` inside `latest.json`), leaving users without a proxy stuck when direct GitHub connections fail.
5. `[ISSUE-05]` Remote GitHub release tag `v1.0.6` has not been pushed yet, and portable mode lacks direct asset download URL routing when available in `latest.json`.

## What Changes
- Restore deterministic NSIS installation detection (`installed` vs `portable` via `uninstall.exe` presence in executable directory on non-debug builds) decoupled from data-directory isolation label (`data_isolation`).
- Distinguish client update check offline/error state from `已是最新` in both `UpdateCenterModal` and topbar `statusLabel`.
- Default `SyncState::auto_sync_rules` to `true` for newly initialized installs/workspaces, and trigger `runUpdateCheck(true)` upon workspace creation/switch/deletion.
- Configure healthy reachable mirrors in `L1` `schemas/update-sources.json` (replacing broken `ghfast.top` with reachable `gh-proxy.com`), add bounded updater HTTP timeout + multi-mirror installer byte fallback verified via `Update::install(&bytes)` (Minisign signature verified), and expose `download_url` in `AppUpdateCheckResult` for portable direct download + clipboard copy.
- Keep `src-tauri/src/core/*` (`L2`) 100% untouched. After full verification, tag and push `v1.0.6` so `v1.0.5` and `v1.0.6+` users continuously receive client and regulation updates.
