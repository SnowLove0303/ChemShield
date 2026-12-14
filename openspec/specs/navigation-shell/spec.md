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
The navigation shell MUST keep navigation labels concise, MUST satisfy UI anti-slop density budgets across all implemented views (`CAS输入与核查报告`, `项目记录`, `法规库`), and MUST render compact, high-clarity operational interfaces free of explanatory prose, placeholder cards, or decorative text.

#### Scenario: 静态界面纯空白画布与防 Slop 校验
- **WHEN** 对前端源码执行 UI Slop 审计并切换任意一/二级导航项
- **THEN** 已实现的 `CAS输入与核查报告`、`项目记录` 与 `法规库` 三个页签均保持极简去冗排版，不含说明废话与装饰性卡片并通过静态 UI-Slop 审计。

### Requirement: 五态完备性与全键盘可达性
Every interactive control in the navigation rail MUST implement distinct Default, Hover, Focus-Visible, Active, and Disabled visual states and support keyboard navigation (`Tab` / `Enter` / `Space`).

#### Scenario: 键盘焦点与语义属性完整
- **WHEN** 使用键盘 `Tab` 遍历导航栏并触发切换
- **THEN** 当前聚焦项呈现清晰的 `focus-visible` 轮廓，激活项携带 `aria-current="page"`，收起开关携带 `aria-expanded`。

### Requirement: 版本与在线更新中心极简少字约束
The Update Center modal (`UpdateCenterModal`) MUST adhere strictly to the minimal-prose UI principle and progressive disclosure: displaying only a compact header (`更新中心` and current version + accurately detected `安装版`/`便携版` badge), two concise status/action cards (`法规库` with regulation count and `已是最新`/`同步`/`离线` state, and `客户端` with current/available version and accurately distinguished `已是最新`/`离线`/`更新并重启`/`前往下载`+copy-link action), and a collapsed-by-default `更新设置` disclosure toggle (`aria-expanded`) housing the auto-check checkbox and optional mirror URL input, while omitting UTC sync timestamps, release-note prose blocks (`notes`), internal local filesystem paths (`data_dir`), long upstream URLs, and redundant explanatory sub-captions.

#### Scenario: 更新中心界面去冗后保留完整功能且无多余说明
- **WHEN** 打开「更新中心」弹窗检查更新或点击展开「更新设置」
- **THEN** 默认视图仅显示「法规库」与「客户端」两行紧凑卡片及折叠态「更新设置」按钮（零版本说明段落、零 UTC 时间戳、零本机路径与长 URL）；展开设置后所有自动检查开关与自定义源保存、热更新与客户端升级交互均完整可用且通过静态 UI-Slop 校验。

#### Scenario: 安装版识别、客户端离线区分与便携直链交互完备
- **WHEN** 用户在正式安装版或便携版下打开「更新中心」检查更新，或遇到客户端检查端点不可达
- **THEN** 安装版准确识别为 `installed` 并呈现「更新并重启」（支持多镜像下载与 Minisign 验签），便携版呈现精准直链跳转与复制按钮；客户端检更失败时明确呈现「离线」而非误报「已是最新」。

### Requirement: Enterprise Non-CAS Document Library Navigation & Workspace Isolation
The navigation bar MUST expose a `企业法规库` (`enterprise-docs`) workspace tab allowing users to store, browse, search, import local files, and edit non-CAS compliance documents (such as conflict minerals declarations, guarantee letters, and customer specifications) stored privately inside the active user workspace directory.

#### Scenario: User creates, edits, imports, and searches enterprise compliance documents
- **WHEN** a user opens `企业法规库` and creates a structured compliance document or imports a local file
- **THEN** the document and optional original attachment are persisted inside the active workspace's isolated `enterprise_docs/` folder without modifying the 5 SQLite tables
- **AND** the user can filter by category, search by keyword, edit metadata and content inline, open the original attachment, or delete the document.

### Requirement: In-App Office Preview and Editing for Enterprise Documents
The `企业法规库` workspace MUST render embedded previews for `.pdf`, `.docx`, `.xlsx`/`.xls`, and `.zip` attachments and MUST support in-app editing with atomic write-back for `.docx` and `.xlsx` files inside the active isolated workspace.

#### Scenario: User previews PDF and edits Excel/Word attachments in-app
- **WHEN** a user selects an enterprise document with a `.pdf`, `.docx`, `.xlsx`, `.xls`, or `.zip` attachment
- **THEN** the right pane renders the document inline without leaving the app
- **AND** editing cells in `.xlsx` or text in `.docx` and saving persists the updated file back to the workspace's isolated `enterprise_docs/attachments/` directory.

### Requirement: Legacy Word Document Preview and Compact Zoomable Reader
The Enterprise Compliance Document Library (`企业法规库`) SHALL support in-app preview and editing for legacy `.doc` files via magic-byte sniffing, cached silent local conversion to `.docx`, and a pure-Rust offline text fallback on machines without Office installed, and SHALL present all document previews inside a compact single-bar reader header with interactive zoom controls (`-`, `%` reset, `+`, fit-width, and `Ctrl + Wheel`).

#### Scenario: Legacy `.doc` files preview and edit seamlessly inside the compact zoomable reader
- **WHEN** the user selects a legacy `.doc` document in `企业法规库`
- **THEN** the application renders a high-fidelity preview via cached silent local conversion (or falls back to pure-Rust offline text extraction on bare machines), provides a single compact top control bar with convenient zoom controls, and upgrades the saved file to `.docx` when edited in-app.

### Requirement: Peer Primary Navigation Module for Name-to-CAS Lookup
The desktop application SHALL provide a top-level primary navigation module `名称查 CAS` peer to `合规筛查`, offering instant offline ranked search over the local CAS catalog (Chinese name, English name, and industry abbreviations), controlled-regulation hit counts, batch name-to-CAS resolution, online authoritative lookup fallback (PubChem / Wikidata) with local caching, and one-click handoff into the compliance screening input table.

#### Scenario: Searching by Chinese name or industry abbreviation and sending to compliance check
- **WHEN** the user switches to `名称查 CAS` in the primary navigation bar and enters a chemical name or abbreviation (single or batch)
- **THEN** the application returns ranked CAS matches with controlled-regulation counts, allows online authoritative fallback if unmatched offline, and lets the user send selected CAS numbers directly into `合规筛查` for testing.

### Requirement: Stateless Web Screening Shell Isolation
When running in Web edition runtime (`!isTauri() || VITE_APP_MODE === "web"`), the application SHALL expose ONLY the CAS Input & Compliance Report workflow (`CAS 输入与核查报告`) and SHALL omit sidebar/navigation access to Project Records (`records`), Regulation Library Manager (`regulations`), Enterprise Docs (`enterprise-docs`), CAS Lookup (`cas-lookup`), Desktop Updater (`UpdateCenterModal`), and project archiving controls.

#### Scenario: Browser visitor opens Web edition
- **GIVEN** the production Web bundle served by `chemshield_api serve --web-dir dist-web`
- **WHEN** a user visits the Web portal root URL in a browser
- **THEN** only the CAS screening workspace (`ChemShield` Web screening header + CAS input/batch/file parser + regulation/scenario picker + compliance report & export) is rendered, and no desktop-only tabs or project archive actions appear

### Requirement: Desktop Settings Modal Trigger and Internal Navigation Isolation
In Desktop runtime (`!isWebOnlyMode()`), the workspace top bar SHALL provide a **"设置"** trigger opening an independent modal dialog (`SettingsModal`) containing an extensible internal navigation bar (starting with **"Web 服务"**). In Web screening runtime (`isWebOnlyMode() === true`), neither the Settings trigger nor the Settings modal SHALL be rendered.

#### Scenario: User opens Settings modal in Desktop without exposing it in Web
- **GIVEN** the user opens Desktop `ChemShield.exe`
- **WHEN** clicking the **"设置"** button in the top right slot
- **THEN** the independent Settings modal opens with an internal navigation bar selecting **"Web 服务"** by default, while browser Web visitors never see the trigger or modal
