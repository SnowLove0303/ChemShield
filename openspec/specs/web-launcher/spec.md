# web-launcher Specification

## Purpose
Defines the Desktop-embedded stateless Web service launcher inside Settings -> `Web 服务`, reusing the shared HTTP screening core with strict general-layer data isolation and clean process lifecycle shutdown.

## Requirements

### Requirement: Quick-Start Embedded Stateless Web Server from Desktop Settings
Inside Settings -> **"Web 服务"**, the Desktop application SHALL allow configuring the TCP port (default `18080`) and LAN access scope (`127.0.0.1` vs `0.0.0.0`), starting/stopping an in-process Web screening server bound to an isolated general-layer data directory (`web_portal_runtime`, containing zero desktop projects or enterprise docs), copying or opening the active local/LAN URLs, reporting explicit errors on port conflicts, and stopping the listener automatically when the desktop app exits.

#### Scenario: One-click start and clean stop release port without exposing private data
- **GIVEN** Desktop user clicks **"启动 Web 服务"** on port `18080`
- **WHEN** a browser accesses the reported URL and the user later clicks **"停止 Web 服务"** or exits `ChemShield.exe`
- **THEN** the browser receives the Web screening edition backed only by general regulations/catalog, and stopping/exiting terminates the listener thread cleanly and releases the TCP port
