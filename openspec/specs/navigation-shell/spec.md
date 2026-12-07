# navigation-shell Specification

## Purpose
定义 L4 桌面端极简可折叠左侧竖向导航栏的菜单结构、五态交互、键盘可达性以及右侧空白画布与少字原则约束。

## Requirements

### Requirement: 左侧竖向导航栏入口与切换
The desktop shell MUST render a collapsible left vertical primary navigation rail displaying the geometric chamfered vector wordmark (`ChemShield`) centered within the available header space to the left of the collapse toggle when expanded and containing `合规筛查` as the sole primary item, paired with a top horizontal secondary navigation bar containing `CAS输入与核查报告`, `项目记录`, and `法规库`, and MUST update the active route state on user selection.

#### Scenario: 导航项点击切换与收起展开
- **WHEN** 用户点击一级侧栏展开/收起开关，或在顶部二级导航栏点击 `CAS输入与核查报告`、`项目记录`、`法规库`
- **THEN** 展开态下侧栏顶部在收起开关左侧的可用区域内均衡居中显示矢量 `ChemShield` 精密切角文字标（左右留白协调、不与收起开关碰撞），收起态自动隐藏避免挤压，目标导航项唯一高亮激活，且窗口缩放与左侧栏收起时二级导航栏始终保持完整可见与不溢出。

### Requirement: 少字原则与零废话空白画布边界
The navigation shell MUST keep navigation labels concise, MUST satisfy UI anti-slop density budgets, and MUST keep unimplemented secondary tabs (`项目记录`) completely free of explanatory prose, placeholder cards, or decorative text while keeping implemented views (`CAS输入与核查报告`, `法规库`) strictly compliant with low-text-density rules.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计并切换任意一/二级导航项
- **THEN** 未实现页签 `项目记录` 的主工作区 `<main>` 保持纯空白，已实现的 `CAS输入与核查报告` 与 `法规库` 页签不含说明废话与装饰性卡片。

### Requirement: 五态完备性与全键盘可达性
Every interactive control in the navigation rail MUST implement distinct Default, Hover, Focus-Visible, Active, and Disabled visual states and support keyboard navigation (`Tab` / `Enter` / `Space`).

#### Scenario: 键盘焦点与语义属性完整
- **WHEN** 使用键盘 `Tab` 遍历导航栏并触发切换
- **THEN** 当前聚焦项呈现清晰的 `focus-visible` 轮廓，激活项携带 `aria-current="page"`，收起开关携带 `aria-expanded`。
