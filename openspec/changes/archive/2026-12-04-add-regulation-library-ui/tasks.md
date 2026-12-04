## 1. 法规库筛选搜索与横条展示实现
- [x] 1.1 在 `src-tauri/src/infra/db/repo.rs` 实现 `RegulationSummaryRecord`、`RegulationFacets`、`query_regulation_summaries` 与 `list_regulation_facets`，并在 `src-tauri/tests/db_schema_tests.rs` 补充含异构国家/行业与关键词转义的聚合检索单测。
- [x] 1.2 在 `src-tauri/src/lib.rs` 接入本地 `compliance.db` 运行时路径解析与 `list_regulations` Tauri 命令暴露；按需安装 `@tauri-apps/api` 并创建 `src/services/regulations.ts` 只读服务层。
- [x] 1.3 创建 `src/components/RegulationLibraryView.tsx`，更新 `src/App.tsx` 与 `src/styles/tokens.css`，实现顶部「筛选 + 行业分类 + 搜索」与下方「序号 / 法律法规名称 / 国家 / 行业 / 总条目」通栏横条列表及点击选中高亮（保留其他两页签空白）。
- [x] 1.4 使用无头 Edge 渲染「法规库」双区布局视觉图核对，运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.5 构建 `ChemShield.exe`、自动关闭运行中进程同步 `output/ChemShield.exe`、归档 OpenSpec 并提交 Git。
