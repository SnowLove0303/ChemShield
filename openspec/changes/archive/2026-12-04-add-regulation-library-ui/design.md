## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：
  - `Pluggable Data (L1)`：`output/compliance.db` 中的 `regulations`、`regulation_rules` 数据以及 `repo.rs` 通用 SQL 聚合查询与维度统计原语；
  - `Core Engine (L2)`：`core/cas.rs` 零修改（`git diff == 0`）；
  - `ACL (L3)`：`domain/regulation_pack.rs` 零修改（`git diff == 0`）；
  - `Presentation & Host IPC (L4)`：Tauri `list_regulations` 命令仅做参数透传与结果序列化；前端 `RegulationLibraryView` 仅消费服务端返回的摘要字段与动态分类维度。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：后端 `query_regulation_summaries` / `list_regulation_facets` 与前端 `RegulationLibraryView` 不含任何具体法规名（`RoHS`）、国家字面量（`EU`/`CN`）或行业写死数组（`电子电气` 等）；所有筛选项与横条行全部数据驱动渲染。
  2. **不可外部化理由**：SQL 多表聚合计数查询、动态分面提取算法以及前端列表容器交互属于系统通用展示与查询原语，无法用静态配置文件替代动态实时聚合。
  3. **通用不变量声明**：无论数据库中存入 `0` 部、`2` 部还是 `100` 部横跨任意国家与行业的法规，顶部筛选分类永远等于库内所有去重国家与行业令牌全集，每条横条 `总条目` 永远等于 `COUNT(regulation_rules.id)`。
  4. **正交场景验证（≥ 2）**：
     - **正例（已内置 `EU_ROHS` & `CN_ROHS`）**：打开「法规库」自动显示 `EU`/`CN` 筛选、`电子电气/涂料/胶粘剂/通用` 分类标签与 `01 CN_ROHS (111 项)`、`02 EU_ROHS (111 项)` 两条横条；点击某行业或输入 `中国` 仅保留匹配横条；点击横条触发高亮态。
     - **异构正例（测试写入任意新国家/新行业/0规则法规如 `US_CA_VOC` / `玩具`）**：`list_regulation_facets` 自动识别 `US_CA` 与 `玩具` 分类，聚合查询精准返回 `rule_count`（含 `0` 条场景），无需修改任何 Rust 或 TSX 源码。
     - **边界/反例（关键词含 `%`/`_`、筛选组合无命中、切回空白页签）**：SQL 转义防通配符误匹配；无命中显示极简空状态与“重置筛选”按钮；切至 `CAS输入与核查报告` 或 `项目记录` 时 `<main>` 保持纯空白。
