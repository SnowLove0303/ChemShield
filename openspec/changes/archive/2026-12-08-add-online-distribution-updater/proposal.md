# Change: 构建 ChemShield 快速分发体系与双通道实时在线更新架构（L1 法规热更新 + L4 客户端自升级）

## Why
当前 `ChemShield v1.0.0` 仅支持手工解压绿色包运行，启动加载在检测到 `compliance.db` 非空即跳过同步，既无软件本体自动升级通道，也无法在不重装程序的前提下实时下发新增/修订的 L1 法规数据包与离线中文词库；面向广泛大众用户（含国内多变网络及离线隔离环境）需要一套开箱安装即用、多源容灾且零丢失本地项目数据的持续分发与实时更新系统。

## What Changes
- **L1 更新索引与可插拔源表 (`schemas/manifest.json`, `schemas/update-sources.json`, `scripts/generate_manifest.py`)**：
  - 生成带全量法规版本、规则数与 SHA-256 指纹的 `schemas/manifest.json` 索引及可配置多源回退表 `schemas/update-sources.json`（含 `raw.githubusercontent.com`、`jsDelivr CDN` 与国内镜像代理节点，零 L2 硬编码）。
- **L3 双模式路径隔离与多源热同步引擎 (`src-tauri/src/domain/sync.rs`, `src-tauri/src/infra/db/catalog.rs`, `src-tauri/src/lib.rs`)**：
  - 安装版自动将运行库落地至系统可写用户目录 `app_local_data_dir`，便携绿色版保留同目录读写并支持状态文件 `sync_state.json`（保持 `compliance.db` 严格 5 张表不变）；
  - 实现多源探测、SHA-256 强制校验、原子事务热导入 `import_regulation_pack_str` 与无损增量更新词库 `sync_catalog_from_tsv_str`（100% 保护用户项目记录、`evaluation_results` 与 `MANUAL` 自定义词条）。
- **L4 客户端升级插件、NSIS 安装器与无打扰更新中心 UI (`src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src/components/UpdateCenterModal.tsx`, `src/services/sync.ts`, `src/components/SubNavBar.tsx`, `src/App.tsx`)**：
  - 接入 `tauri-plugin-updater`（Ed25519 签名校验）与 `tauri-plugin-process`，启用 Windows NSIS 中文安装器与 `createUpdaterArtifacts`；
  - 顶栏增加非打扰状态胶囊与「版本与更新中心」弹层，支持一键热更新法规、安装版软件升级下载重启、设置自动同步法规开关、配置自定义更新源，以及断网静默容错。
- **云端自动化双轨发行流水线 (`.github/workflows/release.yml`, `README.md`)**：
  - 推送 `v*` 标签自动构建签名 NSIS 安装器、`latest.json` 与绿色便携压缩包并发布至 GitHub Releases。

## Impact
- **拟变清单**：`schemas/manifest.json`、`schemas/update-sources.json`、`scripts/generate_manifest.py`、`package.json`、`pnpm-lock.yaml`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`src-tauri/capabilities/default.json`、`src-tauri/src/lib.rs`、`src-tauri/src/domain/{mod.rs,sync.rs}`、`src-tauri/src/infra/db/catalog.rs`、`src-tauri/tests/`、`src/services/sync.ts`、`src/components/{SubNavBar.tsx,UpdateCenterModal.tsx}`、`src/App.tsx`、`src/styles/tokens.css`、`.github/workflows/release.yml`、`README.md`。
- **保持现状清单（Zero-Touch）**：`src-tauri/src/core/`（纯 L2 合规算法引擎 `cas.rs`、`report.rs`）零改动；`compliance.db` 5 张核心表结构零变更；4 部现有 L1 法规内容与词典记录零改写。
