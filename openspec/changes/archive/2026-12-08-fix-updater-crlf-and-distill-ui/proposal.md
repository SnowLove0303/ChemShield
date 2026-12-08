# Change: 修复跨平台换行导致的在线更新 SHA-256 校验失败并极简化更新中心界面

## Why
1. **`[ISSUE-02]` 跨平台换行差异导致在线更新 SHA-256 校验失败**：实测对比显示 Windows 本地 `schemas/` 目录下 6 份数据与清单文件（含 `iecsc_cas_catalog.tsv` 及 5 部法规/清单 JSON）因 CRLF (`\r\n`) 换行产生摘要 `6a9bba18...`，而 GitHub Raw/CDN 统一返回仓库存储的 LF (`\n`) 字节（摘要 `d383c6d9...`），导致客户端在热更新下载时必然触发 `SHA-256 校验失败` 并中止写入；同时 `output/sync_state.json` 残留旧版本状态导致本地新包误显示 `法规更新 (1)`。
2. **`[ISSUE-01]` 更新中心 UI 非必要说明冗杂**：实测界面在正常使用状态下暴露了冗长连接源 URL、本机磁盘数据目录路径、长句解释与镜像根地址长占位符，干扰核心操作视线，不符合系统极简「少字原则」。

## What Changes
- **根因消除：`schemas/` 统一 LF 换行并由 Git 契约强制锁定（`.gitattributes`, `scripts/generate_manifest.py`, `schemas/**`）**：
  - 新增仓库根 `.gitattributes`，强制 `schemas/** text eol=lf`（覆盖 `*.json` 与 `*.tsv`）；
  - 将 `schemas/` 下全部文本资产归一化为 LF，并使 `scripts/generate_manifest.py` 固定以 `newline="\n"` 生成 `schemas/manifest.json`，确保本地构建、Windows 工作区、CI 与 GitHub Raw/CDN 返回逐字节一致的 SHA-256；
  - 清理历史残留状态文件 `output/sync_state.json`，同步刷新 `output/schemas/`。
- **更新中心界面极简去冗（`src/components/UpdateCenterModal.tsx`, `src/App.tsx`）**：
  - 删除长串连接源 URL 展示、本机数据目录绝对路径展示、默认长网址占位符及解释性副标题；
  - 将弹窗标题、状态提示、设置标签、错误提示与按钮文案精简至必要信息（例：`法规库与词典`、`已载入 X 部法规`、`CAS 中文词典`、`启动时自动更新法规库`、`自定义源（可选）`），同步检查静态 UI-Slop 零违规。
- **发布验证版 `v1.0.2`**：
  - 版本号升至 `1.0.2`（`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`），重新签名打包安装包与绿色便携压缩包并推送 `main` 与 Release `v1.0.2`，供用户直连测试热更新与自动升级。

## Impact
- **拟变清单**：`.gitattributes`（新建）、`schemas/**`（仅 LF 换行归一化与重算 `manifest.json` 摘要，业务内容 0 改动）、`scripts/generate_manifest.py`、`src/components/UpdateCenterModal.tsx`、`src/App.tsx`、`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`output/`。
- **Zero-Touch 保持现状清单**：`src-tauri/src/`（Rust 核心合规引擎 `core/`、导入校验 `domain/` 与数据库层 `infra/` 完全零改动）、`compliance.db` 5 表结构、`cas_catalog.db` 数据记录与所有 5 部 L1 法规业务规则内容均保持零改动。
