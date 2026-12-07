## 1. 版本定型与文档编写
- [x] 1.1 将 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 版本号升级为 `1.0.0`
- [x] 1.2 在仓库根目录撰写以简体中文为主的正式 `README.md`（覆盖特性、4 大法规清单、51,541 条离线词典、L0–L4 架构、本地开发构建与绿色发行版使用说明）

## 2. 全量验证、发行版打包与 GitHub 发布
- [x] 2.1 运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验收并运行 `pnpm tauri build --no-bundle` 构建 `1.0.0` Release `ChemShield.exe`
- [x] 2.2 更新 `output/ChemShield.exe`，核验 `output/{ChemShield.exe,compliance.db,cas_catalog.db,schemas/}` 完整性并打包生成 `output/ChemShield-v1.0.0-win-x64.zip`
- [x] 2.3 完成 `openspec archive release-v1-github-chemshield` 与 `openspec validate --all --strict`，Commit 全部变更，重命名主分支为 `main`，绑定 `origin` 推送全部代码与 `v1.0.0` 标签至 `SnowLove0303/ChemShield` 并创建 GitHub Release 上传便携发行包
