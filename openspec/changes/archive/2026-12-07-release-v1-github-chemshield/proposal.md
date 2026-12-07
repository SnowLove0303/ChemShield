# Change: 升级 ChemShield 至 1.0.0 正式版本、编写中文仓库 README、构建发行版并全量推送 GitHub

## Why
`ChemShield`（通用级法律法规合规核查桌面系统）已完成全部核心能力、四部权威 L1 法规数据包（`CN_ROHS`、`EU_ROHS`、`EU_REACH_SVHC`、`BSBL v8.0`，共 1,968 条规则）以及 51,541 条离线 CAS 中文词典的建设与验证。现需将其正式发布为 **1.0.0** 开源发行版本，全量推送至公开仓库 `https://github.com/SnowLove0303/ChemShield`，并提供高质量中文 `README.md` 与开箱即用的 `v1.0.0` Release 发行包。

## What Changes
- **工程版本号定型 (`1.0.0`)**：
  - 将 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 中的 `version` 字段由 `"0.1.0"` 统一升级为 `"1.0.0"`（并随 Cargo 构建同步更新 `src-tauri/Cargo.lock`）。
- **仓库首页说明文档 (`README.md`)**：
  - 在仓库根目录创建简体中文为主（附英文副标题与术语对照）的 `README.md`，准确呈现产品定位、核心功能（CAS 录入/导入、三层离线中文词库与别名展示、受限物质全量预警、分组/多情景加和警告）、已内置 4 部法规明细表、L0–L4 可插拔法规包接入指南、项目目录结构与本地构建/下载运行方式。
- **v1.0.0 发行版构建与打包 (`output/ChemShield.exe` & `ChemShield-v1.0.0-win-x64.zip`)**：
  - 执行 `pnpm tauri build --no-bundle` 重新编译内置 `1.0.0` 版本信息与最新前端构建产物的 Windows Release 可执行程序，更新 `output/ChemShield.exe`，确认与 `output/{compliance.db,cas_catalog.db,schemas/}` 一并打包为便携版压缩包 `output/ChemShield-v1.0.0-win-x64.zip`。
- **OpenSpec 归档、全量推送与 GitHub Release (`v1.0.0`)**：
  - 绑定远端 `origin` 为 `https://github.com/SnowLove0303/ChemShield.git`，将主分支标准化为 `main` 并全量推送全部提交历史与 `v1.0.0` 标签；
  - 使用 `gh release create v1.0.0` 创建正式 GitHub Release，上传开箱即用便携发行包 `ChemShield-v1.0.0-win-x64.zip`。

## Impact
- **拟变清单**：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.lock`、`README.md`；远端仓库 `SnowLove0303/ChemShield`（`main` 分支、Tag `v1.0.0`、GitHub Release `v1.0.0`）；本地 `output/ChemShield.exe` 与 `output/ChemShield-v1.0.0-win-x64.zip`（受 `.gitignore` 保护，不入 Git 历史）。
- **保持现状清单（Zero-Touch）**：`src/`、`src-tauri/src/`、`src-tauri/tests/`、`schemas/`、`docs/` 业务代码、测试与 L1 法规/词库数据均保持零改动。
