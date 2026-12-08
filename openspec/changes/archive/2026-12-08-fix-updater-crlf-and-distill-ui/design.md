# Design: 跨平台 LF 一致性根治 SHA-256 失败与更新中心少字精简

## 1. 问题台账根治方案（[ISSUE-01] / [ISSUE-02]）

### 1.1 `[ISSUE-02]` 跨平台 LF/CRLF 字节统一方案
- **实测根因证据**：
  - Windows 工作区中 `schemas/catalogs/iecsc_cas_catalog.tsv` 含 `\r\n`（SHA-256 = `6a9bba18f332...`）；
  - 实测抓取远端 `https://raw.githubusercontent.com/SnowLove0303/ChemShield/main/schemas/catalogs/iecsc_cas_catalog.tsv` 为 `\n`（6,466,069 bytes，SHA-256 = `d383c6d94be7...`），与报错截图 `期望 6a9bba18...，实际 d383c6d9...` 完全吻合。
  - 同理影响 `schemas/manifest.json` 及 `bsbl.json`、`cn_rohs.json`、`eu_reach_svhc.json`、`eu_reach_annex_xvii.json`（均因 Windows 生成或检出带 `\r\n`）。
- **设计方案**：
  1. 在仓库根目录设置 `.gitattributes`：`*.json text eol=lf`、`*.tsv text eol=lf`（或精准限定 `schemas/** text eol=lf`），阻止 Git Windows `autocrlf=true` 将 `\n` 改写为 `\r\n`。
  2. 将 `schemas/` 内全部文件（`manifest.json`、`update-sources.json`、`regulation-pack.schema.json`、`regulations/*.json`、`catalogs/iecsc_cas_catalog.tsv`）统一归一化为 `\n`（不改变任何字符内容，仅消除 `\r`）；并在 `scripts/generate_manifest.py` 使用 `open(..., "w", encoding="utf-8", newline="\n")` 写出 `manifest.json`。
  3. 同步复制 LF 版至 `output/schemas/`，并清理运行期生成的陈旧 `output/sync_state.json`，确保便携版初次启动由 `reconcile_sync_state_with_bundled_manifest` 自动校准为当前 5 部法规与最新 `catalog_sha256`（`已是最新`，不误报 `更新 (1)`）。
  4. **向下兼容收益**：一旦 `main` 分支的 `schemas/` 与 `manifest.json` 全量对齐为 LF，线上老版本客户端（`v1.0.0` / `v1.0.1`）拉取热更新也会立即通过严格 SHA-256 校验，无需弱化 Rust 端 `verify_and_apply_downloaded_payload` 安全防线！

### 1.2 `[ISSUE-01]` 更新中心极简「少字原则」精简
对照用户截图逐项清理冗余文案：
- **标题栏**：保持 `版本与在线更新` · `v1.0.x · 便携版/安装版` · `立即检查`。
- **法规与词典区块**：
  - 标题改为 `法规库与词典`，元信息仅显示 `已载入 {N} 部法规`（若已同步则附短日期）；
  - 删除冗长的 `当前连接源：https://raw.githubusercontent.com/...`；
  - 离线状态精简为 `无法连接更新源`；
  - 待更新列表仅保留名称与规则数/词条数，删除 `保留手工覆盖，仅追加补充条目` 等解释废话。
- **客户端软件区块**：
  - 标题改为 `客户端软件`，副标题精简为 `v{ver}`（有更新时显示 `有新版 v{latest}`），右侧直接状态词 `已是最新` / `更新并重启` / `下载新版`。
- **同步设置区块**：
  - 标题改为 `设置`；
  - 复选框改为 `启动时自动检查更新`；
  - 输入框标签改为 `自定义镜像源（可选）`，占位符改为 `留空使用默认源`（去掉长 URL）；
  - **移除** `数据目录：F:\项目\...` 内部路径展示；
  - 操作反馈与错误条（`App.tsx`）同样采用短语化提示（如 `已保存`、`已更新 {n} 部法规`）。
