## ADDED Requirements

### Requirement: Windows 标准 NSIS 安装器、用户数据目录隔离与签名自动升级
The application MUST bundle a Windows x64 NSIS installer with `createUpdaterArtifacts` enabled alongside the existing portable build, MUST configure `tauri-plugin-updater` and `tauri-plugin-process` with Ed25519 public-key verification and non-intrusive update center UI controls, MUST isolate user-writable SQLite databases (`compliance.db`, `cas_catalog.db`, and `sync_state.json`) under `app_local_data_dir` in installed mode while preserving sibling-directory operation in writable portable mode, and MUST provide a tag-triggered GitHub Actions release workflow building both the NSIS updater package and portable archive.

#### Scenario: 安装版升级与用户数据无损保留
- **WHEN** 运行基于 NSIS 构建的 `ChemShield` 客户端执行检查更新或安装程序升级
- **THEN** 程序二进制从安装目录平滑升级且不覆盖 `%LocalAppData%` 下的用户 `compliance.db`/`cas_catalog.db`/`sync_state.json`，绿色便携版依然兼容同目录离线运行。
