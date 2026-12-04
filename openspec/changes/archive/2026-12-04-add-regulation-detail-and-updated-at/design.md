## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：
  - `L1 Data & Storage`：`schema.sql`（`updated_at` 列 + `regulation_rules` 触发器）、`infra/db/mod.rs`（旧库幂等迁移）、`repo.rs`（`query_regulation_summaries` / `query_regulation_detail`）、`schemas/regulations/*.json`（将 RoHS 行业标签正交修正为 `"电子电器"`）。
  - `L2 Core Engine`：`core/cas.rs` 零变动（`git diff == 0`）。
  - `L3 ACL Importer`：`domain/regulation_pack.rs` 零硬编码变动（通过 `repo.rs` 自动维护时间戳）。
  - `L4 IPC & Presentation`：`lib.rs` 新增只读命令 `get_regulation_detail`；前端拆分为第一页列表视图与独立第二页详情视图。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：`updated_at` 触发器、列表摘要列、第二页详情视图、组别筛选与管控模式筛选全部基于关系表结构与查询结果动态生成，不含任何 `RoHS` / `Pb` / `电子电器` 硬编码判断。
  2. **不可外部化理由**：数据库表结构增量迁移、变更时间戳自动刷新触发器、多表连接分页/明细查询原语与详情页容器组件属于通用系统骨架。
  3. **通用不变量声明**：任何通过仓储或 SQL 增删改的法规与规则，其所属法规的 `updated_at` 必自动反映最新本地操作时间；任何法规进入第二页时均动态加载其自身关联的 `substance_groups` 与全部 `regulation_rules`。
  4. **正交场景验证（≥ 2）**：
     - **正例（`EU_ROHS` / `CN_ROHS`）**：第一页显示 `电子电器`、`YYYY-MM-DD` 更新时间、`111 条`；点击进入第二页显示 `10` 个组别筛选、`111` 条完整清单（含 `7758-97-6` 双组别条目），`← 返回法规库` 流畅切回。
     - **异构正例（测试写入无组别指标型法规如 `METRIC:VOC`、非电子行业如 `US_CA` / `玩具`）**：`updated_at` 自动生成且规则增删时实时更新；第二页自动兼容无 `group_id` 的规则行（组别显示 `-`）与任意组别/模式过滤。
     - **边界/反例（历史旧库迁移 / 无匹配检索 / 多条件组合）**：旧版无 `updated_at` 列库文件经 `init_schema` 自动补列回填不报错；详情页搜索无结果展示极简空状态与重置按钮。
