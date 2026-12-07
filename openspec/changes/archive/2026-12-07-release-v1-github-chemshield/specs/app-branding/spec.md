## ADDED Requirements

### Requirement: ChemShield 1.0.0 正式版本清单、中文 README 与 GitHub Release 发行规范
The repository MUST standardize its release version to `1.0.0` across `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, provide a comprehensive Simplified-Chinese-first `README.md` accurately reflecting the 4 bundled L1 regulations (`CN_ROHS`, `EU_ROHS`, `EU_REACH_SVHC`, `BSBL`) and 51,541-entry CAS catalog, keep compiled binary/build directories excluded from Git history, publish the full repository history on branch `main` and tag `v1.0.0` to `https://github.com/SnowLove0303/ChemShield`, and attach a self-contained portable Windows x64 archive (`ChemShield-v1.0.0-win-x64.zip`) containing `ChemShield.exe`, pre-built `compliance.db` & `cas_catalog.db`, and `schemas/` to GitHub Release `v1.0.0`.

#### Scenario: 1.0.0 源码推送与 Release 发行包完整性校验
- **WHEN** 检查本地清单版本、远端 `SnowLove0303/ChemShield` `main` 分支与 `v1.0.0` Release 页面
- **THEN** 工程版本全量对齐 `1.0.0`，`README.md` 展示清晰准确，远端 `main` 包含全部源码、L1 规则/词库及 OpenSpec 记录，且 `v1.0.0` Release 附件可下载完整的便携绿色运行包。
