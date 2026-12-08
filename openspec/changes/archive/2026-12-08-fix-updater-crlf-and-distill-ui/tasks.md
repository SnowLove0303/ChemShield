## 1. 跨平台 LF 字节一致性修复（`[ISSUE-02]`）
- [x] 1.1 创建 `.gitattributes` 锁定 `schemas/` 下 `.json`/`.tsv` 为 `eol=lf`，规范 `scripts/generate_manifest.py` 强制 `newline="\n"` 写出，并将 `schemas/` 全部文件归一化为 LF 且重新生成与校验 `schemas/manifest.json`（`--check` 退出码 0）
- [x] 1.2 清理陈旧 `output/sync_state.json` 并同步 LF 版至 `output/schemas/`

## 2. 更新中心界面极简去冗（`[ISSUE-01]`）
- [x] 2.1 修改 `src/components/UpdateCenterModal.tsx` 与 `src/App.tsx`：移除长连接源 URL、本机数据目录路径、长 URL 占位符及解释性长句，全部标题与状态文案按少字原则精简

## 3. 回归验证、OpenSpec 归档与 `v1.0.2` 发版上线
- [x] 3.1 升级版本号至 `1.0.2`（`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`），运行 `pnpm build`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 3.2 执行带签名 `pnpm tauri build` 并更新 `output/`（`ChemShield.exe`、`ChemShield_1.0.2_x64-setup.exe(.sig)`、`ChemShield-v1.0.2-win-x64.zip`、`latest.json`）
- [x] 3.3 归档 OpenSpec、`openspec validate --all --strict`，提交推送 `main` 并发布 GitHub Release `v1.0.2` 实测远端资源 LF 字节 SHA-256 与清单完全匹配
