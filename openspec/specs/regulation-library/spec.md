# regulation-library Specification

## Purpose
定义桌面端「法规库」二级页签的双区交互布局、动态聚合的筛选/分类/搜索机制、通栏横条摘要字段约束以及前后端只读查询契约。

## Requirements

### Requirement: 法规库筛选分类与搜索动态聚合
The regulation library page MUST render a top control zone providing keyword search, country/region filtering, and industry classification tabs whose selectable options are derived dynamically from persisted SQLite regulation metadata without hardcoded country or industry lists.

#### Scenario: 多维筛选分类与关键词实时联动
- **WHEN** 用户在「法规库」顶部输入关键词，或点击国家/地区筛选项与行业分类标签，并调用 `list_regulations`
- **THEN** 前端请求后端 `list_regulations` 组合过滤并返回匹配法规与完整动态维度列表，界面仅保留同时满足条件的法规横条，且点击重置可一键恢复全部列表。

### Requirement: 法律法规通栏横条摘要分布与高亮态
The regulation library page MUST display matched regulations below the control zone as stacked full-width horizontal strips, MUST restrict displayed strip metadata strictly to summary attributes (`序号`, `法律法规名称`, `国家`, `行业`, `更新时间`, `总条目`), and MUST navigate directly to the dedicated regulation detail inventory page when the user clicks any regulation strip.

#### Scenario: 横条摘要字段呈现与点击选中高亮
- **WHEN** 数据库已导入 `EU_ROHS`（`111` 项规则、`电子电器`、`updated_at`）与 `CN_ROHS`（`111` 项规则、`电子电器`、`updated_at`）或其他外部法规包
- **THEN** 每部法规占一条独立通栏横条，按顺序呈现 `01/02…` 序号、法规名称、国家、行业、最近更新时间与总条目数（`111`），点击任意横条呈现视觉反馈并直接切换进入该法规对应的独立管控清单页。

### Requirement: 第二页独立管控清单详情页与返回导航
Clicking a regulation strip MUST transition the workspace into a dedicated detail page featuring a concise top navigation bar (`← 返回` paired with compact summary stats), a clean de-boxed F-pattern regulation profile card (title row with `status`, `country_region`, `industry`, and collapse toggle; subtitle with `name_en`; compact metadata slots for `version`, `authority`, and `effective_date`; and aligned single-column left-label rows for `适用情况`, `管什么`, `限值要求`, `例外豁免`, and `怎么算/测` collapsed by default until toggled open via `详情`), dynamic group/mode/keyword filtering, view mode switching (`分组` / `平铺`), and the complete controlled substance/rule inventory.

#### Scenario: 进入独立页查阅完整管控清单并筛选返回
- **WHEN** 用户点击列表中的某条法规进入第二页，检查顶部默认收起态、点击展开或收起法规说明区、按所属管控组别/管控模式或 CAS/物质名称关键词筛选、或切换视图并点击 `← 返回`
- **THEN** 首次进入第二页与切换法规时，法规详细说明默认收起以突显核心管控清单，点击「详情」可按需展开五项通俗说明；同时支持分组折叠/展开、平铺切换与一键返回第一页法规列表视图。

### Requirement: 按管控组别折叠展开与检索自动定位
In grouped mode (the default view mode on entering the detail page), the detail view MUST group returned rules dynamically by `group_code` (placing ungrouped rules into a fallback group), MUST start collapsed by default with `全部展开` / `全部收起` controls, MUST keep group headers uncluttered by omitting prominent internal group code chips, and MUST automatically expand matched groups whenever a group, mode, or keyword filter is active.

#### Scenario: 默认折叠总览、逐组展开及搜索自动展开
- **WHEN** 用户进入第二页查看含多组别规则（如 `EU_ROHS` / `CN_ROHS` 10 组共 111 条）或含无组别条目的法规，点击组头、切换全部展开或输入筛选条件
- **THEN** 初始默认全部折叠并在组头整洁展示序号、组别名称、一致限值摘要与条目数（内部编码退至悬停提示）；点击组头或操作 `全部展开` 可独立或批量切换 `aria-expanded` 展开明细；一旦存在激活的关键词或条件筛选，命中组别自动展开定位结果。

### Requirement: 多行业标准高频法规扩展与可读性门禁合规
The regulation library MUST cleanly ingest and index the expanded L1 regulation pack families—covering German `AfPS GS 2019:01 PAK`, `EU POPs ((EU) 2019/1021)`, US `TSCA Section 6(h) PBT` & `California Prop 65` priority industrial chemicals, Chinese mandatory hazardous-substance standards (`GB 30981` / `GB 33372` / `GB 38507`), `ZDHC MRSL v3.1`, and `HSF-001`—using standardized `regulation-pack.schema.json` manifests, human-readable natural Chinese descriptions passing `check_pack_readability.py`, valid CAS check digits, and `manifest.json` integrity hashes without modifying L2 core evaluation logic.

#### Scenario: 批量导入扩展法规包并执行跨行业合规筛查
- **WHEN** 运行法规导入、清单完整性校验、可读性静态门禁以及全法规合规核查与动态国家/行业过滤
- **THEN** 全部新增法规包零核心改码通过 `regulation_pack_tests` 幂等导入、`generate_manifest.py --check` 与 `check_pack_readability.py`，并在桌面「法规库」与多法规勾选弹窗中按国家与行业动态呈现。
