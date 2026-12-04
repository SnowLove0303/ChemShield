# Change: Add Database-Maintained Regulation `updated_at`, Refine RoHS Industry Tag, and Build Full Control Inventory Detail Page

## Why
1. 法规库列表横条需要展示每部法规的**更新时间**（即法律法规数据添加与修改的最后时间），并需要在 SQLite `regulations` 表结构层持久化存储与持续自动维护。
2. 现有 `eu_rohs.json` 与 `cn_rohs.json` 数据包中 `industry` 填为 `"电子电气,涂料,胶粘剂,通用"`，不符合该两部指令仅面向 **电子电器** 行业（EEE / 电器电子产品）的精准定位，需收敛为单一标签 `"电子电器"` 并刷新已入库数据。
3. 列表页点击法规横条此前仅高亮停留，现需打通进入**第二页独立页面**：展示当前法规完整抬头、返回导航与全量受控物质管控清单，并支持组别/模式/关键词快速定位。

## What Changes
- **L1 数据库结构迁移与持续时间戳维护（`schema.sql`、`infra/db/mod.rs`、`repo.rs`）**：
  - 在 `regulations` 表新增 `updated_at TEXT NOT NULL` 字段，并在 `init_schema` 中为已有旧库提供幂等 `ALTER TABLE` + 历史空值回填迁移。
  - 在 `upsert_regulation` / `upsert_regulation_by_code` 写入与更新 SQL 中实时写入当前本地时间戳，并在 `regulation_rules` 上建立 `AFTER INSERT / UPDATE / DELETE` 触发器，确保法规主数据或任一条目增删改时均自动持续刷新 `regulations.updated_at`。
  - `RegulationSummaryRecord` 返回 `updated_at`；新增 `RegulationRuleDetailRecord`、`RegulationDetailResult` 与 `query_regulation_detail`（联表 `substance_groups` 支持组别、管控模式与转义关键词过滤）。
- **L1 标杆数据包与本地库数据修正（`schemas/regulations/eu_rohs.json`、`cn_rohs.json`、`output/compliance.db`）**：
  - 将 `EU_ROHS` 与 `CN_ROHS` 的 `industry` 统一调整为 `"电子电器"`，更新标杆测试断言，并通过官方 `import_packs` 工具重导刷新 `output/compliance.db`。
- **L4 桌面 IPC 与独立第二页 UI（`lib.rs`、`services/regulations.ts`、`RegulationLibraryView.tsx`、`RegulationDetailView.tsx`、`tokens.css`）**：
  - 第一页横条新增「更新时间」列（展示日期 `YYYY-MM-DD`，悬停显示完整时间），点击任意横条直接切换进入第二页独立管控清单页。
  - 后端暴露 `get_regulation_detail` 命令；第二页顶部提供 `← 返回法规库` 按钮与完整法规抬头（名称、标准编号/版本、国家、行业、更新时间、管控大类数、总条目），下方提供组别筛选、管控模式筛选、CAS/物质搜索与全量清单表（序号、管控组别、CAS 号、物质名称、管控模式、限值/单位、适用范围/豁免说明）。

## Impact
- Affected specs: `sqlite-storage`、`regulation-library`、`regulation-pack-standard`
- Affected code/data: `src-tauri/src/infra/db/schema.sql`、`src-tauri/src/infra/db/mod.rs`、`src-tauri/src/infra/db/repo.rs`、`src-tauri/src/lib.rs`、`src-tauri/tests/db_schema_tests.rs`、`src-tauri/tests/regulation_pack_tests.rs`、`schemas/regulations/eu_rohs.json`、`schemas/regulations/cn_rohs.json`、`src/services/regulations.ts`、`src/components/RegulationLibraryView.tsx`、`src/components/RegulationDetailView.tsx`、`src/styles/tokens.css`
