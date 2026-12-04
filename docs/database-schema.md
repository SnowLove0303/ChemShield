# 数据库字段设计规格（精简版）

> **设计原则**：
> 1. **一次性配方计算（配方不落盘）**：配方 CAS 明细与含量仅在单次检测时存在于内存中，算完即焚；用户数据层仅留存合规检测结论。
> 2. **多国家 × 多行业适配**：通过国家/地区、行业及细分适用条件三层定位，区分不同国家、不同行业的法规与限值差异。
> 3. **零冗余字段**：仅保留参与业务读写、过滤、计算与报告输出所必需的字段。

---

## 一、用户数据层（2 张表）

### 1. `projects`（项目文件夹表）

作为研发评估的“项目文件夹”，统一归集同一项目下不同型号的一次性合规检测结果，避免项目名称手误重复。

| 字段名 | 类型 | 可空 | 约束 / 索引 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `TEXT` | 否 | `PRIMARY KEY` | 项目唯一标识（UUID） |
| `name` | `TEXT` | 否 | `UNIQUE` | 项目名称（如 `A客户2026水性漆项目`） |
| `customer_name` | `TEXT` | 是 | — | 客户名称（用于报告抬头展示） |

### 2. `evaluation_results`（检测结果留痕表）

用于留存每次配方核查后的最终合规结论快照；**不保存原配方组分列表与各组分含量比例**。

| 字段名 | 类型 | 可空 | 约束 / 索引 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `TEXT` | 否 | `PRIMARY KEY` | 记录唯一标识（UUID） |
| `project_id` | `TEXT` | 否 | `FOREIGN KEY -> projects(id)` / `INDEX` | 所属项目文件夹 ID |
| `model_code` | `TEXT` | 否 | `INDEX` | 产品型号编码（如 `PU-1001`） |
| `country_region` | `TEXT` | 是 | — | 本次评估选定的目标国家/地区 |
| `industry` | `TEXT` | 是 | — | 本次评估选定的目标行业 |
| `result_json` | `TEXT` | 否 | — | 合规结论快照 JSON（含：各法规判定结论、对应法规下不含的组别/单质清单、未验证项与工程师弹窗确认状态） |
| `evaluated_at` | `TEXT` | 否 | `INDEX` | 检测确认时间（ISO-8601） |

---

## 二、法律法规库层（3 张表）

### 3. `regulations`（法律法规主表）

| 字段名 | 类型 | 可空 | 约束 / 索引 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `TEXT` | 否 | `PRIMARY KEY` | 法规记录唯一标识 |
| `code` | `TEXT` | 否 | `UNIQUE` | 法规唯一代码（如 `EU_ROHS`、`CN_GB_33372_2020`） |
| `name_zh` | `TEXT` | 否 | — | 法规中文名称（中文报告依据） |
| `name_en` | `TEXT` | 是 | — | 法规英文名称（英文报告依据） |
| `country_region` | `TEXT` | 否 | `INDEX` | 所属国家/地区（单值或逗号分隔标签，如 `CN`、`EU`、`US`、`DE`、`GLOBAL`） |
| `industry` | `TEXT` | 否 | `INDEX` | 适用行业（单值或逗号分隔标签，如 `通用`、`涂料`、`胶粘剂`、`电子电气,鞋服纺织`） |
| `version` | `TEXT` | 否 | — | 生效版本或修订批次（如 `2026-01 (253项)`） |

### 4. `substance_groups`（常见组别 / 单质表）

用于归类受控物质组别或单质，在合规判定后自动汇总“对应法规下不含哪些常见物质”。

| 字段名 | 类型 | 可空 | 约束 / 索引 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `TEXT` | 否 | `PRIMARY KEY` | 组别记录唯一标识 |
| `code` | `TEXT` | 否 | `UNIQUE` | 组别代码（如 `GRP_PHTHALATES`、`ELM_LEAD`） |
| `name_zh` | `TEXT` | 否 | — | 中文显示名称（如 `邻苯二甲酸酯类`、`铅 (Pb)`） |
| `name_en` | `TEXT` | 是 | — | 英文显示名称 |
| `kind` | `TEXT` | 否 | `CHECK (kind IN ('GROUP', 'ELEMENT'))` | 类型：`GROUP`（组别）或 `ELEMENT`（单质） |

### 5. `regulation_rules`（法规管控规则表）

| 字段名 | 类型 | 可空 | 约束 / 索引 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `TEXT` | 否 | `PRIMARY KEY` | 规则唯一标识 |
| `regulation_id` | `TEXT` | 否 | `FOREIGN KEY -> regulations(id)` | 所属法规 ID |
| `group_id` | `TEXT` | 是 | `FOREIGN KEY -> substance_groups(id)` | 所属组别/单质 ID（全组未命中时用于反向推导不含清单） |
| `cas_no` | `TEXT` | 否 | `INDEX` | 受控或允许物质的 CAS 号 |
| `substance_name` | `TEXT` | 是 | — | 受控/允许物质标准名称（便于仅输 CAS 时弹窗与报告直接显示物质名） |
| `rule_mode` | `TEXT` | 否 | `CHECK (rule_mode IN ('BLACKLIST', 'GROUP_SUM', 'WHITELIST', 'CONDITIONAL'))` | 判定模式：`BLACKLIST`（禁用或单限值）、`GROUP_SUM`（同组加和限值）、`WHITELIST`（正面清单）、`CONDITIONAL`（特定用途/条件限制，需弹窗确认） |
| `limit_value` | `REAL` | 是 | — | 限值数值；`NULL` 表示禁用/不得刻意添加或非数值条件限制 |
| `limit_unit` | `TEXT` | 否 | `DEFAULT 'ppm'` | 限值单位（如 `ppm`、`g/L`、`pct`） |
| `scope` | `TEXT` | 是 | — | 细分适用条件或条目编号（如 `Entry 51: 玩具及儿童护理用品`、`Category 1`）；其余留空 |
