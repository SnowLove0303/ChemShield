# Change: Implement Regulation Library Filter/Search Bar and Horizontal Strip List UI

## Why
当前桌面端已完成框架导航与底座 SQLite 存储，但在二级页签「法规库」下仍为空白占位。为满足用户在「法规库」页按国家/地区、行业分类与关键词快速检索已入库法规，并以清晰通栏横条形式浏览每部法规的核心摘要属性（序号、法律法规名称、国家、行业、总条目），本次新增 L1 聚合查询接口、Tauri IPC 命令与 L4 法规库视图组件。

## What Changes
- **L1 仓储聚合查询（`src-tauri/src/infra/db/repo.rs`）**：新增 `RegulationSummaryRecord`、`RegulationFacets` 与 `query_regulation_summaries` / `list_regulation_facets`，支持按国家/地区令牌、行业令牌及关键词组合过滤，并实时聚合 `regulation_rules` 总条目数及数据库已有分类标签。
- **L4 桌面 IPC 桥接（`src-tauri/src/lib.rs` + `src-tauri/tauri.conf.json`/运行库定位）**：在应用启动时按优先顺序定位并打开本地 `compliance.db`（优先同目录 `compliance.db` 如 `output/compliance.db`，其次当前工作目录，最后应用本地数据目录），暴露只读 `list_regulations` Tauri 命令供前端按条件拉取法规列表与动态分类维度。
- **L4 法规库双区 UI（`src/components/RegulationLibraryView.tsx`、`src/services/regulations.ts`、`src/App.tsx`、`src/styles/tokens.css`）**：
  - 上方功能区：关键词搜索框 + 国家/地区筛选 + 行业分类标签条 + 重置按钮与结果计数；全部国家与行业分类均由数据库返回动态生成，零硬编码。
  - 下方列表区：通栏横条分布式展示，每条仅呈现「序号、法律法规名称（附简明编码标）、国家、行业、总条目」，点击横条仅触发选中高亮态（下级法规条目明细页留待下一步实现）。
- **边界保持**：`CAS输入与核查报告` 与 `项目记录` 两个页签继续保持纯空白主舞台不变。

## Impact
- Affected specs: `regulation-library` (new)、`navigation-shell` (modified)、`sqlite-storage` (modified)
- Affected code: `src-tauri/src/infra/db/repo.rs`、`src-tauri/src/lib.rs`、`src-tauri/tests/db_schema_tests.rs`、`package.json`、`src/services/regulations.ts`、`src/components/RegulationLibraryView.tsx`、`src/App.tsx`、`src/styles/tokens.css`
