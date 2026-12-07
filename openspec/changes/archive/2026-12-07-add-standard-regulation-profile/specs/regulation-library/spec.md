## MODIFIED Requirements
### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a `← 返回法规库` navigation button, a collapsible standardized regulation overview card (header identity with `name_zh`, optional `status`, `name_en`, `version`, `authority`, `effective_date`, `source_ref`, followed by structured overview blocks when present for `适用情形`, `管控对象与范围`, `核心判定基准`, `豁免与例外机制`, and `核算与检测口径`), dynamic group/mode/keyword filtering, view mode switching (`分组` / `平铺`), and the complete controlled substance/rule inventory.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，展开或收起标准化法规说明卡片、按所属管控组别/管控模式或 CAS/物质名称关键词筛选、或切换视图并点击 `← 返回法规库`
- **THEN** 页面顶部展示结构化的法规身份抬头与五要素说明（缺省时优雅降级不留空框）及返回按钮，既支持按管控组别折叠/展开查阅，也支持切至平铺表格展示完整字段，且点击返回可立即回到第一页法规列表视图。
