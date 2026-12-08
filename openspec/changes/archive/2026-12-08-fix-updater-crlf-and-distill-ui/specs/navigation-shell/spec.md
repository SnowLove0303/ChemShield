## ADDED Requirements

### Requirement: 版本与在线更新中心极简少字约束
The Update Center modal (`UpdateCenterModal`) MUST adhere to the minimal-prose UI principle: displaying only essential section titles, version/pack counts, concise update/error statuses, pending update items, and interactive controls (`立即检查`, `同步更新`, `更新并重启`, `启动时自动检查更新` toggle, concise optional mirror input), while omitting internal local filesystem paths (`data_dir`), long raw upstream mirror URLs in normal status rows, long URL placeholders, and redundant explanatory sub-captions.

#### Scenario: 更新中心界面去冗后保留完整功能且无多余说明
- **WHEN** 打开「版本与在线更新」弹窗检查并执行更新或调整自定义更新源
- **THEN** 弹窗仅呈现紧凑必要文案与核心操作按钮（不展示本机磁盘路径与长连接源 URL），全部热更新与自升级交互仍完整可用且通过静态 UI-Slop 校验。
