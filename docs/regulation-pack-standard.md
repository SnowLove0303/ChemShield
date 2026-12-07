# 通用法律法规数据包接入标杆规范

> **定位**：所有后续新增法律法规（如 `REACH_SVHC`、`REACH_ANNEX_XVII`、`GB_33372`、`BSBL`、`AFPS_PAK`、`GB_9685` 等）均须遵循本标杆格式写入 `schemas/regulations/<code_lower>.json`，通过通用导入器直接入库，**严禁为新增具体法规修改 L2/L3 Rust 核心源码**。

---

## 一、目录与契约位置

- **通用 JSON Schema**：[regulation-pack.schema.json](file:///F:/项目/通用级法律法规系统/schemas/regulation-pack.schema.json)
- **标杆数据包示例**：
  - 欧盟 RoHS 2.0：[eu_rohs.json](file:///F:/项目/通用级法律法规系统/schemas/regulations/eu_rohs.json)
  - 中国 RoHS：[cn_rohs.json](file:///F:/项目/通用级法律法规系统/schemas/regulations/cn_rohs.json)
- **导入入口（CLI / 内部 API）**：
  - 库接口：`universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_file`
  - 命令行：`cargo run --bin import_packs -- <sqlite_db_path> <pack_json>...`

---

## 二、数据包结构编写规范

1. **`regulation`（法规主信息）**
   - `code`：全库唯一法规代码（如 `EU_ROHS`、`CN_ROHS`、`CN_GB_33372_2020`）。
   - `country_region` / `industry`：单值或逗号分隔标签（如 `电子电器`、`胶粘剂`、`涂料`），用于多国 × 多行业精准令牌过滤。
   - `version`：只写纯净标准号/指令号与关键修订版次（如 `2011/65/EU & (EU) 2015/863`、`GB/T 26572-2011 第1号修改单 / GB 26572-2025`）。
   - `profile` *(可选标准法规说明结构)*：包含身份补充（`authority`、`status`、`effective_date`、`source_ref`）与合规说明五要素（`applicable_scenarios` 适用情形、`controlled_objects` 管控对象与范围、`core_requirements` 核心判定基准、`exemption_rules` 豁免与例外机制、`calculation_method` 核算与检测口径）。
2. **`groups`（组别 / 单质定义）**
   - 按“报告需要汇总声明不含哪些物质组别/单质”的粒度建组。
   - 跨法规可共享同一 `code`（例如 `EU_ROHS` 与 `CN_ROHS` 共用 `ELM_PB`、`GRP_PBB` 等 10 个组别），导入器按 `code` 幂等合并。
   - `kind`：`GROUP` 表示多化合物家族（如 `PBBs`、`PBDEs`、`邻苯类`）；`ELEMENT` 表示元素家族或单一物质项（如 `Pb`、`DEHP`）。
3. **`rules`（子物质 / 指标规则展开）**
   - 若组别包含子物质（如重金属盐、PBB/PBDE 同系物与商业混剂），必须逐条展开为独立 `rule` 并通过 `group_code` 关联到对应组别。
   - `cas_no`：**必须通过标准 CAS 校验位校验**；非 CAS 聚合指标（如 VOC `g/L`）须显式以 `METRIC:` 前缀声明（如 `METRIC:VOC`）。
   - `rule_mode`：
     - `BLACKLIST`：禁用（`limit_value: null`）或单项浓度限值；
     - `GROUP_SUM`：同 `group_code` 下命中物质的加和限值（如 `PBBs` / `PBDEs` 总和 ≤ `1000 ppm`）；
     - `WHITELIST`：正面清单（如食品接触允许清单）；
     - `CONDITIONAL`：特定用途或材质条件限制（需弹窗提示工程师结合 `scope` 确认）。
   - `limit_unit`：缺省默认 `"ppm"`，VOC 国标等填 `"g/L"` 或 `"pct"`。
   - `scope`：记录均质材料基准、元素折算口径、豁免条款或细分适用条件。

---

## 三、RoHS 标杆数据包校验口径说明

- **欧盟 RoHS（`EU_ROHS`）**：依据 `2011/65/EU` 及其修订指令 `(EU) 2015/863`（10 项；MCCPs 与 TBBP-A 提案已于 2024-12-10 撤销），镉 ≤ `100 ppm`（0.01%），其余 9 项 ≤ `1000 ppm`（0.1%），均以均质材料计；Annex III/IV 豁免（含 `(EU) 2025/1802`、`2025/2363`、`2025/2364` 于 2026-07-01 适用与 2027 到期条款）已注记于对应规则 `scope`。
- **中国 RoHS（`CN_ROHS`）**：依据 `GB/T 26572-2011《第 1 号修改单》`（2026-01-01 实施，扩至 10 项）、强制性国标 `GB 26572-2025`（2027-08-01 实施）及 2026 年第 11 号公告新版 33 类《达标管理目录》与 56 项《例外清单》。
- **子物质覆盖**：共计 **10 大受控组别、109 个去重 CAS（111 条规则，其中铬酸铅 `7758-97-6` 同时关联 `ELM_PB` 与 `ELM_CR6`）**；在重金属按元素总量（IEC 62321 / GB/T 39560）判定下，若工程配方引入未列入本表的其他含 Pb/Hg/Cd/Cr(VI) 盐类，仍受均质材料元素限值约束，需在后续 L2 规则中配合确认门禁提醒。
