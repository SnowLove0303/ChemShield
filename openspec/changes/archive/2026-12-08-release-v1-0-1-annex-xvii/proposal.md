# Change: 发布 ChemShield v1.0.1 正式发行版（内置 EU REACH 附录 XVII 全量库与 L2 条件判定修复）

## Why
1. 用户要求直接发布包含最新 `EU_REACH_ANNEX_XVII`（2026 版 Entry 01–83）与 `report.rs` L2/L3 条件受限/非加和分组修复的软件版本，以便实测安装版在线自动升级（`v1.0.0 → v1.0.1`）及便携版直接运行；
2. 同时发现 `.github/workflows/release.yml` 调用 `scripts/build_cas_catalog.py --tsv ... --db ...`，而当前 `build_cas_catalog.py` 尚缺对应 CLI 参数支持，需在发布 `v1.0.1` Tag 前补齐兼容，保证本地与 GitHub Actions 构建均全绿。

## What Changes
- **版本升级至 `1.0.1`**：同步更新 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock` 与 `src-tauri/tauri.conf.json` 中的版本号为 `1.0.1`；
- **CLI 发布辅助兼容 (`scripts/build_cas_catalog.py`)**：支持 `--tsv` + `--db` 直接同步构建 `cas_catalog.db`（兼容 `.github/workflows/release.yml` 既定调用），保持完整重建流程兼容；`.github/workflows/release.yml` 启用 `includeUpdaterJson: true`；
- **签名安装包、绿色压缩包与 Release `v1.0.1` 发布**：
  - 使用本地 Ed25519 私钥签名执行 `pnpm tauri build`，生成 `ChemShield_1.0.1_x64-setup.exe` 与 `.sig`；
  - 更新 `output/ChemShield.exe`、`output/ChemShield_1.0.1_x64-setup.exe(.sig)`、`output/ChemShield-v1.0.1-win-x64.zip` 与 `output/latest.json`（含 `1.0.1` 签名、时间与双渠道下载地址）；
  - 提交推送 `main` 并发布 GitHub Release `v1.0.1`，挂载全部 4 项发行资产。

## Impact
- 版本清单：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`
- 工具与 CI：`scripts/build_cas_catalog.py`、`.github/workflows/release.yml`
- 发行目录与远端：`output/`、Git commit/tag `v1.0.1`、GitHub Release `v1.0.1`
- Zero-Touch 保持现状清单：`src/`、`src-tauri/src/`、`schemas/`（含所有 L1 法规与词库、manifest）、`compliance.db` 5 表结构保持完全零改动。
