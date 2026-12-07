## MODIFIED Requirements
### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a concise top navigation bar (`← 返回法规库` paired with compact summary stats), a clean de-boxed F-pattern regulation profile card (title row with `status`, `country_region`, `industry`, and collapse toggle; subtitle with `name_en`; compact metadata slots for `version`, `authority`, and `effective_date`; and aligned single-column left-label rows for `适用情况`, `管什么`, `限值要求`, `例外豁免`, and `怎么算/测` when present), dynamic group/mode/keyword filtering, view mode switching (`分组` / `平铺`), and the complete controlled substance/rule inventory.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，展开或收起去框化 F 型布局的法规说明区、按所属管控组别/管控模式或 CAS/物质名称关键词筛选、或切换视图并点击 `← 返回法规库`
- **THEN** 身份信息归位至标题区不飘散重复，五项说明按左固定短标签垂直对齐呈现（缺省字段优雅跳过），既支持按管控组别折叠/展开查阅，也支持切至平铺表格展示完整字段，且点击返回可立即回到第一页法规列表视图。

### Requirement: 按管控组别折叠展开与检索自动定位
In grouped mode (the default view mode on entering the detail page), the detail view MUST group returned rules dynamically by `group_code` (placing ungrouped rules into a fallback group), MUST start collapsed by default with `全部展开` / `全部收起` controls, MUST keep group headers uncluttered by omitting prominent internal group code chips, and MUST automatically expand matched groups whenever a group, mode, or keyword filter is active.

#### Scenario: 默认折叠总览、逐组展开及搜索自动展开
- **WHEN** 用户进入第二页查看含多组别规则（如 `EU_ROHS` / `CN_ROHS` 10 组共 111 条）或含无组别条目的法规，点击组头、切换全部展开或输入筛选条件
- **THEN** 初始默认全部折叠并在组头整洁展示序号、组别名称、一致限值摘要与条目数（内部编码退至悬停提示）；点击组头或操作 `全部展开` 可独立或批量切换 `aria-expanded` 展开明细；一旦存在激活的关键词或条件筛选，命中组别自动展开定位结果。
