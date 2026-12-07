# Change: 清洗并接入 bluesign® BSBL v8.0 受限物质清单 L1 法规数据包与离线词库

## Why
本机旧版工作台存有 `BSBL v8.0`（bluesign® SYSTEM BLACK LIMITS，2026-08-27 读取，Wiki 修订号 445）受限物质清单（1,726 行），覆盖纺织品、皮革、高分子材料及化学助剂等领域的核心禁用/限量/监控化学品，是新系统 `ChemShield` 继 `EU_ROHS`、`CN_ROHS`、`EU_REACH_SVHC` 之后的重要通用与行业级扩展法规。但原始数据存在 Excel 错期假 CAS、EC 号混杂、多 CAS 合写、Annex I 分页撕裂与限值缺失、单位（`mg/kg`/`μg/kg`）与相对引用（`同上`/`适用组限值`/`—`）不统一等脏数据问题，必须按新系统 `regulation-pack.schema.json` 标准完成彻底清洗与规范化后，以纯 **L1 数据包** 方式安全入库。

## What Changes
- **数据清洗与审计底稿 (`docs/bsbl_cleaning_report.json`)**：
  - 以 `D:\应用研究\统一启动器\法律法规物质限制清单_CSV导出\05_BSBL_01_受限物质总表(1726条_已修复日期并全量补全CAS).csv` 为主数据源，交叉核验 `E:\程序开发\guanzhitong 废弃\旧版\03_数据库\法规数据库\物质限制清单\BSBL-物质限制清单-2026-08-27.db` 与 `05_BSBL_02_分类目录与条目数(51类).csv`，逐条解决 `[ISSUE-01]` 至 `[ISSUE-06]` 清洗缺陷并输出可审计的清洗统计、修复/剔除清单与分组映射证据。
- **L1 法规数据包 (`schemas/regulations/bsbl.json`)**：
  - 按用户 Gate 1 裁定口径（**A1 全量穿透 + B1 分情景保留 + C1 Monitoring/管理要求映射 `CONDITIONAL` + D 全球多行业**）生成符合 `schemas/regulation-pack.schema.json` 的 `BSBL` 法规包：
    - `code: "BSBL"`、`country_region: "GLOBAL"`、`industry: "通用,纺织皮革,高分子材料,化学助剂"`、`version: "v8.0 (2026-08-27)"`；
    - 完整 9 字段 `profile`（载明 bluesign® 权威依据、主清单与 Annex I 覆盖范围、无单一 CAS 家族/EC 大类清单、基质分材质判定与豁免说明）；
    - 将 Annex I 的 16 个断页标题彻底去撕裂并归并至整洁化学类别分组（`GRP_BSBL_*`），无任何残留 `(续)`、`+ ...开始` 分页前缀；
    - 仅保留通过严格 CAS 校验位的单一合法 CAS 规则，全部单位统一转换为 `ppm`（含 `μg/kg → ppm` ÷ 1000）。
- **L1 离线词库与数据库同步 (`schemas/catalogs/iecsc_cas_catalog.tsv`, `output/cas_catalog.db`, `output/compliance.db`, `output/schemas/`)**：
  - 将 BSBL 新增合法 CAS 缺失的简体中文与英文化学名称无损追加至 `iecsc_cas_catalog.tsv` 并幂等同步至 `output/cas_catalog.db`（绝不覆盖现有 `IECSC` / `MANUAL` 条目）；
  - 使用既有 `import_packs` 导入 `schemas/regulations/bsbl.json` 至 `output/compliance.db` 并同步 `output/schemas/`；
  - 在 `src-tauri/tests/regulation_pack_tests.rs` 补充 `bsbl.json` 集成验证测试，覆盖幂等入库、全规则校验、多情景规则、`CONDITIONAL` 监控与 `μg/kg → ppm` 精度验证。

## Impact
- **L1 数据与测试资产**：`docs/bsbl_cleaning_report.json`、`schemas/regulations/bsbl.json`、`schemas/catalogs/iecsc_cas_catalog.tsv`、`output/compliance.db`、`output/cas_catalog.db`、`output/schemas/`、`src-tauri/tests/regulation_pack_tests.rs`。
- **Zero-Touch 保持现状清单**：`src-tauri/src/`（Rust L2 引擎与 L3 DB/CLI）与 `src/`（React 前端 L4 UI）**全部保持零改动**。
