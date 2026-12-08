# Design: ChemShield v1.0.1 构建与在线升级包分发

1. **版本递增 (`1.0.0 → 1.0.1`)**：保持 `tauri.conf.json` `plugins.updater.pubkey` 与双源 `endpoints` 不变（已由现有 `v1.0.0` 安装器信任），仅将应用版本提升至 `1.0.1` 以触发客户端在线升级检测。
2. **Ed25519 离线签名与 `latest.json`**：读取本地 `C:\Users\Administrator\.tauri\chemshield.key` 为 `TAURI_SIGNING_PRIVATE_KEY`（配合 `.tauri` 密钥环境），通过 `pnpm tauri build` 生成 NSIS 安装包及 `.sig` 签名文件，并生成符合 Tauri Updater v2 规范的 `latest.json`（`url` 指向 `v1.0.1/ChemShield_1.0.1_x64-setup.exe`）。
3. **CI 与便携数据库同步修复**：`scripts/build_cas_catalog.py` 支持仅从既有 `schemas/catalogs/iecsc_cas_catalog.tsv` 重建 SQLite（`--tsv` / `--db` 可选组合，无需强制 `--iecsc-zip`），使 `.github/workflows/release.yml` 在 `v1.0.1` tag 推送时可直接执行绿灯完成；本地同步打包最新 `output/ChemShield-v1.0.1-win-x64.zip`（含 5 部法规、53,254 行词库及新版 `ChemShield.exe`）。
