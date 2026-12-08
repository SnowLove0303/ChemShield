## 1. L3 共享合规核查服务抽离
- [x] 1.1 新建 `src-tauri/src/domain/report_service.rs` 并在 `domain/mod.rs` 导出：封装 `list_available_regulations`、`RegulationSelection`（`All` 与按 `id`/`code` 选择）与 `execute_compliance_check`（含 `group_kind` 注入、本地词库关联及 L2 `evaluate_compliance_report_with_catalog` 调用）
- [x] 1.2 修改 `src-tauri/src/lib.rs` 中 `generate_compliance_report` 改调 `domain::report_service`（零代码克隆）

## 2. L4 双形态外部检测 API 实现与测试
- [x] 2.1 新建 `src-tauri/src/bin/chemshield_api.rs`：实现命令行 JSON 接口（`regulations` / `check`）与本地 HTTP REST 服务（`serve`：`GET /api/health`、`GET /api/regulations`、`POST /api/check`）
- [x] 2.2 在 `src-tauri/tests/` 新增单元测试与端到端 HTTP + 服务集成测试，运行 `cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `cargo build --release --bin chemshield_api`（同步复制至 `output/chemshield_api.exe`）

## 3. 实测调用、OpenSpec 归档与提交
- [x] 3.1 使用新建 API 对 `7440-43-9` (`150 ppm`) 与 `117-81-7` (`600 ppm`) 选择全部 5 部既有法规发起实时检测（同时验证 CLI 与 HTTP），向用户呈报实测返回反馈
- [x] 3.2 完成 `openspec archive`、`openspec validate --all --strict` 及 Git 提交推送
