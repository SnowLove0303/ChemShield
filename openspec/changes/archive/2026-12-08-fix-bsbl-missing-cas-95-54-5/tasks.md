## 1. 补录 CAS 95-54-5 与全链路同步
- [x] 1.1 在 `schemas/regulations/bsbl.json`、`docs/bsbl_cleaning_report.json`、`README.md` 与 `src-tauri/tests/regulation_pack_tests.rs` 补录并对齐 `95-54-5`（`1,403` 条规则 / `1,356` 个唯一 CAS / 总规则 `1,969` 条）
- [x] 1.2 重新导入 `output/compliance.db`、同步 `output/schemas/`、重打包 `output/ChemShield-v1.0.0-win-x64.zip`，并通过 `cargo clippy`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 与 `openspec validate --all --strict`
- [x] 1.3 归档 OpenSpec 变更、提交 Git 并更新远端 `SnowLove0303/ChemShield` `main` 分支、`v1.0.0` 标签及 Release 发行包附件
