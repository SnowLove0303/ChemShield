## MODIFIED Requirements
### Requirement: 法律法规通栏横条摘要分布与高亮态
The regulation library page MUST display matched regulations below the control zone as stacked full-width horizontal strips, MUST restrict displayed strip metadata strictly to summary attributes (`序号`, `法律法规名称`, `国家`, `行业`, `更新时间`, `总条目`), and MUST navigate directly to the dedicated regulation detail inventory page when the user clicks any regulation strip.

#### Scenario: 横条摘要字段呈现与点击选中高亮
- **WHEN** 数据库已导入 `EU_ROHS`（`111` 项规则、`电子电器`、`updated_at`）与 `CN_ROHS`（`111` 项规则、`电子电器`、`updated_at`）或其他外部法规包
- **THEN** 每部法规占一条独立通栏横条，按顺序呈现 `01/02…` 序号、法规名称、国家、行业、最近更新时间与总条目数（`111`），点击任意横条呈现视觉反馈并直接切换进入该法规对应的独立管控清单页。

## ADDED Requirements
### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a `← 返回法规库` navigation button, a regulation summary header (`name_zh`, `version`/`code`, `country_region`, `industry`, `updated_at`, group count, and total rule count), dynamic group/mode/keyword filtering, and the complete controlled substance/rule inventory table.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，按所属管控组别、管控模式或 CAS/物质名称关键词筛选后点击 `← 返回法规库`
- **THEN** 页面顶部展示当前法规抬头与返回按钮，表格完整列出匹配的受控条目（序号、管控组别、CAS 号、物质名称、管控模式、限值/单位、适用范围/豁免说明），且点击返回可立即回到第一页法规列表视图。
