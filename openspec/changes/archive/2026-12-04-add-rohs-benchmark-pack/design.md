# Design: 通用法规数据包标杆标准与 RoHS 导入架构

## 1. 架构分层定位（L0–L4）
- **L1 可插拔资产与标准（`schemas/` + `infra/db/`）**：
  - `schemas/regulation-pack.schema.json`：所有后续法规（RoHS、SVHC、Annex XVII、VOC 国标等）的唯一 JSON 格式契约；
  - `schemas/regulations/eu_rohs.json` & `schemas/regulations/cn_rohs.json`：首批标杆外部数据文件；
  - `src-tauri/src/infra/db/repo.rs`：纯 SQLite 事务化仓储，按 `code` 解析复用 `regulations` / `substance_groups` 并按事务替换某法规下的规则集。
- **L2 通用核心（`src-tauri/src/core/cas.rs`）**：
  - 纯函数实现 CAS 号规范化与校验位算子（自右向左加权求和 `mod 10`）；零业务词、零 DB 依赖。
- **L3 领域导入与 ACL 防腐（`src-tauri/src/domain/regulation_pack.rs`）**：
  - 解析外部 JSON → 调用 L2 `core::cas` 校验每条规则的 `cas_no` → 校验 `group_code` 引用完整性 → 生成确定性规则 ID（`{reg_code}:{group_or_none}:{cas_no}`）→ 在 SQLite 事务内原子写入 L1。
- **L4 工具入口（`src-tauri/src/bin/import_packs.rs`）**：
  - 薄 CLI 外壳，供开发与后续运维批量将 `schemas/regulations/*.json` 灌入本地 `.db`，保持主窗口壳 `universal-compliance-shell.exe` 的纯空白页面与 `default-run` 不变。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L2 + L3 Generic Importer)**：`core::cas` 校验原语与 `domain::regulation_pack` 通用导入器，不包含 `"ROHS"`、`"EU"`、`"7439-92-1"` 等任何具体业务字面量。
- **Pluggable Schema (L1)**：`schemas/regulation-pack.schema.json` 与 `schemas/regulations/*.json`。
- **Sample Fixtures**：测试中额外构造正交异构法规包（如虚拟 `WHITELIST` + `g/L` 数据包），验证不改 Rust 源码直接导入通过。
- **Class 归属**：具体 RoHS 条目、子物质 CAS 与 2026 豁免/目录版本全部停留在 L1 JSON 文件（Class A/B），L2/L3 仅提供通用机制（Class D）。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`RegulationPack` 结构（`regulation` + `groups` + `rules`）及 CAS 校验算法剥离“RoHS”“水性材料”后对任意化学品法规（黑名单/加和/白名单/条件限制）均成立。
2. **不可外部化理由**：CAS 校验位数学不变量（Category 4）、JSON 边界反序列化与 SQLite 事务原子性属于运行时与数据一致性机制，无法外部化为静态配置。
3. **通用不变量声明**：所有非 `METRIC:` 标识必须通过 CAS 校验位；规则 ID 由 `{regulation.code}:{group_code}:{cas_no}` 确定性生成以保证幂等且支持同一 CAS 同属两个组别（如铬酸铅同时属于 Pb 与 Cr(VI)）；导入过程全成或全滚。
4. **>= 2 正交场景验证**：
   - **正例**：同时导入 `eu_rohs.json` 与 `cn_rohs.json`，共享 10 个 `substance_groups.code` 无冲突，各自精准落库 110 条规则；重复导入保持总行数不变。
   - **异构例**：直接用同一导入器导入带 `WHITELIST` 与 `g/L` 的虚拟非 RoHS 法规 JSON（Rust 源码 `git diff == 0`），正常落库检索。
   - **边界/反例**：向导入器传入校验位错误的 CAS（如 `7439-92-2`）或不存在的 `group_code`，导入直接报错且事务回滚零残留。

## 4. 双清单声明
- **拟变范围清单**：
  - `[Docs/Schema]` `docs/regulation-pack-standard.md`、`schemas/regulation-pack.schema.json`、`schemas/regulations/eu_rohs.json`、`schemas/regulations/cn_rohs.json`
  - `[L1]` `src-tauri/src/infra/db/repo.rs`
  - `[L2]` `src-tauri/src/core/mod.rs`、`src-tauri/src/core/cas.rs`
  - `[L3]` `src-tauri/src/domain/mod.rs`、`src-tauri/src/domain/regulation_pack.rs`
  - `[L4]` `src-tauri/Cargo.toml`（设 `default-run = "universal-compliance-shell"` 及 `serde_json` 依赖）、`src-tauri/src/lib.rs`、`src-tauri/src/bin/import_packs.rs`
  - `[Tests]` `src-tauri/tests/regulation_pack_tests.rs`
- **保持现状承诺清单**：
  - `frontend/index.html`、`src-tauri/tauri.conf.json`、`src-tauri/src/infra/db/schema.sql` 保持不变；
  - `项目初期思路文件/` 原文档保持只读。
