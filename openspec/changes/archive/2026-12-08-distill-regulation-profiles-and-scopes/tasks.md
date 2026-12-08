## 1. L1 三部法规说明与适用范围重写（`[ISSUE-04][ISSUE-05]`）
- [x] 1.1 按通俗少字标杆重写 `schemas/regulations/eu_reach_annex_xvii.json`、`eu_reach_svhc.json`、`bsbl.json` 的 `regulation.profile`（清除全部研发枚举词与超长堆砌，保持核心测试断言词及业务完整性）与全部规则的 `scope`（移除 `|` 拼接墙与冗余限值/日期/测试方法，确保 0 `duplicate rule key`、0 规则/限值变更）
- [x] 1.2 使用 LF 写出更新文件并重新生成校验 `schemas/manifest.json`（`--check` 退出码 0），幂等导入 `output/compliance.db` 并同步更新 `output/schemas/`

## 2. L4 详情页说明默认折叠与 v1.0.4 构建验证（`[ISSUE-06]`）
- [x] 2.1 修改 `src/components/RegulationDetailView.tsx` 使 `profileExpanded` 默认收起并在切换法规时复位；升级版本至 `1.0.4`（`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`）
- [x] 2.2 运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与带签名 `pnpm tauri build`（同步 `output/`）
- [x] 2.3 归档 OpenSpec、`openspec validate --all --strict`，推送 `main` 并发布 `v1.0.4` 及核验远端 SHA-256
