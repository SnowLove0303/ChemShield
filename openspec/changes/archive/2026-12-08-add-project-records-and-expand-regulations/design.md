# Technical Design: 项目记录（方案 B 脱敏留痕）与 6 大法律法规体系扩展

## 1. 三元分账表 (Ternary Separation Ledger · Axiom 84)

| 分类 | 归属层级 | 模块/资产职责 | 约束与隔离说明 |
| :--- | :--- | :--- | :--- |
| **Engine Primitives (机制)** | **L2 Core** (`src-tauri/src/core/`) | 既有 `cas.rs`（CAS 校验位与区间换算）与 `report.rs`（4 模式评估与同组加和） | **本变更零修改**（`git diff == 0`）；6 部新法规 100% 复用现有 `%` / `ppm` / `mg/kg`、`BLACKLIST`、`GROUP_SUM`、`CONDITIONAL` 与 `ELEMENT`/`GROUP` 机制。 |
| **L1 Drivers & Pluggable Schema** | **L1 资产与持久化** (`infra/db/repo.rs`, `schemas/regulations/*.json`, `manifest.json`) | 1) 新增项目事务级联删除、历史单条删除、型号维度聚合查询；<br>2) 新增 6 大系列 L1 法规包与自然汉语说明、补充 `iecsc_cas_catalog.tsv` 中文译名并重建 `manifest.json`。 | 严守 5 表架构不动；法规规则/限值/分组均在 L1 JSON，零硬编码进源码。 |
| **Application Workflows & ACL** | **L3 Domain** (`domain/project_service.rs`) | 定义**方案 B 脱敏快照器**（`sanitize_report_snapshot`）及**两次历史结论对比器**（`diff_evaluation_snapshots`）：剥离输入浓度与实测数字文案，保留结论/组别/法规版本差异。 | L3 负责业务语义与脱敏规范化；外部更新 `sync.rs` 与 `import_regulation_pack` 严禁触碰 `projects` / `evaluation_results`。 |
| **Thin Desktop Shell** | **L4 Presentation** (`lib.rs`, `src/components/*`) | 1) Tauri 命令暴露项目/历史 CRUD 与快照归档；<br>2) `ProjectRecordsView`（项目管理、型号卡片、历史时间线、双版本对比、快捷重测跳转）；<br>3) `CasCheckView` 与 `ComplianceReportView` 绑定当前项目/型号槽位并一键归档。 | 零业务判定逻辑，遵守 `check-ui-slop.mjs` 少字高清晰原则；`selectedRegIds` 在法规总数 `> 5` 时改为稳定全选（当未显式手动清空过时）与项目偏好延续。 |
| **Sample Fixtures / Docs** | **L0/Test Fixtures** (`src-tauri/tests/`, `docs/*_research.json`) | 各法规正交端到端测试、方案 B 脱敏零浓度持久化审计断言、以及热更新前后用户数据留存测试。 | 仅用于调研底稿与自动验收测试。 |

---

## 2. 源码改动通用性四维论证 (Axiom 85 · L2 零改动 + L3/L1 通用化检验)

1. **情境剥离成立性**：L2 `core/` 保持零改动；L3 新增 `project_service.rs` 中的脱敏快照器与版本比对器完全参数化读取 `ComplianceReport` 中的结构化字段（`regulation_code`、`cas_no`、`outcome`、`outcome_label`），不包含任何“BSBL/RoHS/GS/某客户名称”字面量，哪怕替换全新客户行业与任意第三方法规包（如食物接触材料法规）仍零改码正常运行。
2. **不可外部化理由**：方案 B 的“剥离原始配方浓度、防止商业秘密随历史记录泄露”及“法规间相同 CAS+法规编码的前后对比状态机”属于系统级不变量协议逻辑（Mechanism），无法写成静态 JSON 配置。
3. **通用不变量声明**：
   - **脱敏不变量**：写入 `evaluation_results.result_json` 的序列化 JSON 永不包含 `content_raw`、`input_display`、`converted_ppm_display`、`combined_ppm_display` 实测值字符串；
   - **隔离不变量**：法规包导入与 `verify_and_apply_downloaded_payload` 仅读写法规/词库作用域，用户表 `projects` 与 `evaluation_results` 行数、主键、内容保持严格不变；
   - **无端外键安全**：删除项目在单一 SQLite 事务内先删关联 `evaluation_results` 再删 `projects`，防止 `FOREIGN KEY constraint failed`。
4. **$\ge 2$ 正交场景验证**：
   - **正交场景 A（化工/涂料配方迭代合规升级）**：为项目「客户甲-水性工业漆」绑定型号 `WP-101`，第 1 次含超标物质归档为 `FAIL`，第 2 次换料去除超标物归档为 `PASS`；两次快照脱敏后均零浓度字段，且对比器准确识别出“由不符合转符合 / 消除的超标 CAS 与法规项”。
   - **正交场景 B（法规扩展升级后的存量型号重测 + 脱敏保护）**：在引入 `AFPS_GS_PAK` / `EU_POPS` 等新法规并执行更新同步后，存量项目与历史记录 100% 完好留存；对同一型号关联新增法规再测，对比器能正确识别“新增参与比对法规引入的新告警”。

---

## 3. 方案 B 脱敏检测历史结构设计

存入 `evaluation_results.result_json` 的 `SanitizedEvaluationSnapshot`（JSON）：
- `snapshot_version`: `"1.0"`
- `summary`: `ComplianceReportSummary`（总体结论、各项统计计数）
- `regulations`: 每个所选法规的 `{ regulation_id, regulation_code, regulation_name_zh, country_region, industry, version, summary }`
- `items`: 每条核查记录跨法规脱敏条目 `{ row_number, cas_no, substance_name_zh, substance_name_en, material_note, assessment_mode, verdicts: [{ regulation_code, regulation_name_zh, outcome, outcome_label, primary_group_name, primary_rule_mode, limit_display, scope_note, matched_groups: [{ group_name_zh, rule_mode, limit_display, outcome, outcome_label, scope }] }] }`
- `group_warnings`: 脱敏后同组/重号汇总警告 `{ regulation_code, regulation_name_zh, label, cas_list, outcome, outcome_label, message }`（移除具体合并浓度 `combined_ppm_display` 数值）
- **明确不存**：`content_raw`、`unit`、`input_display`、`converted_ppm_display`、含实测数字的 `explanation` 原文，以及独立可编辑原料表。

---

## 4. 拟变清单与保持现状清单（双清单）

### 【拟变范围清单】
- **L1 法规与词库**：`schemas/regulations/*.json`（新增 6 大体系：德国 AfPS GS PAHs、欧盟 POPs、美国 TSCA PBT + 加州 65 提案、中国强制国标 VOC 系列、ZDHC MRSL v3.1、HSF-001）、`schemas/catalogs/iecsc_cas_catalog.tsv`（按需补齐新增物质简体中文名）、`schemas/manifest.json`、`output/compliance.db` & `output/cas_catalog.db`
- **L1 数据库仓储**：`src-tauri/src/infra/db/repo.rs`（增加项目下模型聚合查询、级联删项目、单条删历史、按 ID 查快照）
- **L3 领域服务**：新增 `src-tauri/src/domain/project_service.rs` 并在 `domain/mod.rs` 导出（项目管理、方案 B 快照脱敏、同型号前后两次历史差异比对）
- **L4 接口与界面**：`src-tauri/src/lib.rs`（暴露项目/历史管理 Tauri 命令）、`src/services/projects.ts`、`src/components/ProjectRecordsView.tsx`、`src/App.tsx`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/styles/tokens.css`
- **测试与规格**：`src-tauri/tests/db_schema_tests.rs`、`src-tauri/tests/regulation_pack_tests.rs`、`src-tauri/tests/project_service_tests.rs`、`openspec/changes/add-project-records-and-expand-regulations/`

### 【保持现状承诺清单】
- **`src-tauri/src/core/*`（L2 核心引擎）**：**零修改**（保持纯算法独立性）。
- **`src-tauri/src/infra/db/schema.sql`（5 表架构）**：**零增减表、零改表名**（严格保持 5 张表不膨胀）。
- **既有 5 部已验收法规包**：保持已验收的内容与可读性标准不变；热更新 `sync.rs` 行为不破坏任何用户项目与历史表数据。
- **不实现书面 Word/PDF 导出功能**：按用户指令本次不建设书面报告模板生成与导出。
