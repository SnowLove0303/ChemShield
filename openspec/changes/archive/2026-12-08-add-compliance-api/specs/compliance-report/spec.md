## ADDED Requirements

### Requirement: 独立可调用合规检测 API（命令行 JSON 与本地 HTTP REST 双形态同源支持）
The system MUST expose an L3 shared evaluation service (`domain::report_service`) reused identically by both the desktop Tauri shell and a standalone API binary (`chemshield_api`), supporting querying available regulations, selecting regulations dynamically by ID, code, or `All`, accepting structured `CasInputRow` inputs (`cas_no`, `content_raw`, `unit`, `material_note`), and returning the complete `ComplianceReport` payload (with resolved Chinese/English catalog names, common aliases, per-regulation rule verdicts, and group aggregation warnings) via both one-shot CLI JSON commands (`regulations`, `check`) and a loopback HTTP REST API (`serve`: `GET /api/health`, `GET /api/regulations`, `POST /api/check`) without duplicating L2 compliance rules.

#### Scenario: 通过命令行 JSON 与本地 HTTP API 对指定 CAS 与全量法规发起检测并获取完整报告
- **WHEN** 调用方通过 `chemshield_api check --all` 或向 `chemshield_api serve` 发送 `GET /api/regulations` 与 `POST /api/check`（传入 `7440-43-9` `150 ppm` 与 `117-81-7` `600 ppm` 并指定全选全部法规）
- **THEN** API 正确列出全部 5 部在库法规，准确返回含完整中英文名称、各法规逐条超标/受限警示/限用条件及明细说明的结构化 `ComplianceReport` JSON，结果与桌面 UI 引擎判定 100% 一致。
