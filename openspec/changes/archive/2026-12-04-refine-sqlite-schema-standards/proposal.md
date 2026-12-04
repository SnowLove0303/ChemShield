# Change: 校准 5 表 SQLite 字段标准性并用多国多行业样本试装验证

## Why
用真实法规数据结构（`EU_ROHS`、`REACH_ANNEX_XVII`、`AFPS_PAK`、`BSBL` 及水性 VOC `g/L` 限值）对照初版 5 表结构试装后，发现 3 处结构性短板：
1. `regulation_rules` 缺乏 `substance_name`，仅输入 CAS 时命中报告无法显示物质名称；
2. `limit_ppm` 写死了单位为 `ppm`，无法承接 `g/L` 等非 `ppm` 限值（如涂料/胶粘剂 VOC 国标）；
3. `rule_mode` 缺乏 `CONDITIONAL`（条件限制），无法区分“绝对零添加禁用”与“特定用途限制”；且 `regulations.industry` 需支持多行业逗号标签精准匹配。

## What Changes
- 更新 [database-schema.md](../../../docs/database-schema.md) 与 `src-tauri/src/infra/db/schema.sql`：
  - `regulation_rules` 增加 `substance_name TEXT`（可空），将 `limit_ppm` 标准化为 `limit_value REAL` + `limit_unit TEXT NOT NULL DEFAULT 'ppm'`，`rule_mode` 增加 `CONDITIONAL`。
- 更新 `src-tauri/src/infra/db/repo.rs`：
  - 对齐新字段结构，并将 `query_regulations` 升级为通用逗号分隔标签精准匹配（零硬编码通配词）。
- 在测试集 `src-tauri/tests/db_schema_tests.rs` 中新增多国 × 多行业真实法规样本试装测试（含 `EU_ROHS`、`REACH_ANNEX_XVII`、`AFPS_PAK`、`BSBL` 与 `GB 33372` 样例数据，仅存于测试夹具，源码零业务字面量）。
