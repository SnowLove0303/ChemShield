## MODIFIED Requirements

### Requirement: 通用可插拔法规数据包标准与 CAS 校验门禁
The importer MUST load external regulation JSON packs conforming to `schemas/regulation-pack.schema.json` (including optional structured `regulation.profile` metadata covering `authority`, `status`, `effective_date`, `source_ref`, `applicable_scenarios`, `controlled_objects`, `core_requirements`, `exemption_rules`, and `calculation_method`, and optional per-rule `control_type` and `applicable_tags` metadata), MUST validate every CAS entry using standard check-digit arithmetic in L2 `core::cas` (allowing explicit non-CAS metric keys only when prefixed with `METRIC:`), MUST atomically upsert the regulation, standardized profile, shared substance groups, and rules (with serialized optional rule metadata) into SQLite without modifying engine source code for new regulations, and all shipped regulation packs (`schemas/regulations/*.json`) MUST pass automated readability verification (`scripts/check_pack_readability.py`) ensuring plain, intelligible Chinese in `profile`, `groups[].name_zh`, and `rules[].scope` free of untranslated English phrases, table-migration lineage notes, row numbers, or opaque regulatory jargon.

#### Scenario: 异构外部法规包零源码改动幂等导入
- **WHEN** 使用通用导入器先后导入不同国家、行业和规则模式的外部 JSON 数据包（包括携带完整 `profile`、`control_type`、`applicable_tags` 或省略可选字段、以及共享同一 `substance_groups.code` 的多部法规）
- **THEN** 共享组别按 `code` 幂等复用不冲突，标准化 `profile` 与规则元数据准确入库并在重复导入时幂等更新，无需改动 Rust 核心源码。

#### Scenario: 非法 CAS 校验位或缺失组别引用被拦截
- **WHEN** 外部法规包中存在校验位错误的 `cas_no` 或引用了未定义的 `group_code`
- **THEN** 导入器在入库前报错拒绝整包写入（事务回滚），数据库不残留半截脏数据。

#### Scenario: 五部内置法规数据包全部通过全中文通俗可读性自动化门禁
- **WHEN** 运行 `python scripts/check_pack_readability.py` 检查全部已发布 L1 法规数据包
- **THEN** 全部 5 部法规的 `profile`、分组名与适用范围均 0 残留英文场景词、0 导表行号/继承注释、0 生僻术语、0 竖线 `|` 与 0 中圆点 `·` 拼接，全部为自然流畅的中文短句，普通业务人员可直接阅读理解。
