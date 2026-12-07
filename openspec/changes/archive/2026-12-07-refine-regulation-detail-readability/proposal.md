# Change: Refine Detail Page F-Pattern Information Hierarchy and Plain-Language Profiles

## Why
当前第二页（完整管控清单）的信息排布存在明显视觉割裂与阅读阻力：基础身份分散在右上角悬浮串、标题下超长 `·` 拼接行和底部灰字三处；说明卡片采用大框套 5 个独立小方盒，边框噪音重、2×2 分栏破坏垂直扫视；组别横条突出展示 `ELM_CD` 等内部技术编码干扰业务阅读；同时说明文案偏向公文长句和括号嵌套，不够通俗直观。本次从用户视觉动线与可读性出发，全面收敛信息结构与重塑通俗化表达。

## What Changes
- **第二页视觉层级重构（`src/components/RegulationDetailView.tsx`、`src/styles/tokens.css`）**：
  - **顶部返回栏减噪**：左侧保留 `← 返回法规库`，右侧收敛为简洁统计（`共 N 类 · M 条 · 更新 YYYY-MM-DD`），把 `国家` 与 `行业` 归并回主标题身份行。
  - **法规档案去框与 F 型对齐**：主标题旁紧凑并排 `状态`、`国家`、`行业` 三项短标识与 `收起/展开说明` 开关；副行只放浅色英文全称；紧接单行结构化键值槽展示 `标准号 / 发布机构 / 实施时间`（不再用长串 `·` 拼接）；下方 5 项合规说明彻底去掉嵌套内方盒，改用「左侧固定短标签（`适用情况`、`管什么`、`限值要求`、`例外豁免`、`怎么算/测`） + 右侧横排内容」的轻分隔线清单。
  - **下方清单区减噪对齐**：组别横条移除显眼的内部 `ELM_*` / `GRP_*` 代码方框（移至悬停提示），保持 `序号 + 中文组名` 干净左对齐与右端限值/条目列对齐。
- **L1 标杆数据包文案通俗化重写（`schemas/regulations/eu_rohs.json`、`schemas/regulations/cn_rohs.json`、`output/compliance.db`）**：
  - 保留严格结构化字段键，将 `version` 与 `profile` 各项改写为直白短句与清晰数字（去掉冗长公文腔与多余括号堆砌），重导刷新 `output/compliance.db`。

## Impact
- Affected specs: `regulation-library`、`regulation-pack-standard`
- Affected code/data: `src/components/RegulationDetailView.tsx`、`src/styles/tokens.css`、`schemas/regulations/eu_rohs.json`、`schemas/regulations/cn_rohs.json`、`output/compliance.db`（Rust 代码与 SQLite 表结构零改动）
