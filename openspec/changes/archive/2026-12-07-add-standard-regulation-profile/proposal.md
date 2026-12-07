# Change: Standardize Regulation Profile Schema, Persistence, and Detail Overview UI

## Why
当前第二页「完整管控清单」顶部的说明卡片仅展示法规中文名称与一行混杂版本号、实施日期和豁免备注的 `version` 文本，既不利于业务人员快速判断“何时触发适用、管什么产品、怎么判合规、如何折算与查豁免”，也缺少统一的数据结构沉淀。本次将法规说明沉淀为跨国家/跨行业通用的 **「身份抬头 + 合规说明五要素」** 标准结构，打通 JSON Schema、SQLite 持久化、RoHS 标杆数据包与第二页说明卡片展示。

## What Changes
- **L1 通用数据包标准（`schemas/regulation-pack.schema.json`、`docs/regulation-pack-standard.md`）**：
  - 在 `regulation` 下新增可选标准结构 `profile`（`authority`、`status`、`effective_date`、`source_ref` 与五要素 `applicable_scenarios`、`controlled_objects`、`core_requirements`、`exemption_rules`、`calculation_method`），兼容缺省简化包并严格限制未知键（`additionalProperties: false`）。
  - 梳理规范 `schemas/regulations/eu_rohs.json` 与 `cn_rohs.json`：提纯 `version` 为纯净标准号，按标准结构补全双标杆法规的完整 `profile` 说明，并重导更新 `output/compliance.db`。
- **L1 数据库存储与兼容（`schema.sql`、`infra/db/mod.rs`、`repo.rs`、`regulation_pack.rs`）**：
  - 在 `regulations` 表新增 `profile_json TEXT`（含旧库幂等加列迁移），`RegulationRecord` / `RegulationSummaryRecord` 支持持久化与回读 `RegulationProfile`；不改动任何业务规则判定核心（L2 Core `git diff == 0`）。
- **L4 第二页标准化说明区（`RegulationDetailView.tsx`、`services/regulations.ts`、`tokens.css`）**：
  - 顶部说明卡片升级为「主行（名称 + 状态 + `收起/展开说明`开关）+ 副行（英文全称 · 标准号 · 主管机构 · 实施节点 · 文号）+ 通栏`适用情形` + `2×2`其余四要素」，并在无 `profile` 数据时优雅降级不留空框。

## Impact
- Affected specs: `regulation-pack-standard`、`sqlite-storage`、`regulation-library`
- Affected code/data: `schemas/regulation-pack.schema.json`、`schemas/regulations/eu_rohs.json`、`schemas/regulations/cn_rohs.json`、`docs/regulation-pack-standard.md`、`src-tauri/src/infra/db/schema.sql`、`src-tauri/src/infra/db/mod.rs`、`src-tauri/src/infra/db/repo.rs`、`src-tauri/src/domain/regulation_pack.rs`、`src-tauri/tests/db_schema_tests.rs`、`src-tauri/tests/regulation_pack_tests.rs`、`src/services/regulations.ts`、`src/components/RegulationDetailView.tsx`、`src/styles/tokens.css`
