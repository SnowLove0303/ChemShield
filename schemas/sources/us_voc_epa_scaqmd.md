# 美国 EPA 与加州 SCAQMD 水性涂料/胶粘剂 VOC 法规（US_VOC_EPA_SCAQMD）权威法规源文件

## 法规元数据与官方出处

- **法规编码**：`US_VOC_EPA_SCAQMD`
- **中文名称**：美国 EPA 与加州 SCAQMD 水性涂料/胶粘剂 VOC 法规
- **英文名称**：US EPA 40 CFR Part 59 & California SCAQMD Rule 1113 / 1168
- **适用国家/地区**：北美洲
- **适用行业**：涂料与水性材料,胶粘剂与油墨
- **当前版本**：40 CFR 59 + SCAQMD Rule 1113/1168 (2024)
- **发布/主管机构**：美国环保署及加州南岸空气质量管理局（SCAQMD）
- **生效状态**：强制生效（SCAQMD 为北美最严标杆，达标即满足全美绝大多数州）（生效日期：现行强制版本（含 2023–2024 PCBTF/t-BAC 淘汰修订））
- **官方出处**：40 CFR Part 59 Subpart D; SCAQMD Rule 1113 (Architectural Coatings) & Rule 1168 (Adhesives & Sealants)
- **核算/测试方法**：按美国联邦第 24 号方法测定扣水扣豁免溶剂后施工态 VOC（g/L）。
- **豁免总则**：美国联邦豁免丙酮、碳酸二甲酯（DMC）等光化学惰性溶剂，但加州 SCAQMD 已逐步取消 PCBTF 与乙酸叔丁酯（t-BAC）豁免。

## 逐组条目与限制条件全量索引（共 2 组，10 条规则）

### SCAQMD Rule 1113 / 1168 施工态 VOC 限值（g/L） (`GRP_USVOC_SCAQMD_LIMITS`)
- **规则数量**：4 条 | **规则模式**：BLACKLIST | **管控类型**：LIMIT
- **数值限值**：100 g/L, 275 g/L, 50 g/L
- **代表物质 CAS**：METRIC:SCAQMD_1113_ARCH(加州建筑平光/非平光/地坪涂料 VOC, METRIC:SCAQMD_1113_IM(加州工业维护涂料（IM）VOC, METRIC:SCAQMD_1113_WOOD(加州木器涂料 VOC, METRIC:SCAQMD_1168_ADH(加州通用/木工/建筑胶粘剂 VOC
- **条款细则与适用条件**：
  - SCAQMD Rule 1113：平光漆、非平光漆及地坪涂料扣水后施工态 VOC ≤ 50 g/L
  - SCAQMD Rule 1113：工业维护涂料施工态 VOC ≤ 100 g/L（美国联邦 40 CFR 59 为 ≤ 450 g/L）
  - SCAQMD Rule 1113：木器面漆/清漆施工态 VOC ≤ 275 g/L（水性体系建议 ≤ 100 g/L）
  - SCAQMD Rule 1168：室内地毯/木材/多功能建筑胶粘剂施工态 VOC ≤ 50 g/L（部分特种胶 ≤ 100–250 g/L）

### 受禁氯代溶剂与严格管控空气有害溶剂（HAPs） (`GRP_USVOC_PROHIBITED_HAPS`)
- **规则数量**：6 条 | **规则模式**：BLACKLIST, CONDITIONAL | **管控类型**：LIMIT, SCENARIO_BAN, OCCUPATIONAL_CONTROL
- **数值限值**：100 ppm
- **代表物质 CAS**：75-09-2(二氯甲烷, 127-18-4(四氯乙烯, 79-01-6(三氯乙烯, 67-66-3(氯仿（三氯甲烷）, 98-56-6(对氯三氟甲苯（PCBTF）, 872-50-4(N-甲基吡咯烷酮（NMP）
- **条款细则与适用条件**：
  - SCAQMD Rule 1168 及美国联邦 TSCA 第6条：严禁在涂料脱漆剂及胶粘剂中使用（≥ 100 ppm 违规）
  - SCAQMD Rule 1168 禁止含氯化合物（≥ 100 ppm 违规）且美国联邦 TSCA 第6条全面收严淘汰
  - SCAQMD Rule 1168 禁止含氯化合物（≥ 100 ppm 违规）且美国联邦 TSCA 第6条全面禁止
  - SCAQMD Rule 1168 明确禁止作为胶粘剂/密封胶组分（≥ 100 ppm 违规）
  - 加州 SCAQMD Rule 1113/1168 修订案已取消豁免并逐步禁止（致癌风险），出口加州配方须淘汰替换
  - 美国联邦 TSCA 风险管理规则（2024）对 NMP 实施严格浓度上限与职业暴露防护要求（消费品限值及防护要求）
