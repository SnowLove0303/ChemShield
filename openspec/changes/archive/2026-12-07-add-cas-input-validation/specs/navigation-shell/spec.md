## MODIFIED Requirements
### Requirement: 少字原则与零废话空白画布边界
The navigation shell MUST keep navigation labels concise, MUST satisfy UI anti-slop density budgets, and MUST keep unimplemented secondary tabs (`项目记录`) completely free of explanatory prose, placeholder cards, or decorative text while keeping implemented views (`CAS输入与核查报告`, `法规库`) strictly compliant with low-text-density rules.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计并切换任意一/二级导航项
- **THEN** 未实现页签 `项目记录` 的主工作区 `<main>` 保持纯空白，已实现的 `CAS输入与核查报告` 与 `法规库` 页签不含说明废话与装饰性卡片。
