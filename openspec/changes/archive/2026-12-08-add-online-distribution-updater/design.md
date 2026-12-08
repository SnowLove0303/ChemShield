# Design: 双通道在线版本管理与快速分发三元设计

## 1. 三元分账（L1 Config / L2 Pure Core / L3 Sync & L4 Packaging）
- **L2 Pure Engine (`src-tauri/src/core/`, Zero-Touch)**：不引入网络请求、不碰文件 IO、不写入任何镜像 URL 或版本号字面量。
- **L1 Pluggable Config & Index (`schemas/manifest.json`, `schemas/update-sources.json`)**：
  - `schemas/manifest.json` 由确定性脚本 `scripts/generate_manifest.py` 扫描 `schemas/regulations/*.json` 与 `schemas/catalogs/iecsc_cas_catalog.tsv` 生成，记录 `code`、`version`、`rule_count`、`path` 与 `sha256`。
  - `schemas/update-sources.json` 以数据配置定义默认回退镜像列表（`manifest_sources` 与 `updater_endpoint_templates`），用户亦可在 UI 保存 `custom_source_base_url` 优先覆写。
- **L3 Domain Sync & Path Isolation (`src-tauri/src/domain/sync.rs`, `src-tauri/src/lib.rs`)**：
  - **路径隔离策略（B1 兼容关键）**：
    - 当运行目录存在预置 `compliance.db` 且可写（绿色便携版形态）→ 沿用同目录读写；
    - 否则（NSIS 安装至只读 `Program Files` 等标准安装态）→ 统一读写 `app.path().app_local_data_dir()` 下的 `compliance.db` / `cas_catalog.db` / `sync_state.json`，确保安装器覆盖升级 `ChemShield.exe` 时**绝不触碰用户数据库**；
    - 首次安装为空库时，仍从安装包旁 `resources` / `schemas/` 离线种子初始化 4 部内置法规与 51,541 条词典，保证装好断网立即可用。
  - **严格守卫 `compliance.db` 5 表不变量**：同步状态与用户偏好全部存入同级 JSON 文件 `sync_state.json`（`last_checked_at`, `last_synced_at`, `auto_sync_rules`, `custom_source_base_url`, `applied_packs`），绝不污染 SQLite 表结构。
  - **多源容错与原子安全**：
    1. 读取 `custom_source_base_url`（若非空）+ L1 `update-sources.json` 列表，使用 `reqwest` (`rustls-tls`) 短超时顺序探测可用源拉取 `manifest.json`；
    2. 逐项比对 `applied_packs[code]` 与当前 DB 内法规数量/版本，列出差异项；
    3. 拉取差异 `.json` 与 `.tsv` 后先行计算 **SHA-256**，与 `manifest.json` 不符立即拒绝并中止；
    4. 校验通过后调用 `import_regulation_pack_str`（内部已自带 CAS 校验位与 SQLite 事务回滚）与 `sync_catalog_from_tsv_str`（`INSERT ... ON CONFLICT DO UPDATE` 且对 `source = 'MANUAL'` 零覆盖），最后持久化 `sync_state.json`。
- **L4 Tauri Updater, NSIS Installer & CI (`tauri.conf.json`, `capabilities/`, `.github/workflows/release.yml`, `src/`)**：
  - `tauri.conf.json` 开启 `bundle.active = true`、`targets = ["nsis"]`、`createUpdaterArtifacts = true`，配置简体中文 NSIS 安装向导与 `plugins.updater.pubkey` + 多端点列表；
  - Rust 启动时支持依据 `sync_state.json` 的 `custom_source_base_url` 与 L1 源表动态构造 `tauri_plugin_updater` 运行时端点（或回退默认端点）；
  - 前端 `SubNavBar` 右侧增设精简更新胶囊（遵循 `check-ui-slop.mjs` 少徽章/零嵌套卡片原则），点击打开 `UpdateCenterModal` 管理「法规热更新」「客户端安装升级」与「自动检查/自定义源配置」。
