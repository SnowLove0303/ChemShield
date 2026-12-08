## 1. 更新中心极简与渐进披露重构
- [x] 1.1 修改 `src/components/UpdateCenterModal.tsx`、`src/App.tsx` 与 `src/styles/tokens.css`：收窄至 `480px`，默认仅显示「法规库」与「客户端」两行核心状态/操作，移除 UTC 时间戳、移除 `upd-notes` 发行说明段落，并将自动更新开关与自定义镜像源折叠进默认收起的 `更新设置` 开关内，同步精简弹窗内反馈短语
- [x] 1.2 同步升级 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json` 至 `1.0.3`

## 2. 全量验证、签名发布 `v1.0.3` 与归档
- [x] 2.1 运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `scripts/generate_manifest.py --check`
- [x] 2.2 运行签名 `pnpm tauri build`、`package_release.py`、OpenSpec 归档与 `openspec validate --all --strict`，推送 `main` 并发布 GitHub Release `v1.0.3`
