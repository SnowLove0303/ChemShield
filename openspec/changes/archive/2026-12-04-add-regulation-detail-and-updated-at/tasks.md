## 1. 数据库 `updated_at` 持续维护、行业标签修正与第二页完整管控清单开发
- [x] 1.1 在 `src-tauri/src/infra/db/schema.sql` 与 `mod.rs` 新增 `regulations.updated_at` 列（含旧库幂等迁移）及 `regulation_rules` 增删改触发器；在 `repo.rs` 实现 `updated_at` 持续刷新与 `query_regulation_detail`（含联表组别及过滤），并在 `db_schema_tests.rs` 补充测试验证触发器与详情过滤。
- [x] 1.2 将 `schemas/regulations/eu_rohs.json` 与 `cn_rohs.json` 的 `industry` 修正为 `"电子电器"`，更新 `src-tauri/tests/regulation_pack_tests.rs` 断言并验证通过；使用 `import_packs` 重导更新 `output/compliance.db`。
- [x] 1.3 在 `src-tauri/src/lib.rs` 暴露 `get_regulation_detail` 命令；更新 `src/services/regulations.ts` 与第一页 `RegulationLibraryView.tsx`（增加 `更新时间` 列、点击横条进入第二页）。
- [x] 1.4 新增第二页独立组件 `src/components/RegulationDetailView.tsx`（顶部 `← 返回法规库` + 法规抬头 + 组别/模式/关键词筛选 + 完整管控清单表格）并完善 `src/styles/tokens.css`。
- [x] 1.5 使用无头 Edge 渲染第一页与第二页截图人工核对，运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.6 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。
