## 1. 数据库字段标准化修复与真样本试装
- [x] 1.1 更新 `docs/database-schema.md` 与 `src-tauri/src/infra/db/schema.sql`（补充 `substance_name`、`limit_value` + `limit_unit`、`CONDITIONAL` 模式）。
- [x] 1.2 更新 `src-tauri/src/infra/db/repo.rs` 结构体字段与通用逗号标签精确令牌查询。
- [x] 1.3 在 `src-tauri/tests/db_schema_tests.rs` 增加多国多行业真实样板试装与子串防误匹配测试，跑通 `cargo clippy`、`cargo test` 与 Release 编译。
- [x] 1.4 归档 OpenSpec 变更并校验 `openspec validate --all --strict`。
