# Change: 为检测报告与 CAS 录入增加三层中文名称解析（离线 IECSC 词典 + 跨法规反查 + 联网缓存/手工补录）

## Why
当前基础核查报告仅在 CAS 命中当前勾选法规规则时才显示该法规内的 `substance_name`，导致大量工业常见未受控原料（如水 `7732-18-5`、轻芳烃溶剂石脑油 `64742-95-6`、1-丁氧基-2-丙醇 `5131-66-8` 等）在报告中显示为空白 `—`，用户难以直观核对物质身份与误录校验。

## What Changes
- **L1 离线 IECSC 词库资产与伴生字典库**：
  - 将公开 MIT 授权的中国现有化学物质名录（IECSC，截至 2026-08-04 共 38,517 条去重 CAS 中英文记录）沉淀至 `schemas/catalogs/iecsc_cas_catalog.tsv`；
  - 新增伴生字典库 `cas_catalog.db`（与 `compliance.db` 五表核心结构物理隔离），支持毫秒级主键查找并持久缓存联网补查及用户手工补充的中英文别名。
- **L2 / L3 三层优先名称注入 (`core::report`, `infra::db::catalog`, `lib.rs`)**：
  - 按「用户手工修订 (`MANUAL`) → 全法规库已收录中文名 / 离线 `IECSC` 标准词典 → 联网缓存 (`WIKIDATA` / `PUBCHEM`)」优先级将 `substance_name_zh`、`substance_name_en`、`substance_name_source` 通过 IoC 注入 `evaluate_compliance_report_with_catalog`；
  - 暴露 `resolve_cas_names` 与 `save_cas_catalog_entry` Tauri 命令（仅存字典映射，不持久化用户配方用量与核查批次）。
- **L4 报告属性列与录表实时回显 (`ComplianceReportView.tsx`, `CasCheckView.tsx`, `cas.ts`, `report.ts`)**：
  - 报告「按法规查看」与「按物质汇总」视图中为每条 CAS 展示固定 **中文名称**（附英文对照）；
  - 对极少数词库未收录的生僻 CAS，行内提供「联网查名称」（查询 Wikidata 中文 + PubChem 英文并回写缓存）与「补充中文名」轻量补录；
  - CAS 录入检测行同步实时带出物质中文名供用户即时核对。

## Impact
- L1：`schemas/catalogs/iecsc_cas_catalog.tsv`、`output/cas_catalog.db`。
- L2：`src-tauri/src/core/report.rs`（新增 pure IoC `CasNameMetadata` 与 `evaluate_compliance_report_with_catalog` 兼容接口）。
- L3：`src-tauri/src/infra/db/catalog.rs`、`src-tauri/src/infra/db/mod.rs`、`src-tauri/src/lib.rs`。
- L4：`src/services/cas.ts`、`src/services/report.ts`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/styles/tokens.css`。
