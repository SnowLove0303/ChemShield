# regulation-library Specification

## Purpose
定义桌面端「法规库」二级页签的双区交互布局、动态聚合的筛选/分类/搜索机制、通栏横条摘要字段约束以及前后端只读查询契约。

## Requirements

### Requirement: 法规库筛选分类与搜索动态聚合
The regulation library page MUST render a top control zone providing keyword search, country/region filtering, and industry classification tabs whose selectable options are derived dynamically from persisted SQLite regulation metadata without hardcoded country or industry lists.

#### Scenario: 多维筛选分类与关键词实时联动
- **WHEN** 用户在「法规库」顶部输入关键词，或点击国家/地区筛选项与行业分类标签，并调用 `list_regulations`
- **THEN** 前端请求后端 `list_regulations` 组合过滤并返回匹配法规与完整动态维度列表，界面仅保留同时满足条件的法规横条，且点击重置可一键恢复全部列表。

### Requirement: 法律法规通栏横条摘要分布与高亮态
The regulation library page MUST display matched regulations below the control zone as stacked full-width horizontal strips, MUST restrict displayed strip metadata strictly to summary attributes (`序号`, `法律法规名称`, `国家`, `行业`, `更新时间`, `总条目`), and MUST navigate directly to the dedicated regulation detail inventory page when the user clicks any regulation strip.

#### Scenario: 横条摘要字段呈现与点击选中高亮
- **WHEN** 数据库已导入 `EU_ROHS`（`111` 项规则、`电子电器`、`updated_at`）与 `CN_ROHS`（`111` 项规则、`电子电器`、`updated_at`）或其他外部法规包
- **THEN** 每部法规占一条独立通栏横条，按顺序呈现 `01/02…` 序号、法规名称、国家、行业、最近更新时间与总条目数（`111`），点击任意横条呈现视觉反馈并直接切换进入该法规对应的独立管控清单页。

### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a `← 返回法规库` navigation button, a collapsible standardized regulation overview card (header identity with `name_zh`, optional `status`, `name_en`, `version`, `authority`, `effective_date`, `source_ref`, followed by structured overview blocks when present for `适用情形`, `管控对象与范围`, `核心判定基准`, `豁免与例外机制`, and `核算与检测口径`), dynamic group/mode/keyword filtering, view mode switching (`分组` / `平铺`), and the complete controlled substance/rule inventory.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，展开或收起标准化法规说明卡片、按所属管控组别/管控模式或 CAS/物质名称关键词筛选、或切换视图并点击 `← 返回法规库`
- **THEN** 页面顶部展示结构化的法规身份抬头与五要素说明（缺省时优雅降级不留空框）及返回按钮，既支持按管控组别折叠/展开查阅，也支持切至平铺表格展示完整字段，且点击返回可立即回到第一页法规列表视图。

### Requirement: 按管控组别折叠展开与检索自动定位
In grouped mode (the default view mode on entering the detail page), the detail view MUST group returned rules dynamically by `group_code` (placing ungrouped rules into a fallback group), MUST start collapsed by default with `全部展开` / `全部收起` controls, and MUST automatically expand matched groups whenever a group, mode, or keyword filter is active.

#### Scenario: 默认折叠总览、逐组展开及搜索自动展开
- **WHEN** 用户进入第二页查看含多组别规则（如 `EU_ROHS` / `CN_ROHS` 10 组共 111 条）或含无组别条目的法规，点击组头、切换全部展开或输入筛选条件
- **THEN** 初始默认全部折叠并在组头展示组别名称、条目数与一致限值摘要；点击组头或操作 `全部展开` 可独立或批量切换 `aria-expanded` 展开明细；一旦存在激活的关键词或条件筛选，命中组别自动展开定位结果。
