# Design: 同源 SSOT L3 检测服务与双形态外部 API

## 1. 高内聚低耦合分层（Axiom 97）
- **L3 共享服务 (`src-tauri/src/domain/report_service.rs`)**：
  - `pub enum RegulationSelection { All, Refs(Vec<String>) }`：支持 `all_regulations: true` 动态读取 `regulations` 表全部可用法规（不硬编码数量或编码），也支持传入 `regulations: ["EU_ROHS", ...]` 混合匹配 `id` 与 `code`（大小写不敏感匹配 `code`）。
  - `pub struct ComplianceCheckRequest { pub rows: Vec<CasInputRow>, pub regulations: Vec<String>, pub all_regulations: bool }`：统一 CLI `--stdin/--input` JSON 与 HTTP `POST /api/check` 请求体。
  - 返回既有 `core::report::ComplianceReport`（包含 `summary`、`input_rows`、按法规分组的 `sections` 及每项中文/英文名、常用别名、命中多条细则 `matched_rules` 与 `group_warnings`），直接支撑后续书面报告导出，100% 与桌面 UI 结论一致。
- **L4 双通道入口 (`src-tauri/src/bin/chemshield_api.rs`)**：
  - **CLI 模式**：
    - `chemshield_api regulations [--db <path>]`
    - `chemshield_api check [--db <path>] [--catalog-db <path>] (--all | --regs <csv>) (--rows-json <json> | --input <file> | --stdin)`
  - **HTTP REST API 模式**：
    - `chemshield_api serve [--host 127.0.0.1] [--port 18080] [--db <path>] [--catalog-db <path>]`
    - `GET /api/health` -> `200 {"ok": true, ...}`
    - `GET /api/regulations` -> `200 {"ok": true, "regulations": [...]}`
    - `POST /api/check` -> 读取完整 `Content-Length` 请求体反序列化 `ComplianceCheckRequest`，校验失败/空配方返回 `400 {"ok": false, "error": "..."}`，通过返回 `200 {"ok": true, "report": ComplianceReport}`。
  - **零新增外部网络栈依赖**：基于 Rust `std::net::TcpListener` 封装轻量请求解析与 `spawn` 线程响应（复用已有 `serde_json` 与 L3 `report_service`），保证离线与快速编译。

## 2. 默认路径发现与安全性
- 若调用未显式传入 `--db` / `--catalog-db`，按 `当前目录 → 当前目录/output → 上级/output → 可执行文件同目录` 顺序定位只读合规库与词典，只读查验不写 `projects` / `evaluation_results`。
- HTTP 默认仅绑定 `127.0.0.1` 回环地址，避免暴露局域网；请求体设置合理上限（`4 MiB`）防畸形大包耗尽内存。
