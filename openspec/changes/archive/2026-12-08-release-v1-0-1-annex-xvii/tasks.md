## 1. 版本清单与构建脚本准备
- [x] 1.1 更新 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock` 与 `src-tauri/tauri.conf.json` 版本号为 `1.0.1`
- [x] 1.2 增强 `scripts/build_cas_catalog.py` 支持 `--tsv` + `--db` 直接导入模式，并在 `.github/workflows/release.yml` 开启 `includeUpdaterJson: true`

## 2. 全量测试、签名打包与 GitHub Release 发布
- [x] 2.1 运行 `scripts/generate_manifest.py --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与带签名 `pnpm tauri build`
- [x] 2.2 更新 `output/ChemShield.exe`、`output/ChemShield_1.0.1_x64-setup.exe`、`.sig`、`output/ChemShield-v1.0.1-win-x64.zip` 与 `output/latest.json`
- [x] 2.3 归档 OpenSpec、`openspec validate --all --strict`，提交推送 `main` 并通过 `gh release create v1.0.1` 发布全部 4 项签名与便携发行资产
