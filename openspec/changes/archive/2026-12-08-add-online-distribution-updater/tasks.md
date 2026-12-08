## 1. L1 索引源表与确定性生成脚本
- [x] 1.1 新增 `scripts/generate_manifest.py`、`schemas/manifest.json` 与 `schemas/update-sources.json`（零 L2 硬编码多源容灾与校验清单），补全脚本单测验证 SHA-256 一致性

## 2. L3 路径隔离、词库增量同步与多源热更新引擎
- [x] 2.1 升级 `src-tauri/src/lib.rs` 实现安装态（`app_local_data_dir`）与绿色便携态双模式路径解析及 `sync_state.json` 持久化（保持 `compliance.db` 严格 5 表不变）
- [x] 2.2 在 `src-tauri/src/infra/db/catalog.rs` 新增无损增量词库同步 `sync_catalog_from_tsv_str`（100% 保护 `MANUAL` 覆写条目）与单元测试
- [x] 2.3 实现 `src-tauri/src/domain/sync.rs`（基于 `reqwest` `rustls-tls` 与 `sha2` 实现自定义源/多镜像探测、SHA-256 校验拦截、原子事务 `import_regulation_pack_str` 热更新及离线容错）并补充完整单测/集成测试
- [x] 2.4 注册 Tauri IPC 命令（`get_sync_status`、`save_sync_preferences`、`check_rule_updates`、`apply_rule_updates`）

## 3. L4 更新中心 UI、Tauri Updater / NSIS 打包与 CI 双轨发布
- [x] 3.1 接入 `tauri-plugin-updater`、`tauri-plugin-process`、生成 Ed25519 更新公钥配置至 `src-tauri/tauri.conf.json` 与 `src-tauri/capabilities/default.json`，开启 Windows 中文 NSIS 安装器构建（含 `schemas/` 离线内置资源打包）
- [x] 3.2 新建 `src/services/sync.ts` 与 `src/components/UpdateCenterModal.tsx`，并在 `src/components/SubNavBar.tsx` / `src/App.tsx` / `src/styles/tokens.css` 接入非打扰状态提示、法规热更新、软件升级重启、自动同步法规开关与自定义更新源界面
- [x] 3.3 新增 `.github/workflows/release.yml`（Tag 触发自动构建签名 NSIS 安装器、`latest.json` 与便携 `.zip` 至 GitHub Releases）并更新 `README.md` 下载/更新/密钥配置指引

## 4. 全链路验证、NSIS 安装器实测与归档发布
- [x] 4.1 执行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`generate_manifest.py --check` 及本地 `pnpm tauri build`（实测生成 NSIS 安装器与绿色包）
- [x] 4.2 更新仓库提交、归档 OpenSpec 变更 `openspec validate --all --strict` 校验并推送 `main`（交付同步生成的 Ed25519 私钥配置说明以便激活云端自动签名发布）
