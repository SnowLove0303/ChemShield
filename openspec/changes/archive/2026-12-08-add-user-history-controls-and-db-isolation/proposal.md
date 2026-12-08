# Change: 用户检测留档开关、项目记录彻底清空、暂不脱敏留存与多人多环境数据库隔离

## Why
1. **用户自主留档开关与彻底清空**：用户明确希望保留项目检测与检测历史功能作为本机私有用户数据，且需提供持久化开关控制「是否留档检测结果」（关闭时仅查看结论不落盘），以及一键「彻底清空」全部项目与历史数据的能力。
2. **暂不脱敏留存（Axiom 87 口径变更）**：用户裁定当前阶段**暂不脱敏**（后续需要脱敏时再单独迭代），以便用户在自己设备的检测历史中直接查看当时的送检 CAS 含量与完整结论，并支持一键载入重测。
3. **多人 / 多新环境物理防泄露**：应用将分发给多人并在多台新电脑/同机多账号运行。当前构建流程会在便携包携带预构建 `compliance.db`、且生产运行期会探查 `exe_dir` / `cwd` 下的共享 `.db`，存在多用户共用同一库或携带构建机数据造成泄露的风险。需要重构为**每个新环境安装即自动从只读种子初始化独立空白数据库 + 支持同机多工作区物理隔离**。

## What Changes
- **多人与多环境数据库隔离（L1 / L4 / 发布流程）**：
  - 修改 `src-tauri/src/lib.rs` 路径解析：生产（Release）版本默认固定使用当前 OS 用户私有数据目录（`app_local_data_dir()`）或显式创建的本机独立工作区（`workspaces/<id>/compliance.db`），**禁止自动挂接共享 `cwd/output/compliance.db` 或共用 `exe_dir` 库**（开发调试模式与显式环境变量 `CHEMSHIELD_DATA_DIR` 除外）。
  - 修改 `.github/workflows/release.yml` 便携压缩包打包：移除 `compliance.db` / `cas_catalog.db` 复制步骤，仅打包 `ChemShield.exe`、`chemshield_api.exe` 与只读 `schemas/`，确保每台新设备 / 每个新系统用户首次启动时自动从 `schemas/` 在自己隔离目录从零初始化独立数据库（12 部法规 + 53,292 条词库，0 项目记录）。
  - 新增同一本机用户切换/新建独立个人工作区数据库能力（每个工作区拥有独立的 `compliance.db` 与 `user_preferences.json`，切换立即生效且物理文件级隔离）。
- **暂不脱敏完整留档与「是否留档检测结果」持久化开关（L1 / L3 / L4）**：
  - 新增本机 `user_preferences.json` 管理（`archive_enabled: bool` 持久化读写）。
  - 在 `CasCheckView` 与 `ProjectRecordsView` 暴露「自动留档检测结果」开关：开启且绑定项目+型号时，检测完成自动保存完整检测记录；关闭时仅展示本次报告，不写入 SQLite。
  - 更新 `domain/project_service.rs` 写入 v2.0 完整快照（保留 `input_rows` 原始录入含量/单位/备注与完整 `ComplianceReport`，同时向后兼容读取历史 v1.0 脱敏快照），并在 `ProjectRecordsView` 历史详情支持查看含测值与「载入本次物质重测」。
- **彻底清空项目记录（L1 / L3 / L4）**：
  - 在 `repo.rs` 与 `project_service.rs` 新增事务级 `clear_all_project_records`（清空 `evaluation_results` 与 `projects` 后执行 `VACUUM` 释放并抹除空闲页残留，完全不触碰 `regulations` / `substance_groups` / `regulation_rules` 及词库）。
  - 在 `ProjectRecordsView` 增加带防误触二次确认弹窗的「彻底清空」操作，并打包验证桌面端 `1.0.6`。

## Impact
- **Affected specs**: `sqlite-storage`, `cas-input-validation`
- **Affected L1/L3**: `src-tauri/src/infra/db/repo.rs`, `src-tauri/src/domain/project_service.rs`, `src-tauri/src/lib.rs`
- **Affected L4 & CI/Build**: `src/services/projects.ts`, `src/components/ProjectRecordsView.tsx`, `src/components/CasCheckView.tsx`, `src/components/ComplianceReportView.tsx`, `src/App.tsx`, `src/styles/tokens.css`, `.github/workflows/release.yml`, `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`
- **Zero-Touch L2**: `src-tauri/src/core/` 完全不改；`schema.sql` 保持 5 表结构不增删表。
