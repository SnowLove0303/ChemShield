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
The regulation library page MUST display matched regulations below the control zone as stacked full-width horizontal strips, MUST restrict displayed strip metadata strictly to summary attributes (`序号`, `法律法规名称`, `国家`, `行业`, `总条目`), and MUST support row click selection highlight without opening a detail sub-view in this phase.

#### Scenario: 横条摘要字段呈现与点击选中高亮
- **WHEN** 数据库已导入 `EU_ROHS`（`111` 项规则）与 `CN_ROHS`（`111` 项规则）或其他外部法规包
- **THEN** 每部法规占一条独立通栏横条，按顺序呈现 `01/02…` 序号、法规名称、国家、行业与精确的受控规则总条目数（`111`），点击任意横条呈现清晰的激活高亮态，不展开子物质明细或表单。
