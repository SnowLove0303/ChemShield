## Context
- `db_schema_tests.rs` 对 `compliance.db` 严格校验保持 5 张核心业务表；因此 CAS 中文名称辞典采用 **伴生只读/缓存库 `cas_catalog.db`** + **L1 外部词典文件 `schemas/catalogs/iecsc_cas_catalog.tsv`**，实现零表结构冲突的 L1/L3 物理隔离。

## Design Decisions
1. **L1 词库资产**：由 MIT 开源项目 `LeoLiu9412/iecsc`（收录至 2026-08-04 生态环境部公告）去重清洗生成 38,517 条 `cas_no\tname_zh\tname_en` TSV 文件，启动时按 `COUNT(*) == 0` 单事务幂等灌入 `cas_catalog.db`。
2. **三层解析优先级**：
   - `MANUAL`（用户手工补充/修订，最高优先，支持覆盖纠正）
   - `REGULATION_LIBRARY`（`compliance.db` 全库已导入法规中的中文 `substance_name`） / `IECSC`（本地 3.85 万条工业名录）
   - `WIKIDATA` / `PUBCHEM`（对少数未录入 CAS，前端经支持 CORS 的 Wikidata SPARQL / PubChem API 实时查回后调用 `save_cas_catalog_entry` 持久缓存进 `cas_catalog.db`，下次秒出）
3. **L2 零依赖倒置**：`core::report` 仅新增 `CasNameMetadata` 纯结构体和 `evaluate_compliance_report_with_catalog` 纯函数，不直接访问任何数据库或网络。
