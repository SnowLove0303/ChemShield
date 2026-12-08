# Change: 新增双形态合规检测 API（本地 HTTP REST 服务 + 命令行 JSON 接口）并基于全量法规实测调用反馈

## Why
为支撑后续“生成检测书面报告”功能以及外部脚本、Agent 或第三方业务系统自动化调用 ChemShield 合规筛查引擎，需要一个脱离桌面窗口独立运行、与桌面端完全同源的检测 API：支持输入配方 CAS 与含量、列举与选择现有法规（支持指定编码/ID 或全选）、发起检测并返回完整结构化报告结果，随后按用户指定参数实测调用并展示返回结果。

## What Changes
- **抽取 L3 单一可信检测服务 (`src-tauri/src/domain/report_service.rs`, `src-tauri/src/domain/mod.rs`, `src-tauri/src/lib.rs`)**：
  - 将原先内嵌于 `lib.rs` Tauri 命令的法规查询、组别映射、离线/本地中文词库加载与 L2 报告评估链路抽离为纯 L3 服务 `execute_compliance_check` 与 `list_available_regulations`（支持按法规 `id`、`code` 或全选 `All` 动态加载）；
  - `src-tauri/src/lib.rs` 的 `generate_compliance_report` 复用该同一服务（零重复逻辑）。
- **新增 L4 双形态独立 API 二进制 (`src-tauri/src/bin/chemshield_api.rs`)**：
  - **命令行 JSON 接口**：`chemshield_api regulations`（列出可选法规）与 `chemshield_api check`（支持 `--all` / `--regs`、以及 `--rows-json` / `--input` / `--stdin` 传入 CAS、含量、单位与备注，输出完整结构化 `ComplianceReport` JSON）；
  - **本地 HTTP REST API 服务**：`chemshield_api serve --host 127.0.0.1 --port <port>` 提供 `GET /api/health`、`GET /api/regulations` 与 `POST /api/check`（零新增第三方 Cargo 依赖，纯标准库监听 + 规范 HTTP 状态码与 UTF-8 JSON 响应）；
  - 同步构建输出 `output/chemshield_api.exe`。
- **测试与实测调用**：
  - 新增 `report_service` 与 HTTP REST / CLI 集成测试；
  - 编译后实际调用 API，传入 `7440-43-9`（`150 ppm`）与 `117-81-7`（`600 ppm`）并选择当前全部 5 部法律法规发起检测，取回并向用户展示完整反馈结构与核查结论。

## Impact
- **拟变清单**：`src-tauri/src/domain/{mod.rs,report_service.rs}`（新建共享服务）、`src-tauri/src/lib.rs`（改为委托共享服务）、`src-tauri/src/bin/chemshield_api.rs`（新建 CLI + HTTP REST API）、`src-tauri/tests/`（新增 API 集成测试）、`output/chemshield_api.exe`（本地 API 可执行程序）、`openspec/specs/compliance-report/spec.md`。
- **Zero-Touch 保持现状清单**：`src/`（全部前端 React UI 组件）、`src-tauri/src/core/`（L2 纯算法 `cas.rs` 与 `report.rs` 0 改动）、`src-tauri/src/infra/`（SQLite 5 表结构与仓库 0 改动）、`schemas/`（5 部法规包、词库与 `manifest.json` 0 改动）。
