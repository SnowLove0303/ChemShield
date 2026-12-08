# Change: 补录 BSBL 源表第 23 行遗漏 CAS 95-54-5（邻苯二胺）

## Why
对 `05_BSBL_01_受限物质总表(1726条_已修复日期并全量补全CAS).csv` 执行逐 CAS 集合反查审计时发现：第 23 行 `苯二胺及其盐`（`106-50-3 (对苯二胺) / 95-54-5 (邻苯二胺)`，`物质组`）因紧邻其后的第 24–26 行只展开了对苯二胺（`106-50-3`、`624-18-0`），原清洗过程跳过该 `物质组` 标题行时导致 `95-54-5`（邻苯二胺）成为全表 1,356 个合法 CAS 中唯一漏网的单 CAS。

## What Changes
- 在 `schemas/regulations/bsbl.json` 的 `GRP_BSBL_AMINES` 组别中补录 `95-54-5`（`邻苯二胺 (o-Phenylenediamine)`，`BLACKLIST`，`150.0 ppm`），并将 `profile.controlled_objects` 口径同步为 `1403` 条规则 / `1356` 个去重 CAS；
- 同步更新 `docs/bsbl_cleaning_report.json`、`README.md` 与 `src-tauri/tests/regulation_pack_tests.rs`；
- 重新运行 `import_packs` 更新 `output/compliance.db`、同步 `output/schemas/`、重新打包 `output/ChemShield-v1.0.0-win-x64.zip` 并更新 GitHub `main` 与 `v1.0.0` Release。

## Impact
- L1 / Docs / Tests：`schemas/regulations/bsbl.json`、`docs/bsbl_cleaning_report.json`、`README.md`、`src-tauri/tests/regulation_pack_tests.rs`、`output/{compliance.db,schemas/bsbl.json,ChemShield-v1.0.0-win-x64.zip}`。
- Zero-Touch：`src/` 与 `src-tauri/src/` 零改动。
