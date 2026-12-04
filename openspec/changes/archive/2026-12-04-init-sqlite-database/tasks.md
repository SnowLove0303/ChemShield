## 1. L1 精简 5 表 SQLite 底座实现
- [x] 1.1 在 `src-tauri/Cargo.toml` 引入嵌入式 SQLite 依赖并建立 `src-tauri/src/infra/db/` 模块骨架。
- [x] 1.2 编写幂等建表脚本 `schema.sql`（5 张表 + `CHECK`/外键/索引约束）与迁移初始化函数。
- [x] 1.3 实现 `projects`、`evaluation_results` 与多国/多行业法规规则的基础仓储读写接口（零法规硬编码）。
- [x] 1.4 编写正交单元测试（含外键拦截、约束拦截、多国多行业过滤及空白壳零回归检查）并跑通 `cargo clippy` 与 `cargo test`。
