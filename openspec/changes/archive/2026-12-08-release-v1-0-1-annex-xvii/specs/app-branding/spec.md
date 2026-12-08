## ADDED Requirements

### Requirement: ChemShield v1.0.1 签名升级发行版与便携运行包同步交付
The project MUST bump package metadata cleanly to `1.0.1` across `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json` while keeping L2/L1 engines and `schemas/` intact, MUST support direct TSV-to-SQLite seeding in `scripts/build_cas_catalog.py` for automated release builds, MUST sign and package the Windows x64 NSIS installer (`ChemShield_1.0.1_x64-setup.exe` + `.sig`), `latest.json`, and updated self-contained portable archive (`ChemShield-v1.0.1-win-x64.zip` with 5 regulations including `EU_REACH_ANNEX_XVII` and 53,254-entry CAS catalog), and MUST publish them to GitHub Release `v1.0.1` so existing `v1.0.0` installations can test seamless in-app auto-updating.

#### Scenario: 1.0.1 Release 资产完整且可被 v1.0.0 客户端检出升级
- **WHEN** 检查 GitHub Release `v1.0.1` 的 `latest.json`、安装包、Ed25519 `.sig` 签名与便携压缩包，或在 `v1.0.0` 客户端触发在线更新检测
- **THEN** 客户端可正确拉取 `latest.json` 识别 `1.0.1` 版本并通过公钥签名校验升级至内置 `EU_REACH_ANNEX_XVII`（3,755 条规则）与 L2 修复的最新版 `ChemShield`。
