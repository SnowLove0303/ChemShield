# Proposal: Desktop Settings Modal with Extensible Navigation & Quick Web Server Launcher

## Why
Users currently have to locate and run `output/chemshield-web/start-web.bat` manually outside the desktop app to launch the Web screening edition. They want an independent **Settings modal** inside the desktop app featuring an internal **navigation bar**, starting with a **Web** tab for one-click starting/stopping of the stateless Web screening server directly from `ChemShield.exe`.

## What Changes
1. **Shared In-Process Web Server Module (`src-tauri/src/domain/web_server.rs`)**:
   - Extract the HTTP REST + static SPA server core from `src-tauri/src/bin/chemshield_api.rs` into a reusable L3 domain module (`web_server.rs`) with graceful `AtomicBool` shutdown, clean port binding checks, non-packet UDP LAN IPv4 discovery, and `resolve_web_dist_dir`.
   - `chemshield_api.rs` delegates its HTTP routing/serving cleanly to `domain::web_server` (eliminating code duplication).
2. **Desktop Lifecycle & Isolation Commands (`src-tauri/src/lib.rs`, `tauri.conf.json`, `package.json`)**:
   - Manage `WebServerState` in Tauri, binding Web runtime data strictly to an isolated `<base_data_dir>/web_portal_runtime` seeded from general `schemas/` only (zero exposure of desktop `projects`, `evaluation_results`, or `enterprise_docs`).
   - Stop any running Web listener automatically on Tauri `RunEvent::Exit` / `ExitRequested`.
   - Add Tauri commands: `get_web_server_status`, `start_web_server`, `stop_web_server`, `open_external_url`.
   - Add `"build:all"` (`tsc --noEmit && vite build && vite build --mode web --outDir dist-web`) and bundle `dist-web/` cleanly via `tauri.conf.json` resources (`"web/"`) so installed & standalone `ChemShield.exe` locate Web assets immediately.
3. **Settings Modal & Nav Bar UI (`src/components/SettingsModal.tsx`, `src/services/webServer.ts`, `src/App.tsx`, `src/styles/tokens.css`)**:
   - Add a **"设置"** button in Desktop `SubNavBar` `rightSlot` beside the version/sync button (strictly hidden in Web mode).
   - Create `SettingsModal` with a left sidebar navigation (`SETTINGS_TABS`, starting with `Web 服务`) and main panel for quick start/stop, port input (`18080`), LAN toggle (`127.0.0.1` vs `0.0.0.0`), status indicator, copy URL, and open in browser.

## Scope & Boundaries
- L2 Core (`src-tauri/src/core/*.rs`) stays untouched (`git diff == 0`).
- Pure browser Web edition (`isWebOnlyMode() === true`) never renders the Settings button or `SettingsModal`.
