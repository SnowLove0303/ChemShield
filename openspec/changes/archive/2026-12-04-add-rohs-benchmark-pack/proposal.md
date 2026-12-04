# Change: 建立通用法规数据包标杆标准并落地 EU RoHS / 中国 RoHS 10 项全量数据包与导入器

## Why
完成 5 表 SQLite 底座校准后，需要先落地首批 **EU RoHS（2011/65/EU & (EU) 2015/863）** 与 **中国 RoHS（GB/T 26572-2011 第 1 号修改单 / 2026 年第 11 号公告）** 10 项管控物质及其组分下全部已核验子物质数据，并将该格式与导入链路定型为后续所有新法律法规纳入的**统一标杆**。

## What Changes
- **定义 L1 通用法规数据包标准**：新增 `schemas/regulation-pack.schema.json` 与 `docs/regulation-pack-standard.md`，规范法规元数据、组别定义、子物质规则与豁免说明的统一外部化结构。
- **实现 L2 通用 CAS 校验原语**：新增 `src-tauri/src/core/cas.rs`（格式归一化与 CAS 校验位算法，零业务字面量、零 DB 依赖）。
- **升级 L1 仓储与新增 L3 通用法规包导入器**：
  - `src-tauri/src/infra/db/repo.rs` 增加按 `code` 幂等合并组别与按事务整包替换/更新规则的能力，确保多法规共享组别时不冲突；
  - 新增 `src-tauri/src/domain/regulation_pack.rs`（ACL 解析、CAS 校验拦截、组别引用校验、事务入库）与轻量 CLI `src-tauri/src/bin/import_packs.rs`。
- **落地 RoHS 标杆数据包**：新增 `schemas/regulations/eu_rohs.json` 与 `schemas/regulations/cn_rohs.json`（覆盖 10 大项及 109 个去重 CAS / 110 条子物质规则）。
