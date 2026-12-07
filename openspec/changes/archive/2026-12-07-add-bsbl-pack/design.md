# Design: BSBL v8.0 数据清洗流水线与 L1 法规包三元分账设计

## 1. 三元分账（Engine / Schema / Fixture）
- **Engine (`L2`, Zero-Touch)**：`src-tauri/src/core/`、`src-tauri/src/domain/regulation_pack.rs`、`src-tauri/src/infra/`、`src/` 均**不做任何源码修改**。既有引擎已支持多情景规则保留（`rule_key = code:group:cas:mode:scope`）、`BLACKLIST`、`CONDITIONAL`、中文词库回落解析及 `GLOBAL` / 多行业标签逗号分词。
- **Schema (`L1`, Pluggable Assets)**：`schemas/regulations/bsbl.json`（严格符合 `schemas/regulation-pack.schema.json`）、`schemas/catalogs/iecsc_cas_catalog.tsv`、`output/compliance.db`、`output/cas_catalog.db`、`output/schemas/`。
- **Fixture & Audit (`docs/` & `tests/`)**：`docs/bsbl_cleaning_report.json` 记录完整清洗决策账本，`src-tauri/tests/regulation_pack_tests.rs` 验证真实导入与行为。

## 2. 六大问题原子清洗设计（对应 `[ISSUE-01]..[ISSUE-06]`）

### 2.1 `[ISSUE-01]` CAS 合法性校验位修复与非 CAS 剥离
- 对源表 `标准CAS号`（必要时回溯 `源CAS号` 与 `BSBL-物质限制清单-2026-08-27.db`）执行正则 `^[1-9]\d{1,6}-\d{2}-\d$` + 标准 CAS 校验位算术检查：
  - **Excel 错期 CAS 修复**：例如行 141 `溶剂黄2`（`1960/11/7` / `1960-11-7`）核实修复为 `60-11-7`；扫描全表排查所有形似 `19xx/xx/xx`、`20xx/xx/xx` 的错期字符并核验修复。
  - **括号注释剥离**：从 `111-41-1 (AEEA母体)`、`60-00-4 (EDTA)`、`95-70-5 (母体) / 615-50-9 (硫酸盐)` 提取纯 CAS，括号注释文本保留至 `scope`（如 `来源标注: AEEA母体`）。
  - **非单一 CAS 剥离**：`EC 466-490-7`（行 186 活性棕51 EC 号）或 `致癌染料大类管控` 等无法解析出合法 CAS 的纯大类/EC 条目，绝不强行伪造 CAS 或使用 `METRIC:`，而是剥离出 `rules` 并统一登记进 `regulation.profile.controlled_objects` 与 `docs/bsbl_cleaning_report.json` 中供合规提示与复核。

### 2.2 `[ISSUE-02]` 复合 CAS 单元格拆分
- 凡含 `/`、`;`、`；` 等分隔符的多 CAS 单元格（约 323 行），拆分为逐个单 CAS 规则条目，各自通过 CAS 校验位，完整继承原条目的中文/英文名称、限值、测试方法与适用范围。

### 2.3 `[ISSUE-03]` Annex I 分页撕裂重建与限值继承（User Ruling A1）
- 剥离 Annex I 中 16 个分页标题前缀（如 `(1)`、`（6）`、`（续）`、`开始`），按物质化学分类与对应 `BSBL 主清单` 类别建立映射表，将全部 Annex I 物质归入 **35 个整洁化学类别分组（`GRP_BSBL_*`）**，不再遗留任何破碎分页类名。
- 针对 Annex I 全空限值/范围字段，按精确优先级回溯继承主清单限值与管控信息：
  1. 同 CAS 在主清单已有对应明确规则 → 继承该父级管控限值、测试方法与适用条件（若主清单存在多种适用情景，同样清晰标记）；
  2. Annex I 独有细分物质（主清单无直接 CAS，约 755 个）→ 根据所属化学分组对应主清单的组限值条目（如 `APEOs` 组 `100 ppm`、`芳香胺` 组 `150 ppm`、`全链长氯化石蜡` / `卤代联苯` / `PFAS` / `着色剂` / `阻燃剂` 等对应组规定限值或管控声明）继承限值，并在 `scope` 注明 `[Annex I 展开成员 · 继承所属组限值]`；对组内确无单一统一数字限值的细分组，结合 BSBL 文本明确归为条件/组管控说明。

### 2.4 `[ISSUE-04]` 限值、单位与相对引用归一化
- **单位统一**：`mg/kg` → `ppm`（1:1）；`μg/kg` → `ppm`（数值 `÷ 1000`，如 `250 μg/kg → 0.25`，`5.0 μg/kg → 0.005`，浮点精度洁净舍入至小数点后合理有效位避免 `0.25000000000000006`）；内嵌单位字符串（`"1.0 mg/kg"`、`"1000 mg/kg"`）解析提取数值与标准单位 `ppm`。
- **星号与文字引用处理**：剔除限值数字后的 `*` 号并将脚注信息转入 `scope`；`同上`、`同上；最迟2027-07-01符合`、`适用组限值`、`适用PAHs组限值100 mg/kg` 与紧跟父项组限值的子成员 `—` 行（如 `邻苯基苯酚` 继承 `5000 ppm`、`物质组` 标题行对应下方子限值），按同组邻近有效父/子规则展开明确 `limit_value`（`ppm`），并将生效日期等时限条件保留在 `scope`。

### 2.5 `[ISSUE-05]` 同 CAS 多情景保留与键值碰撞消除（User Ruling B1）
- 尊重 `regulation_pack.rs` 的唯一键契约 `rule_key = code:group_code:cas_no:rule_mode:scope`：
  - 凡因不同材质（如 `Textiles` vs `Polymer parts` vs `Leather`）、不同使用场景（如染料限值 vs 通用基质限值、游离态 `500 ppm` vs 芳香胺组 `150 ppm`、单体 `10 ppm` vs 缩合产物 `100 ppm`）导致语义不同的规则，**全部保留**并在 `scope` 中结构化显式区分情景来源；
  - 对主清单与 Annex I 展开后语义及 `(group_code, cas_no, rule_mode, scope, limit_value)` 完全重复的条目执行幂等去重；若同一 `(group_code, cas_no, rule_mode, scope)` 仅因源行限值或测试方法不同而碰撞，自动将情景/物质衍生来源标签附加至 `scope`，确保零 `duplicate rule key` 错误且信息零丢失。

### 2.6 `[ISSUE-06]` 规则模式与元信息映射（User Ruling C1 + D）
- **`BLACKLIST`**：带明确限值（`ppm`）的 `Usage ban`（含 `Usage restriction` 明确上限条款）条目。
- **`CONDITIONAL`**：全部 `Monitoring`（监控类，含如 `1000 ppm` 监控阈值，使 `<= 1000 ppm` 触发 `限用条件 ReviewRequired`、`> 1000 ppm` 触发 `超标 Fail`）以及任何无消费品数字安全限值/纯管理受限条目（注：鉴于当前引擎将 `limit_value = null` 按 `0 ppm` 拦截，需在清洗时核查 `CONDITIONAL` 条目自身限值，确保 `Monitoring` 带其标称监控数值 `limit_value`，严禁丢失既有限值；若确实存在纯无数值仅工艺禁用类条目则明确保留 `limit_value: null` 并在 `scope` 说明零容忍/工艺限制）。
- **元信息**：`country_region = "GLOBAL"`、`industry = "通用,纺织皮革,高分子材料,化学助剂"`、`version = "v8.0 (2026-08-27)"`。
