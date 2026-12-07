## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：
  - `L1 Data & Storage` / `L2 Core` / `L3 ACL` / `src-tauri`：全部 `git diff == 0`，直接复用现有 `get_regulation_detail` 返回契约。
  - `L4 Presentation`：在 `src/components/RegulationDetailView.tsx` 内以纯数据驱动聚合函数 `groupRulesByCategory(rules)` 进行分组折叠渲染，并将分组/视图样式收纳至 `src/styles/tokens.css`。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：分组键完全读取自 `rule.group_code ?? "__UNGROUPED__"`，限值摘要通过动态比对组内各行 `(limit_value, limit_unit)` 一致性计算，不写死任何 RoHS、重金属或固定 10 组清单名称。
  2. **不可外部化理由**：折叠手风琴状态机（`expandedGroups`、`viewMode`、`hasActiveFilter` 自动展开逻辑）属于前端交互组件运行期 UI 状态行为，无法外部化为静态配置文件。
  3. **通用不变量声明**：无论任何法规包含 `1` 个、`10` 个或 `N` 个组别，也不论是否混有 `group_code === null` 的独立规则行，分组视图内总条目数恒等于 `detail.rules.length`，且每条规则不重不漏归属唯一分组面板。
  4. **正交场景验证（≥ 2）**：
     - **正例（`EU_ROHS` / `CN_ROHS` 10 大类 111 条）**：进入默认展示 10 个折叠组条（如 `多溴二苯醚 (PBDEs) · 33 条`、`镉及其化合物 (Cd) · 100 ppm · 12 条`、`铅及其化合物 (Pb) · 1000 ppm · 17 条`），点击组头展开可见精简去重组别列的清晰明细表；输入 `7758-97-6` 后 `ELM_PB` 与 `ELM_CR6` 两组自动展开各显示 1 条。
     - **异构正例（无组别 `METRIC:VOC` 法规或同组混用不同限值/单位）**：`group_code === null` 自动归入「独立管控条目」组；同组若存在多个不同限值，摘要自动省略单一限值改显示纯条数与差异提示（或由行内查看）；切至「平铺」视图呈现完整 7 列表格。
     - **边界/反例（切换不同法规 ID / 全部展开与收起 / 搜索无结果）**：切换 `regulationId` 时重置折叠态与筛选态；`全部展开` 与 `全部收起` 按钮随当前状态智能启用/禁用；搜索无命中时展示极简空状态与重置按钮。
