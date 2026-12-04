## 1. L2 CAS 校验、L1 事务仓储与 L3 通用法规包导入器
- [x] 1.1 在 `src-tauri/Cargo.toml` 配置 `default-run` 与 `serde_json`，实现 L2 `src-tauri/src/core/cas.rs` CAS 校验与归一化原语。
- [x] 1.2 在 L1 `src-tauri/src/infra/db/repo.rs` 增加按 `code` 幂等合并法规/组别与事务级规则写入能力。
- [x] 1.3 实现 L3 `src-tauri/src/domain/regulation_pack.rs` 通用数据包解析、校验与导入服务及 L4 CLI `src-tauri/src/bin/import_packs.rs`。

## 2. 通用法规包规范与 RoHS 标杆数据包落地
- [x] 2.1 编写 `schemas/regulation-pack.schema.json` 与 `docs/regulation-pack-standard.md` 标杆说明。
- [x] 2.2 生成全量校验通过的 `schemas/regulations/eu_rohs.json` 与 `schemas/regulations/cn_rohs.json`。
- [x] 2.3 编写 `src-tauri/tests/regulation_pack_tests.rs`（含 EU/CN RoHS 标杆导入、异构非 RoHS 盲测及非法 CAS/孤立组别回滚测试），跑通 `cargo clippy`、`cargo test`、CLI 实测导库与 Release 构建，并归档 OpenSpec。
