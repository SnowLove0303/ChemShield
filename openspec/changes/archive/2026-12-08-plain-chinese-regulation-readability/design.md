# Design: 「纯中文 + 普通人一眼看懂」法规文本规范与静态可读性守卫

## 1. 可读性黑名单（L2 自动守卫 `scripts/check_pack_readability.py`）
所有 `schemas/regulations/*.json` 中的 `regulation.profile` 全部字段、`groups[].name_zh` 以及 `rules[].scope` 必须通过以下四项零容忍检查（退出码 0 方可放行）：
1. **禁止导表/迁移遗留词与行号**：`继承`、`原文件`、`源表`、`内容延续`、`第16页`、`同上`、`脚注`、`补录`、`占位`、`伪造`、`家族代表`、`父级`、`单一物质列于`、`#\d+`。
2. **禁止未翻英文短语与实验室方法堆砌**：`Textiles`、`Down-feather`、`Polymer`、`Metal parts`、`Leather`、`Usage ban`、`Usage restriction`、`Goal`、`Entry`、`Annex`、`Appendix`、`Article`、`All\b`、`Headspace`、`TEGEWA`、`CEN/TS`、`ISO `、`ASTM `、`DIN `、`EPA `、`GC-MS`、`LC-MS`、`ICP-`、`BLACKLIST`、`GROUP_SUM`、`CONDITIONAL`、`WHITELIST`、`METRIC:`。
3. **禁止普通人难懂缩写与生僻行业词**：`DNEL`、`ELOC`、`CCA`、`前体物`、`Art\.`。
4. **禁止机器拼接符号**：`profile`、`groups[].name_zh` 与 `rules[].scope` 不得包含竖线 `|` 或中圆点 `·`，统一改用自然中文标点（逗号、顿号、分号、括号）写成人能自然读顺的一句话。

## 2. 全量重修映射设计
- **BSBL (`bsbl.json`)**：
  - 分组名去除冗余英文括号后缀与 `·`（如 `醛类 (Aldehydes)` → `醛类`、`金属及其化合物 (Metals)` → `金属及其化合物`、`全链长氯化石蜡 (SCCP/MCCP/LCCP)` → `氯化石蜡（短/中/长链）`）；
  - `169` 条异常 `scope` 全部改写为自然连贯的中文短句：例如 `纺织品、羽绒、塑料及金属部件中的中链氯化石蜡类`、`纺织品、羽绒、塑料及金属部件中的长链氯化石蜡类`、`氯化苯与氯化甲苯类（按组内总和限值管控）`、`仅限粉末酶制剂禁用，所有酶总和不超过 1000 ppm`、`靛蓝含量达到 30% 的染料制剂放宽至 2000 ppm` 等；涉及检测仪器方法名或 `原文件列两个 CAS` 等无业务信息碎片统一归简为 `所有产品通用`（同一 CAS 存在不同限值档或形态差异时用括号自然说明，如 `所有产品通用（0.025 ppm 单品限值）`、`所有产品通用（0.25 ppm 总限值）`，确保零重复键且不含任何 `·`）。
- **EU REACH SVHC (`eu_reach_svhc.json`)**：
  - 4 个分组改为纯中文大白话（去除 `CMR`/`PBT/vPvB`/`ED`/`ELOC` 缩写）；
  - `344` 条 `scope` 全部改写为自然中文短句（例如：`干扰环境内分泌（高关注清单第170项）`、`同级高关注危害物质类（高关注清单第199项）`），零 `#170`、`ELOC`、`家族代表` 与 `·`。
- **EU REACH Annex XVII (`eu_reach_annex_xvii.json`)**：
  - 32 个分组名与 `3,755` 条 `scope`、`profile` 全量改写为流畅自然中文（无 `Entry XX`、无 `|`、无 `·`，如：`所有制品中的三取代有机锡，按锡元素计（第20条）`、`工业聚氨酯、胶粘剂与涂料，单体含量达 0.1% 须完成安全培训（第74条）`、`工业用 NMP 溶剂，含量超 0.3% 须满足工人安全防护限值（第71条）`、`油漆与涂料用途禁止，其余用途可用（第16条）`、`防腐浸渍木材及防污杀菌与水处理用途（第19条）`）。
- **EU RoHS / 中国 RoHS (`eu_rohs.json`, `cn_rohs.json`)**：
  - 将 `特定灯具豁免见Annex III` 等残留 `Annex III` 改写为规范中文（中国 RoHS 用 `见中国 RoHS 例外豁免清单`，欧盟 RoHS 用 `特定玻璃/陶瓷/灯具见欧盟 RoHS 例外清单`）；并清理 `同系物` 为 `多溴联苯同类总和` / `多溴二苯醚同类总和`。
