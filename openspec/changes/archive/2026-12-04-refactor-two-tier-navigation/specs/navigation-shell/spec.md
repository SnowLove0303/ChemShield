# navigation-shell Specification Delta

## MODIFIED Requirements

### Requirement: 左侧竖向导航栏入口与切换
The desktop shell MUST render a collapsible left vertical primary navigation rail containing `合规筛查` as the sole primary item, paired with a top horizontal secondary navigation bar containing `CAS输入与核查报告`, `项目记录`, and `法规库`, and MUST update the active route state on user selection.

#### Scenario: 导航项点击切换与收起展开
- **WHEN** 用户点击一级侧栏展开/收起开关，或在顶部二级导航栏点击 `CAS输入与核查报告`、`项目记录`、`法规库`
- **THEN** 目标导航项立即呈现唯一激活态、其余项恢复未激活态，左侧栏可在展开与紧凑图标模式间切换，且窗口缩放与左侧栏收起时二级导航栏始终保持完整可见与不溢出。

### Requirement: 少字原则与零废话空白画布边界
The navigation shell MUST keep navigation labels concise, MUST satisfy UI anti-slop density budgets, and MUST keep the unimplemented main content stage below the secondary navigation bar completely free of explanatory prose, placeholder cards, or decorative text.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计并切换任意一/二级导航项
- **THEN** 二级导航栏之外的主工作区 `<main>` 不包含任何静态说明文本、引导段落、嵌套卡片或多余装饰标签。
