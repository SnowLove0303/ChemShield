## MODIFIED Requirements
### Requirement: 左侧竖向导航栏入口与切换
The desktop shell MUST render a collapsible left vertical primary navigation rail displaying the geometric chamfered vector wordmark (`ChemShield`) centered within the available header space to the left of the collapse toggle when expanded and containing `合规筛查` as the sole primary item, paired with a top horizontal secondary navigation bar containing `CAS输入与核查报告`, `项目记录`, and `法规库`, and MUST update the active route state on user selection.

#### Scenario: 导航项点击切换与收起展开
- **WHEN** 用户点击一级侧栏展开/收起开关，或在顶部二级导航栏点击 `CAS输入与核查报告`、`项目记录`、`法规库`
- **THEN** 展开态下侧栏顶部在收起开关左侧的可用区域内均衡居中显示矢量 `ChemShield` 精密切角文字标（左右留白协调、不与收起开关碰撞），收起态自动隐藏避免挤压，目标导航项唯一高亮激活，且窗口缩放与左侧栏收起时二级导航栏始终保持完整可见与不溢出。
