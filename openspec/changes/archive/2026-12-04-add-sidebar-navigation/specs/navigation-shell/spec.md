# navigation-shell Specification

## Purpose
定义 L4 桌面端极简可折叠左侧竖向导航栏的菜单结构、五态交互、键盘可达性以及右侧空白画布与少字原则约束。

## ADDED Requirements

### Requirement: 左侧竖向导航栏入口与切换
The desktop shell MUST render a collapsible left vertical navigation rail containing four primary navigation items (`合规筛查`, `项目记录`, `法规库`, `系统设置`), and MUST update the active navigation item and corresponding blank stage identifier on user selection.

#### Scenario: 导航项点击切换与收起展开
- **WHEN** 用户点击任意导航项或点击侧栏收起/展开开关
- **THEN** 目标导航项立即呈现唯一激活态、其余项恢复未激活态，侧栏可在展开与紧凑图标模式间切换，且窗口缩放时不遮挡或溢出。

### Requirement: 少字原则与零废话空白画布边界
The navigation shell MUST keep labels concise (2-4 Chinese characters per item), MUST satisfy UI anti-slop density budgets, and MUST keep the unimplemented main content stage completely free of explanatory prose, placeholder cards, or decorative text.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计与 DOM 结构检查
- **THEN** 导航栏之外的主工作区 `<main>` 不包含任何静态说明文本、引导段落、嵌套卡片或多余装饰标签。

### Requirement: 五态完备性与全键盘可达性
Every interactive control in the navigation rail MUST implement distinct Default, Hover, Focus-Visible, Active, and Disabled visual states and support keyboard navigation (`Tab` / `Enter` / `Space`).

#### Scenario: 键盘焦点与语义属性完整
- **WHEN** 使用键盘 `Tab` 遍历导航栏并触发切换
- **THEN** 当前聚焦项呈现清晰的 `focus-visible` 轮廓，激活项携带 `aria-current="page"`，收起开关携带 `aria-expanded`。
