# Design: ChemShield v1.0.0 版本定型与 GitHub 发行版交付设计

## 1. 三元分账（Engine / Schema / Release Manifest & Packaging）
- **Engine (`L2`, Zero-Touch)**：`src/` 与 `src-tauri/src/` 源码完全不变，已通过全部静态守卫与测试。
- **Schema (`L1`, Zero-Touch)**：`schemas/regulations/*.json` 与 `schemas/catalogs/iecsc_cas_catalog.tsv` 完全不变。
- **Release Manifests, Docs & Packaging (`L4` 交付层)**：
  1. 统一三处清单元信息版本为 `"1.0.0"`：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`（连带 `Cargo.lock` 包版本同步）。
  2. `README.md` 严格依据实测数字与目录结构撰写，零虚构参数、零失效链接、遵守简洁排版与规范。
  3. 保持 `.gitignore` 对 `src-tauri/target/`、`node_modules/`、`dist/`、`output/` 的排除策略，保证 Git 历史纯净无二进制膨胀；将已编译完成的便携运行目录（`ChemShield.exe`、`compliance.db`、`cas_catalog.db`、`schemas/`）打包为 `output/ChemShield-v1.0.0-win-x64.zip` 挂载至 GitHub Release `v1.0.0`。
  4. 本地默认分支由 `master` 平滑重命名为 `main`，绑定 `origin = https://github.com/SnowLove0303/ChemShield.git` 后推送 `main` 与 `v1.0.0` 标签并发布 Release。
