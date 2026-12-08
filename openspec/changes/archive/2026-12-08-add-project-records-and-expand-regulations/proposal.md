# Change: 扩充 6 类高频法律法规并建设基于方案 B 脱敏留痕的「项目记录 · 配方检测 · 检测历史」功能

## Why
1. **法规覆盖度扩展需求**：目前法规库已收录 5 部基础法规（`BSBL`、`CN_ROHS`、`EU_ROHS`、`EU_REACH_SVHC`、`EU_REACH_ANNEX_XVII`），尚缺乏德国 GS 认证多环芳烃标准（`AfPS GS 2019:01 PAK`）、欧盟持久性有机污染物（`EU POPs`）、美国联邦及加州高频合规清单（`TSCA PBT` / `Prop 65`）、中国涂料/胶粘剂/油墨有害物质强制国标、纺织供应链 `ZDHC MRSL v3.1` 与电子供应链 `HSF-001` 等高频日常合规依据。
2. **用户数据与项目检测闭环需求**：桌面端顶栏已预留「项目记录」页签且底层 SQLite 已有 `projects` 与 `evaluation_results` 两张表，但尚未打通界面操作与工作流闭环，导致无法按「客户项目 → 配方/型号」管理历次检测记录、无法在法规库更新后回溯对比同一配方型号前后多次的合规演变结果。

## What Changes
- **项目与检测历史（用户数据，严守方案 B 脱敏留痕口径）**：
  - 在 L1 (`infra/db/repo.rs`) 补全项目级联删除（事务清理关联历史）、单条检测历史删除与按项目聚合配方/型号摘要；**保持严格 5 表结构不变，不新建原始配方原料表**。
  - 在 L3 (`domain/project_service.rs`) 新增脱敏快照构造与历史差异比对原语：将 `ComplianceReport` 脱敏剥离一切原始浓度输入/实测值（`content_raw`、`unit`、`input_display`、`converted_ppm_display` 及含实测数字的文案），仅留存总体判定、所选法规及版本、命中受控项结论、限值依据与非敏感物质识别信息。
  - 在 L4 (`lib.rs`, `ProjectRecordsView.tsx`, `CasCheckView.tsx`, `ComplianceReportView.tsx`, `services/projects.ts`) 激活「项目记录」工作区（项目管理、项目下型号/配方汇总、检测历史时间线、任意两次历史结论对比、以及带着项目+型号+上次所选法规一键跳转到 CAS 检测台），并支持在检测前后将结论脱敏归档到项目历史。
  - **严格数据隔离**：在线更新/批量导入法规库包时仅更新法规与词库表，100% 保护本地 `projects` 与 `evaluation_results` 用户数据不被覆盖或清空。
- **6 大高频法律法规扩展（纯 L1 数据层）**：
  - 通过 Swarm `reg-researcher` 与 `reg-packer` 完成 `AfPS GS 2019:01 PAK`、`EU POPs ((EU) 2019/1021)`、`US TSCA Section 6(h) PBT` & `US CA Prop 65`、`中国强制有害物质国标系列 (GB 30981 / GB 33372 / GB 38507)`、`ZDHC MRSL v3.1` 与 `HSF-001` 调研并产出标准 JSON 法规包，统一纳入 `schemas/regulations/`、`schemas/catalogs/iecsc_cas_catalog.tsv`、`schemas/manifest.json` 及 `output/compliance.db`。
  - L2 核心引擎（`core/`）**零业务硬编码、零修改**。

## Impact
- **Affected specs**: `sqlite-storage`, `navigation-shell`, `cas-input-validation`, `regulation-library`
- **Affected L1**: `schemas/regulations/*.json`, `schemas/catalogs/iecsc_cas_catalog.tsv`, `schemas/manifest.json`, `src-tauri/src/infra/db/repo.rs`
- **Affected L3/L4**: `src-tauri/src/domain/mod.rs`, `src-tauri/src/domain/project_service.rs`, `src-tauri/src/lib.rs`, `src/App.tsx`, `src/components/CasCheckView.tsx`, `src/components/ComplianceReportView.tsx`, `src/components/ProjectRecordsView.tsx`, `src/services/projects.ts`, `src/styles/tokens.css`
- **Zero-Touch L2**: `src-tauri/src/core/` 完全不改；`schema.sql` 5 表结构不增删表。
