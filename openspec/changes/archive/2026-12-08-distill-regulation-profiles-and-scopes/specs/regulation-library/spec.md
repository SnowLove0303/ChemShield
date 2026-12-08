## MODIFIED Requirements

### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a concise top navigation bar (`← 返回` paired with compact summary stats), a clean de-boxed F-pattern regulation profile card (title row with `status`, `country_region`, `industry`, and collapse toggle; subtitle with `name_en`; compact metadata slots for `version`, `authority`, and `effective_date`; and aligned single-column left-label rows for `适用情况`, `管什么`, `限值要求`, `例外豁免`, and `怎么算/测` collapsed by default until toggled open via `详情`), dynamic group/mode/keyword filtering, view mode switching (`分组` / `平铺`), and the complete controlled substance/rule inventory.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，检查顶部默认收起态、点击展开或收起法规说明区、按所属管控组别/管控模式或 CAS/物质名称关键词筛选、或切换视图并点击 `← 返回`
- **THEN** 首次进入第二页与切换法规时，法规详细说明默认收起以突显核心管控清单，点击「详情」可按需展开五项通俗说明；同时支持分组折叠/展开、平铺切换与一键返回第一页法规列表视图。
