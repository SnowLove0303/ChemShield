# Design: 数据库字段标准化修订与样本试装设计

## 1. 架构分层定位（L0–L4）
- **L1 持久化层（`src-tauri/src/infra/db/`）**：承载标准化后的 5 表 DDL 与通用令牌过滤查询，不引入任何业务行业名或法规字面量。
- **L1 测试夹具（`src-tauri/tests/db_schema_tests.rs`）**：仅在集成测试中注入多国多行业代表性样本数据，检验字段表达力与约束边界。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L1 Generic Persistence)**：通用逗号标签令牌匹配 SQL（`instr(',' || col || ',', ',' || ? || ',') > 0`）、通用 `limit_value` + `limit_unit` 存储与 `CHECK` 约束。
- **Pluggable Schema (L1 Data)**：所有法规元数据、物质名、单位（`ppm` / `g/L` / `%`）与 `CONDITIONAL` 条目说明完全由外部数据行注入。
- **Sample Fixtures**：测试夹具覆盖 4 类不同规则机制（单项黑名单、条件限制、多级单项+加和、非 `ppm` 单位）。
- **Class 归属**：此次升级属于 L1 通用持久层结构抽象（去除 `ppm` 单一单位绑定与单标签假设），源码中严禁出现特定国家/行业/法规硬编码。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`substance_name`、`limit_value`、`limit_unit`、`CONDITIONAL` 与逗号令牌匹配均是通用法规模型属性，剥离任何具体法规（如 RoHS/GB 33372）后仍成立。
2. **不可外部化理由**：SQLite 表列定义、参数化查询 SQL 与 Rust 强类型结构体字段属于编译期与存储契约边界，必须修改 L1 源码定义。
3. **通用不变量声明**：保持 exact 5 张表不变；`rule_mode` 限定 4 枚举；`limit_unit` 默认 `'ppm'` 且非空；令牌匹配避免子串误伤（如 `'涂料'` 不误匹配 `'工业涂料'`）。
4. **>= 2 正交场景验证**：
   - **正例**：多行业标签 `'电子电气,鞋服纺织'` 在查询 `'鞋服纺织'` 时命中；单物质规则带 `substance_name` 与 `ppm` 正常回读。
   - **异构例**：同法规下同 CAS 多级 `scope`（单项 `BLACKLIST` + 总和 `GROUP_SUM`）、`CONDITIONAL` 条目限制及 `g/L` 单位规则同库并存，查询零串台。
   - **边界/反例**：查询 `'工业'` 不得子串误命中 `'工业涂料'`；插入非法 `rule_mode` 被 SQLite `CHECK` 拒绝。

## 4. 双清单声明
- **拟变范围清单**：
  - `[Docs]` `docs/database-schema.md`
  - `[L1]` `src-tauri/src/infra/db/schema.sql`、`src-tauri/src/infra/db/repo.rs`
  - `[Tests]` `src-tauri/tests/db_schema_tests.rs`
- **保持现状承诺清单**：
  - 5 张核心表数量与 `projects` / `evaluation_results` 不落配方明细原则不变；
  - `frontend/index.html`、`src-tauri/tauri.conf.json` 与 `src-tauri/src/lib.rs` 空白窗口壳保持不变。
