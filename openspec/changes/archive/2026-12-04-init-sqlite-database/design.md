# Design: L1 精简 5 表 SQLite 数据库底座设计

## 1. 架构分层定位（L0–L4）
- **L1（基础设施与持久化层）`src-tauri/src/infra/db/`**：承载 SQLite 连接打开（开启 `PRAGMA foreign_keys = ON`）、幂等迁移建表、以及 5 张表的基础仓储读写。
- **L2（通用领域核心层）**：本变更不向 L2 写入任何数据库依赖或法规字面量，保持 L2 纯净且不反向依赖 L1 轨②（DB）。
- **L4（桌面壳）`src-tauri/src/lib.rs`**：保持空白窗口不变，仅可在应用启动时或后续模块按需持有数据库连接路径；本次不增加任何 UI 页面或说明文本。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L1 Generic I/O + Persistence Mechanism)**：幂等建表迁移器、参数化 SQLite 查询与外键强校验机制。
- **Pluggable Schema (L1 External Data)**：所有法规、组别与规则条目均作为外部数据行通过仓储接口写入 SQLite，源码内零硬编码。
- **Sample Fixtures（仅测试夹具）**：单元测试中构造虚拟正交测试集（国家 A/行业 X vs 国家 B/行业 Y），验证零源码改动即可替换任意法规数据。
- **Class 归属**：Class A/B 法规内容全部留在外部数据与测试夹具；本次施工仅新增 L1 通用存储机制，不触碰 L2 业务规则。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：5 张表及其仓储方法仅操作通用结构字段（`code`、`country_region`、`industry`、`rule_mode`、`limit_ppm`、`scope`），不包含任何特定国家名、特定行业名或具体化学法规字面量。
2. **不可外部化理由**：本地桌面应用的嵌入式持久化表结构、外键约束与参数化 SQL 访问属于基础设施边界，必须在 Rust L1 DB 模块实现。
3. **通用不变量声明**：强制开启 `PRAGMA foreign_keys = ON`；`kind` 仅允许 `GROUP`/`ELEMENT`；`rule_mode` 仅允许 `BLACKLIST`/`GROUP_SUM`/`WHITELIST`；用户层不设任何配方组分表。
4. **>= 2 正交场景验证**：
   - **正例（常规黑名单 + 组别关联）**：导入某国某行业 `BLACKLIST` 规则并绑定 `ELEMENT` 组别，写入项目文件夹与 `evaluation_results` 后可按 `project_id` 与 `model_code` 准确检索。
   - **异构例（多国家 × 多行业 × `GROUP_SUM` / `WHITELIST` + `scope` 细分）**：同时写入多国多行业及同法规不同 `scope` 规则，按条件过滤互不串台，且核心代码无需 `if/match` 特判任何具体法规代码。
   - **边界/反例**：向 `evaluation_results` 写入不存在的 `project_id`，或插入非法 `rule_mode` 值时，SQLite 外键与 `CHECK` 约束直接报错拦截，绝不静默入库。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L1]` `src-tauri/Cargo.toml`（引入轻量嵌入式 SQLite 依赖如 `rusqlite` bundled）
  - `[L1]` `src-tauri/src/infra/mod.rs`、`src-tauri/src/infra/db/mod.rs`、`src-tauri/src/infra/db/schema.sql`、`src-tauri/src/infra/db/repo.rs`
  - `[L4]` `src-tauri/src/lib.rs`（仅声明 `mod infra;` 并暴露给测试/后续模块调用，不改空白窗口）
- **保持现状承诺清单**：
  - `frontend/index.html`、`src-tauri/tauri.conf.json` 保持纯空白窗口不变；
  - `项目初期思路文件/` 原文档保持只读留存。
