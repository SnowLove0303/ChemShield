## MODIFIED Requirements

### Requirement: 版本与在线更新中心极简少字约束
The Update Center modal (`UpdateCenterModal`) MUST adhere strictly to the minimal-prose UI principle and progressive disclosure: displaying only a compact header (`更新中心` and current version badge), two concise status/action cards (`法规库` with regulation count and `已是最新`/`同步更新` action, and `客户端` with current/available version and `已是最新`/`更新并重启`/`前往下载` action), and a collapsed-by-default `更新设置` disclosure toggle (`aria-expanded`) housing the auto-check checkbox and optional mirror URL input, while omitting UTC sync timestamps, release-note prose blocks (`notes`), internal local filesystem paths (`data_dir`), long upstream URLs, and redundant explanatory sub-captions.

#### Scenario: 更新中心界面去冗后保留完整功能且无多余说明
- **WHEN** 打开「更新中心」弹窗检查更新或点击展开「更新设置」
- **THEN** 默认视图仅显示「法规库」与「客户端」两行紧凑卡片及折叠态「更新设置」按钮（零版本说明段落、零 UTC 时间戳、零本机路径与长 URL）；展开设置后所有自动检查开关与自定义源保存、热更新与客户端升级交互均完整可用且通过静态 UI-Slop 校验。
