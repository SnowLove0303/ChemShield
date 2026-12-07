# Change: 扩充离线常见中文别名库并在输入表与合规报告中轻量展示（方案 A）

## Why
IECSC 官方名录主字段普遍采用 IUPAC 系统学名（例如 `108-01-0` 为 `2-(二甲氨基)乙醇`、`111-76-2` 为 `2-丁氧基乙醇`、`5131-66-8` 为 `1-丁氧基-2-丙醇`、`102-71-6` 为 `2,2',2''-三羟基三乙胺`），与一线涂料/化学品研发工程师日常使用的工业常见名（`N,N-二甲基乙醇胺 / 二甲基乙醇胺`、`乙二醇单丁醚 / 丁基溶纤剂`、`丙二醇单丁基醚`、`三乙醇胺`、`NMP` 等）存在明显认知隔阂；且目前仅检测报告内支持悬停改名/补录，CAS 输入表尚不能直接调整习惯称呼。

## What Changes
- **L1 离线常见中文名/工业俗称合集与构建剧本 (`scripts/build_cas_catalog.py`, `schemas/catalogs/iecsc_cas_catalog.tsv`, `output/cas_catalog.db`)**：
  - 全量吸纳公开 MIT 授权 IECSC 原始数据集中的 **6,132** 条中文同义别名（`synonym_cn`），并与公开 CC0 结构化化学知识源（Wikidata `wdt:P231` 简体中文标签与别名）交叉对齐合并、简体化归一、去重过滤，在 4 列 TSV（`cas_no\tname_zh\tname_en\taliases_zh`，以 `；` 分隔且零冲突）中同时沉淀权威标准中文名、英文名与工业常见别名；
  - 针对 IECSC 未收录但具备可靠公开简体中文名的 CAS 补充以 `WIKIDATA` 为来源记录，绝不覆盖现有 `IECSC` 主标准中文名，亦不覆盖已有 `MANUAL` 人工修订条目。
- **L2 纯结构体扩展与零硬编码别名去重 (`src-tauri/src/core/report.rs`)**：
  - `CasNameMetadata`、`ReportInputRowSummary`、`ComplianceCheckItem` 统一增加可选 `aliases_zh` / `substance_aliases_zh` 字段；
  - 所有通用名称展示辅助保持零字面量、零启发式规则，统一按当前主显示 `name_zh` 自动剔除完全重复项。
- **L3 伴生字典库无损迁移与别名回填 (`src-tauri/src/infra/db/catalog.rs`, `src-tauri/src/lib.rs`)**：
  - `cas_catalog` 表通过幂等 `PRAGMA table_info` + `ALTER TABLE` 迁移增加 `aliases_zh TEXT` 列（兼容已有 38,517 条旧库自动补全别名，`compliance.db` 五表核心结构保持不变）；
  - `upsert_catalog_entry` 在用户保存 `MANUAL` 名称时保留既有的 `aliases_zh` 以便悬停对照与随时切回。
- **L4 共享 `SubstanceNameCell` 组件与方案 A 轻量双层展示 (`src/components/SubstanceNameCell.tsx`, `CasCheckView.tsx`, `ComplianceReportView.tsx`, `src/services/cas.ts`, `src/services/report.ts`, `src/styles/tokens.css`)**：
  - 抽取统一前端组件 `SubstanceNameCell` 避免输入表与报告页逻辑重复；
  - 采用 **方案 A**：有独立别名时，主行展示标准中文名，下方附加单行浅色紧凑提示（`常用名：别名1 / 别名2`，最多展示 2 个高频别名并截断不撑高行距），悬停 `title` 展示完整别名列表、英文名与来源；无额外别名时保持干净单行，不渲染占位提示；
  - 在 `CasCheckView` 的「中文名称」列与 `ComplianceReportView` 中均支持悬停 `改名` / `补充中文名`（`MANUAL` 写入并同步刷新当前输入行与报告视图）。

## Impact
- L1：`scripts/build_cas_catalog.py`、`schemas/catalogs/iecsc_cas_catalog.tsv`、`output/cas_catalog.db`
- L2：`src-tauri/src/core/report.rs`
- L3：`src-tauri/src/infra/db/catalog.rs`、`src-tauri/src/lib.rs`
- L4：`src/components/SubstanceNameCell.tsx`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/services/cas.ts`、`src/services/report.ts`、`src/styles/tokens.css`
