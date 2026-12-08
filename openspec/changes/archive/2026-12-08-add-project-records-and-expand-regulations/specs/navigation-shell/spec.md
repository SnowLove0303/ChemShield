## MODIFIED Requirements

### Requirement: 少字原则与零废话空白画布边界
The navigation shell MUST keep navigation labels concise, MUST satisfy UI anti-slop density budgets across all implemented views (`CAS输入与核查报告`, `项目记录`, `法规库`), and MUST render compact, high-clarity operational interfaces free of explanatory prose, placeholder cards, or decorative text.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计并切换任意一/二级导航项
- **THEN** 已实现的 `CAS输入与核查报告`、`项目记录` 与 `法规库` 三个页签均保持极简去冗排版，不含说明废话与装饰性卡片并通过静态 UI-Slop 审计。
