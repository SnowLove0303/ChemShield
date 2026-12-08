## 1. [ISSUE-01] 恢复安装版 vs 便携版精准识别
- [x] 1.1 在 `src-tauri/src/lib.rs` 新增 `detect_install_runtime_mode()`（非 debug 模式下检测同级目录是否存在 NSIS 生成的 `uninstall.exe`，区分 `"installed"` 与 `"portable"`），使安装版稳定保留「更新并重启」一键升级能力

## 2. [ISSUE-02] 客户端离线/检更失败状态准确展示
- [x] 2.1 在 `src/App.tsx` 顶栏状态与 `src/components/UpdateCenterModal.tsx` 客户端区块显式区分 `appCheck?.offline_reason`（显示「离线」而非绿色「已是最新」），同时严守少字原则与无冗余文本约束

## 3. [ISSUE-03] 新用户默认开启规则自动同步与工作区切换同步
- [x] 3.1 在 `src-tauri/src/domain/sync.rs` 将新环境默认 `auto_sync_rules` 设为 `true`（仍允许用户关闭并持久化），并在 `src/App.tsx` 工作区创建/切换/移除后触发 `runUpdateCheck(true)`

## 4. [ISSUE-04] 国内可用多镜像源回落与安装包分源验证下载
- [x] 4.1 更新 L1 `schemas/update-sources.json`（移除 TLS 失败节点 `ghfast.top`，接入可达的 `gh-proxy.com` 镜像回落）
- [x] 4.2 在 `src-tauri/src/domain/sync.rs` 新增基于 L1 配置的 `build_download_candidates`，并在 `src-tauri/src/lib.rs` 为 `check_app_update` 设置 10s 超时且暴露 `download_url`，在 `install_app_update` 实现多镜像流式下载并交由 `Update::install(&bytes)` 完成 Minisign 验签安装

## 5. [ISSUE-05] 便携版直达链接引导与 `v1.0.6` 全链路发版推送
- [x] 5.1 在 `src/services/sync.ts` 与 `src/components/UpdateCenterModal.tsx` 为便携版新版提示接入精准 `download_url` 跳转及便捷「复制链接」按钮，确保 `check-ui-slop.mjs` 0 违规
- [x] 5.2 运行全量构建、测试、Clippy、静态审计、`openspec` 归档校验，重新构建 `v1.0.6` 本地产物并提交推送 `main` 与 `v1.0.6` Release Tag
