#!/usr/bin/env python3
"""Clean vague rules across L1 packs and build 12 authoritative Markdown source documents."""

from __future__ import annotations

import json
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REG_DIR = ROOT / "schemas" / "regulations"
SRC_DIR = ROOT / "schemas" / "sources"


# HSF-001 per-group authoritative thresholds & control modes (eliminates vague boilerplate)
HSF_001_GROUP_POLICY: dict[str, dict] = {
    "GRP_HSF001_01": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 100.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "镉及镉化合物：均质材料限值 ≤ 100 ppm（0.01% w/w，以镉计，对齐 EU/CN RoHS；客户规格另有加严时以客户协议为准）",
    },
    "GRP_HSF001_02": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "铅及铅化合物：均质材料限值 ≤ 1000 ppm（0.1% w/w，以铅计，对齐 EU/CN RoHS；豁免项对照 RoHS 附录 III）",
    },
    "GRP_HSF001_03": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "汞及汞化合物：均质材料限值 ≤ 1000 ppm（0.1% w/w，以汞计，对齐 EU/CN RoHS）",
    },
    "GRP_HSF001_04": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "六价铬化合物：均质材料限值 ≤ 1000 ppm（0.1% w/w，以 Cr(VI) 计，对齐 EU/CN RoHS）",
    },
    "GRP_HSF001_05": {
        "rule_mode": "CONDITIONAL",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "SCENARIO_BAN",
        "applicable_tags": ["contact:skin_contact"],
        "scope": "镍及镍化合物：仅限直接且长期接触皮肤的金属或涂层部件受控（镍释放量 ≤ 0.5 ug/cm2/周，对齐 REACH 附录 XVII 第27条）；非皮肤接触部件免控",
    },
    "GRP_HSF001_06": {
        "rule_mode": "BLACKLIST",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "砷及砷化合物：电子供应链均质材料管控限值 ≤ 1000 ppm（半导体晶圆及光学玻璃豁免项以客户规格为准）",
    },
    "GRP_HSF001_07": {
        "rule_mode": "BLACKLIST",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "铍及铍化合物：电子供应链均质材料管控限值 ≤ 1000 ppm（铍铜弹性接触件豁免项须对照客户规格确认）",
    },
    "GRP_HSF001_08": {
        "rule_mode": "BLACKLIST",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "锑及锑化合物：电子供应链无卤/阻燃协效剂管控参考限值 ≤ 1000 ppm（以三氧化二锑/锑计，低烟无卤物料不得刻意添加）",
    },
    "GRP_HSF001_09": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "多溴联苯（PBB）：均质材料限值 ≤ 1000 ppm（0.1% w/w，对齐 EU/CN RoHS；且须符合无卤 Br ≤ 900 ppm）",
    },
    "GRP_HSF001_10": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "多溴联苯醚（PBDE）：均质材料限值 ≤ 1000 ppm（0.1% w/w，对齐 EU/CN RoHS；且十溴联苯醚须满足 POPs 限值）",
    },
    "GRP_HSF001_11": {
        "rule_mode": "BLACKLIST",
        "limit_value": 900.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "四溴双酚A（TBBPA）：无卤管控限值 Br ≤ 900 ppm 且 Cl+Br ≤ 1500 ppm（依据 IEC 61249-2-21 / JPCA-ES-01）",
    },
    "GRP_HSF001_12": {
        "rule_mode": "BLACKLIST",
        "limit_value": 100.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "六溴环十二烷（HBCDD）：禁止刻意添加，非刻意痕迹限值 ≤ 100 ppm（对齐欧盟 POPs (EU) 2019/1021）",
    },
    "GRP_HSF001_13": {
        "rule_mode": "BLACKLIST",
        "limit_value": 900.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "其他有机溴化合物：无卤管控限值 Br ≤ 900 ppm 且 Cl+Br ≤ 1500 ppm（依据 IEC 61249-2-21）",
    },
    "GRP_HSF001_14": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "多氯联苯（PCB）：全面禁用，不得刻意添加，检出即不符合（对齐欧盟 POPs 及全球禁令）",
    },
    "GRP_HSF001_15": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "多氯化萘（PCN）：全面禁用，不得刻意添加，检出即不符合（对齐欧盟 POPs 附录 I）",
    },
    "GRP_HSF001_16": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "多氯三联苯（PCT）：全面禁用，不得刻意添加，检出即不符合（对齐 REACH 附录 XVII 第1条）",
    },
    "GRP_HSF001_17": {
        "rule_mode": "BLACKLIST",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "氯化石蜡（CP）：短链氯化石蜡（SCCP）禁止刻意添加，均质材料限值 ≤ 1000 ppm（且无卤物料须满足 Cl ≤ 900 ppm）",
    },
    "GRP_HSF001_18": {
        "rule_mode": "BLACKLIST",
        "limit_value": 900.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "PVC 及 PVC 混合物：无卤管控限值 Cl ≤ 900 ppm 且 Cl+Br ≤ 1500 ppm（无卤产品禁止刻意使用 PVC）",
    },
    "GRP_HSF001_19": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "双(氯甲基)醚：全面禁用强致癌物质，不得刻意添加，检出即不符合",
    },
    "GRP_HSF001_20": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "氯丹类：全面禁用持久性有机污染物，不得刻意添加，检出即不符合（对齐欧盟 POPs）",
    },
    "GRP_HSF001_21": {
        "rule_mode": "BLACKLIST",
        "limit_value": 900.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "氯化烃：无卤及臭氧消耗/受控溶剂管控限值 Cl ≤ 900 ppm（四氯化碳、三氯乙烯等禁止刻意添加）",
    },
    "GRP_HSF001_22": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "六氯环己烷（HCH/林丹）：全面禁用持久性有机污染物，不得刻意添加，检出即不符合",
    },
    "GRP_HSF001_23": {
        "rule_mode": "BLACKLIST",
        "limit_value": 900.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "其他有机氯化合物：无卤管控限值 Cl ≤ 900 ppm 且 Cl+Br ≤ 1500 ppm（依据 IEC 61249-2-21）",
    },
    "GRP_HSF001_24": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "有机锡化合物（TBT）：均质材料限值 ≤ 1000 ppm（0.1% w/w，以锡计，对齐 REACH 附录 XVII 第20条）",
    },
    "GRP_HSF001_25": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "有机锡化合物（TPT）：均质材料限值 ≤ 1000 ppm（0.1% w/w，以锡计，对齐 REACH 附录 XVII 第20条）",
    },
    "GRP_HSF001_26": {
        "rule_mode": "GROUP_SUM",
        "limit_value": 1000.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": [],
        "scope": "氧化三丁基锡（TBTO）：均质材料限值 ≤ 1000 ppm（0.1% w/w，以锡计，禁止刻意添加）",
    },
    "GRP_HSF001_27": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "UV-320（2-(2H-苯并三唑-2-基)-4,6-二叔丁基苯酚）：全面禁用物质，不得刻意添加，检出即不符合（日本化审法第一类特定化学物质）",
    },
    "GRP_HSF001_28": {
        "rule_mode": "BLACKLIST",
        "limit_value": None,
        "limit_unit": "ppm",
        "control_type": "BAN",
        "applicable_tags": [],
        "scope": "石棉：全面禁用，不得刻意添加，检出即不符合（对齐 REACH 附录 XVII 第6条）",
    },
    "GRP_HSF001_29": {
        "rule_mode": "BLACKLIST",
        "limit_value": 30.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": ["contact:skin_contact"],
        "scope": "偶氮化合物及特定致癌芳香胺：接触皮肤的纺织/皮革及涂层部件限值 ≤ 30 ppm（对齐 REACH 附录 XVII 第43条）",
    },
    "GRP_HSF001_30": {
        "rule_mode": "BLACKLIST",
        "limit_value": 75.0,
        "limit_unit": "ppm",
        "control_type": "LIMIT",
        "applicable_tags": ["contact:skin_contact"],
        "scope": "甲醛：接触皮肤材料游离甲醛限值 ≤ 75 ppm（木制品/涂料另须满足对应释放量国家标准）",
    },
}


def clean_packs() -> None:
    # 1. Clean HSF_001 all 171 rules
    hsf_path = REG_DIR / "hsf_001.json"
    hsf = json.loads(hsf_path.read_text(encoding="utf-8"))
    hsf["regulation"]["profile"]["core_requirements"] = (
        "按30类有害物质明确分级管控：全面禁用组（石棉、PCB、PCN、PCT、氯丹、HCH、UV-320、双(氯甲基)醚）检出即不符合；"
        "RoHS 重金属/阻燃剂执行均质材料限值（Cd ≤ 100 ppm，Pb/Hg/Cr(VI)/PBB/PBDE ≤ 1000 ppm）；"
        "无卤管控项执行 Cl ≤ 900 ppm、Br ≤ 900 ppm 且 Cl+Br ≤ 1500 ppm；有机锡 ≤ 1000 ppm，偶氮 ≤ 30 ppm，甲醛 ≤ 75 ppm。"
    )
    updated_hsf = 0
    for r in hsf["rules"]:
        policy = HSF_001_GROUP_POLICY.get(r.get("group_code") or "")
        if not policy:
            continue
        r["rule_mode"] = policy["rule_mode"]
        r["limit_value"] = policy["limit_value"]
        r["limit_unit"] = policy["limit_unit"]
        r["control_type"] = policy["control_type"]
        r["applicable_tags"] = list(policy["applicable_tags"])
        r["scope"] = policy["scope"]
        updated_hsf += 1
    with hsf_path.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(hsf, ensure_ascii=False, indent=2) + "\n")
    print(f"Cleaned HSF_001: {updated_hsf} rules updated with explicit thresholds/bans.")

    # 2. Ensure null-limit BLACKLIST rules in BSBL & US_TSCA_PBT carry explicit control_type="BAN"
    for fname in ("bsbl.json", "us_tsca_pbt.json"):
        p = REG_DIR / fname
        d = json.loads(p.read_text(encoding="utf-8"))
        changed = 0
        for r in d["rules"]:
            if r.get("rule_mode") == "BLACKLIST" and r.get("limit_value") is None and not r.get("control_type"):
                r["control_type"] = "BAN"
                changed += 1
        if changed:
            with p.open("w", encoding="utf-8", newline="\n") as fh:
                fh.write(json.dumps(d, ensure_ascii=False, indent=2) + "\n")
            print(f"Updated {fname}: {changed} null-limit BLACKLIST rules tagged control_type=BAN.")


AUTHORITATIVE_PREAMBLES: dict[str, str] = {
    "EU_ROHS": """# EU RoHS 指令 2011/65/EU 及 (EU) 2015/863 权威条款与豁免源文件

## 1. 法规依据与适用范围
- **核心法规**：Directive 2011/65/EU of the European Parliament and of the Council of 8 June 2011 on the restriction of the use of certain hazardous substances in electrical and electronic equipment (recast)，以及修订指令 Commission Delegated Directive (EU) 2015/863（新增 4 项邻苯二甲酸酯）。
- **适用产品**：投放欧盟市场的电子电气设备（EEE，第 1–11 类，含电缆、备件及内部涂层/油墨/胶粘剂/塑胶部件）。
- **核算基准**：**均质材料（Homogeneous Material）**——无法通过机械手段拆分为不同材料的单一均匀材质（如基材、底漆、面漆、镀层、焊锡、油墨层须分别按均质材料独立核算）。

## 2. 附录 II（Annex II）10 项受限物质法定限值
| 序号 | 物质名称 | 最大允许浓度（均质材料，质量分数） | 换算 ppm | 典型检测标准 |
|---|---|---|---|---|
| 1 | 铅（Pb） | 0.1% | 1000 ppm | IEC 62321-4 / -5 |
| 2 | 汞（Hg） | 0.1% | 1000 ppm | IEC 62321-4 |
| 3 | 镉（Cd） | 0.01% | 100 ppm | IEC 62321-5 |
| 4 | 六价铬（Cr(VI)） | 0.1% | 1000 ppm | IEC 62321-7-1 / -7-2 |
| 5 | 多溴联苯（PBB） | 0.1% | 1000 ppm | IEC 62321-6 |
| 6 | 多溴二苯醚（PBDE） | 0.1% | 1000 ppm | IEC 62321-6 |
| 7 | 邻苯二甲酸二(2-乙基己基)酯（DEHP） | 0.1% | 1000 ppm | IEC 62321-8 |
| 8 | 邻苯二甲酸丁苄酯（BBP） | 0.1% | 1000 ppm | IEC 62321-8 |
| 9 | 邻苯二甲酸二丁酯（DBP） | 0.1% | 1000 ppm | IEC 62321-8 |
| 10 | 邻苯二甲酸二异丁酯（DIBP） | 0.1% | 1000 ppm | IEC 62321-8 |

## 3. 附录 III（Annex III）高频关键豁免条款（供情境复核）
- **6(a)-I**：机加工用钢及镀锌钢合金元素中的铅，最高 0.35% w/w。
- **6(b)-I / 6(b)-II**：铝合金中的铅（回收含铅铝废料或机加工用途），最高 0.4% w/w。
- **6(c)**：铜合金中的铅，最高 4% w/w。
- **7(a)**：高温融化型焊料中的铅（铅含量 ≥ 85% 的铅基合金）。
- **7(c)-I**：电子电气元器件玻璃或陶瓷（除电容器介电陶瓷外）中的铅，或玻璃/陶瓷基体化合物中的铅。
- **注意**：豁免仅适用于明确列名的元器件/合金材料；**涂料、油墨、胶粘剂、常规塑胶外壳原则上无铅/镉/邻苯通用豁免**。

## 4. Agent MCP 情境判定指引
1. 若输入为涂料/油墨/胶粘剂配方：须核算**固化后干膜**中各受限物质浓度（溶剂挥发后，干膜中固相物质占比 = 湿配方占比 / 固含量），不可仅以湿态含量误判合规。
2. 若命中 Pb/Cd/Hg/Cr(VI) 化合物：按目标重金属元素当量折算至均质材料质量占比。
3. 超过限值即直接判 **不符合**；金属/陶瓷元器件超铅时再结合上述附录 III 豁免号核查有效期。
""",
    "CN_ROHS": """# 中国 RoHS（工信部第32号令 + GB/T 26572-2011 及第1号修改单）权威条文源文件

## 1. 法规与标准体系
- **核心规章**：《电器电子产品有害物质限制使用管理办法》（工信部等八部门联合令第 32 号，2016-07-01 施行）。
- **限值标准**：GB/T 26572-2011《电子电气产品中限用物质的限量要求》及 **2024 年第 1 号修改单**（GB/T 26572-2011/XG1-2024，2026-01-01 实施，正式纳入 DEHP/BBP/DBP/DIBP 四项邻苯，实现与 EU RoHS 10 项全面对齐）。
- **标识标准**：SJ/T 11364-2024《电器电子产品有害物质限制使用标识要求》（绿色 e 标志 vs 橙色环保使用期限数字标志 + 有害物质含量表）。
- **检测标准**：GB/T 39560 系列（等同采用 IEC 62321 系列）。

## 2. 限值要求与“两步走”合格评定机制
- **限值**：与 EU RoHS 10 项一致（Cd ≤ 0.01% / 100 ppm；其余 9 项 ≤ 0.1% / 1000 ppm，按均质材料计算）。
- **第一步（全覆盖信息披露）**：所有在中国境内销售的电器电子产品均须按 SJ/T 11364 标注环保标志与有害物质名称及含量表（未超限标“○”，超限标“×”）。
- **第二步（达标管理目录强制达标）**：列入《电器电子产品有害物质限制使用达标管理目录》的产品（如冰箱、空调、洗衣机、微型计算机、打印机、监视器、手机、电话单机等 12 类）除满足例外清单外，**严禁超限**，且须完成国推自愿性认证或自我声明并上传公共服务平台。

## 3. Agent MCP 情境判定指引
- 判定产品是否属于达标管理目录 + 是否落入《达标管理目录限用物质应用例外清单》；若不属于例外清单且超限，则对目录产品判**不符合**，对非目录产品须明确提醒**须标“×”并履行 SJ/T 11364 披露义务**。
""",
    "EU_REACH_SVHC": """# EU REACH 法规第33条/第7(2)条与 SVHC 候选清单（253项）权威合规源文件

## 1. 法规依据
- **Regulation (EC) No 1907/2006 (REACH)**：
  - **Article 57 & 59**：高度关注物质（SVHC：CMR 1A/1B、PBT/vPvB、同等关注度如内分泌干扰物）列入授权候选清单（Candidate List）。本库已覆盖至第 36 批（253 项清单条目）。
  - **Article 33（供应链信息传递义务）**：物品（Article）中任意 SVHC 浓度 **> 0.1% w/w（1000 ppm）** 时，供应商必须向工业/专业下游接收方提供安全使用信息（至少包含物质名称），并在消费者提出请求后 **45 日内**免费提供。
  - **Article 7(2)（ECHA 通报义务）**：物品中 SVHC 浓度 > 0.1% w/w **且**该物质在所有物品中的年出口/生产总量 **> 1 吨/年**时，须向 ECHA 提交物品通报（除非已针对该用途完成注册或可排除暴露）。
  - **Waste Framework Directive Art. 9(1)(i)（SCIP 数据库通报）**：自 2021-01-05 起，投放欧盟市场的物品若含任一 SVHC > 0.1% w/w，必须向 ECHA **SCIP 数据库**提交数据。

## 2. “Once an Article, Always an Article”（O5A）核心核算原则
- 依据欧盟法院 C-106/14 判决，复杂产品（由多个零件组装而成）的 **0.1% w/w 阈值必须按最小独立物品（Component Article）分别计算**，不能用整机总重量稀释！
- 对于**化学混合物（如湿态涂料、油墨、胶粘剂）**：SVHC ≥ 0.1% w/w 时须在 **SDS 第 3 节**如实披露；涂覆固化到基材形成物品涂层后，按涂层/部件重量评估是否触发 Article 33 与 SCIP。

## 3. Agent MCP 情境判定指引
- SVHC 超过 1000 ppm **本身不等于立即禁售**（除非同时列入 REACH 附录 XIV 授权清单或附录 XVII 限制清单），但**强制触发**三项法定义务：① 供应链 Article 33 告知 / SDS 披露；② ECHA SCIP 通报；③ 满足 >1 吨/年时的 Article 7(2) 通报。
""",
    "EU_REACH_ANNEX_XVII": """# EU REACH 附录 XVII（Regulation (EC) No 1907/2006 Annex XVII）权威条款源文件

## 1. 法规地位与结构
- **法规依据**：Regulation (EC) No 1907/2006 Annex XVII（关于某些危险物质、混合物和物品的制造、投放市场和使用的限制）。
- **核心特征**：附录 XVII 是欧盟最严厉的**法定禁限令集合**，每一条（Entry 1 至 Entry 79+）均独立规定了：① 受控物质/物质组；② 明确适用的产品形态（物质/混合物/物品）或使用场景（消费品、工业喷涂、接触皮肤、儿童玩具、油漆/胶粘剂等）；③ 具体质量分数限值或全面禁用要求；④ 明确的豁免条款与过渡期。

## 2. 高频涂料/化工/消费品核心条款速查（供 Agent MCP 精判）
- **Entry 5（苯）**：物质或混合物中 ≥ 0.1% w/w 禁止投放市场或使用（燃料及工业密闭工艺豁免）。
- **Entry 6（石棉纤维）**：全面禁止制造、投放市场与使用。
- **Entry 20（有机锡化合物）**：三取代有机锡（TBT/TPT）物品中以锡计 > 0.1% 禁用；DBT 消费品混合物/物品 > 0.1% 禁用；DOT 特定消费品 > 0.1% 禁用。
- **Entry 23（镉及其化合物）**：塑料、油漆/涂料（HS 3208/3209，水性/溶剂型均受控，含锌漆 < 0.1%，常规漆 < 0.01%）、金属镀层与首饰严格限值。
- **Entry 27（镍及其化合物）**：直接且长期接触皮肤的物品镍释放量 ≤ 0.5 ug/cm2/周（穿刺件 ≤ 0.2 ug/cm2/周）。
- **Entry 28–30（CMR 1A/1B 物质）**：列入 CLP 附录 VI 的 CMR 1A/1B 物质达到对应浓度限值（通常 0.1% 或 0.3% 或 SCL）时，**禁止向普通公众（消费者）销售**，工业/专业用途须标“仅供专业用户使用”。
- **Entry 43（偶氮染料）**：接触皮肤的纺织品/皮革中可分解 22 种致癌芳香胺 ≤ 30 ppm。
- **Entry 48（甲苯）**：面向普通公众的胶粘剂或喷漆中 ≥ 0.1% w/w 禁用。
- **Entry 50（多环芳烃 PAHs）**：消费品直接长期接触皮肤的橡胶/塑料部件 8 项 PAH 单项 ≤ 1 ppm（儿童玩具/护理品 ≤ 0.5 ppm）。
- **Entry 51–52（邻苯二甲酸酯）**：DEHP/DBP/BBP/DIBP 在塑化材料中单项或总和 ≥ 0.1% w/w 禁用（覆盖所有消费品/室内物品）；DINP/DIDP/DNOP 在可入口儿童玩具/护理品中 ≥ 0.1% 禁用。
- **Entry 62（苯汞化合物）**：不得在混合物或物品中 ≥ 0.01%（以汞计）生产/投放市场/使用。
- **Entry 63（铅及其化合物）**：珠宝首饰、消费者可放入口中的物品 ≤ 0.05%（500 ppm）；PVC 物品中铅 ≥ 0.1% 禁用。
- **Entry 71（NMP 1-甲基-2-吡咯烷酮）**：混合物 ≥ 0.3% 时工业/专业用户须遵守 DNEL（吸入 14.4 mg/m3，经皮 4.8 mg/kg/day）管控。
- **Entry 74（二异氰酸酯 Diisocyanates）**：自 2023-08-24 起，混合物中游离二异氰酸酯单体总和 ≥ 0.1% w/w 时，工业和专业用户必须完成法定安全培训，包装须标明培训要求。
- **Entry 77（甲醛释放）**：自 2026-08-06 起，木质家具及板材释放量 ≤ 0.062 mg/m3，其他物品 ≤ 0.080 mg/m3。
- **Entry 78（合成聚合物微粒/微塑料）**：限制刻意添加的不可降解微塑料（含过渡期与工业现场使用/膜固化成膜豁免）。
""",
    "EU_POPS": """# 欧盟持久性有机污染物法规 (EU) 2019/1021（POPs）权威条款源文件

## 1. 法规依据与法定效力
- **核心法规**：Regulation (EU) 2019/1021 of the European Parliament and of the Council of 20 June 2019 on persistent organic pollutants（落实《斯德哥尔摩公约》）。
- **核心机制**：列入**附录 I（Annex I）**的物质，**全面禁止**作为物质本身、在混合物中或在物品中制造、投放市场和使用；仅在附录 I 第 4 栏明确规定了 **UTC（非刻意痕量污染物，Unintentional Trace Contaminant）** 限值或有时效限制的特定豁免时，低于 UTC 限值方可豁免。

## 2. 附录 I 核心物质 UTC 限值与全面禁令
- **全面禁用（无常规 UTC 豁免）**：DDT、氯丹、艾氏剂、狄氏剂、异狄氏剂、七氯、灭蚁灵、毒杀芬、林丹/HCH、十氯酮、五氯苯、PCB、PCN 等 → **检出即不符合**。
- **SCCP（短链氯化石蜡，C10–C13）**：物质或混合物中 < 1% w/w（10,000 ppm），**物品中 < 0.15% w/w（1,500 ppm）**。
- **HBCDD（六溴环十二烷）**：UTC 限值 **≤ 100 ppm（0.01% w/w）**（经修订逐步收严）。
- **PBDEs（四/五/六/七/十溴二苯醚）**：混合物或物品中单项或总和 UTC 限值（现行通用物品总和限值 **≤ 500 ppm**，并按修订案分阶段收严）。
- **PFOS 及其衍生物**：物质/混合物 ≤ 10 ppm；半成品/物品 ≤ 1000 ppm（0.1%）；纺织/涂层材料 ≤ 1 ug/m2。
- **PFOA 及其盐与相关物质**：PFOA 及其盐 UTC **≤ 0.025 ppm（25 ppb）**；PFOA 相关物质总和 **≤ 1 ppm（1000 ppb）**。
- **PFHxS 及其盐与相关物质**：PFHxS 及其盐 UTC **≤ 0.025 ppm（25 ppb）**；相关物质总和 **≤ 1 ppm**。
- **PCP（五氯苯酚）**：UTC **≤ 5 ppm**。
- **HCB（六氯苯）**：UTC **≤ 10 ppm**。
- **Dechlorane Plus（得克隆） / UV-328 / 甲氧滴滴涕**：已陆续纳入附录 I 严格限制/禁用。
""",
    "US_TSCA_PBT": """# 美国 EPA TSCA Section 6(h) PBT 规则（40 CFR Part 751 Subpart E）权威条款源文件

## 1. 法规依据
- **40 CFR Part 751 Subpart E（§§ 751.401–751.413）**：美国 EPA 根据《有毒物质控制法》（TSCA）第 6(h) 条对 5 种持久性、生物累积性和毒性（PBT）化学物质颁布的强制禁限令，适用所有进入美国商业流通的化学物质、混合物及含该物质的成品/物品（Articles）。

## 2. 五项 PBT 物质逐条法定要求
1. **§ 751.405 DecaBDE（十溴二苯醚，CAS 1163-19-5）**：全面禁止制造、加工和商业分销（含物品）；特定航空航天/核电/汽车替换件设有时限豁免；记录须保存 3 年。
2. **§ 751.407 PIP (3:1)（磷酸三(异丙基苯基)酯，CAS 68937-41-7）**：禁止加工和商业分销（含润滑油、阻燃塑胶、粘合剂、电子元器件）；EPA 对部分电子电气物品设延期合规时间表，且要求下游供应链书面通知（SDS 或标签声明）及 3–5 年记录留存。
3. **§ 751.409 2,4,6-TTBP（2,4,6-三叔丁基苯酚，CAS 732-26-3）**：禁止在商业分销的油品/润滑添加剂中以 **≥ 0.3% w/w（3000 ppm）** 浓度加工或分销，且禁止在容积 < 35 加仑容器的任何零售/商业分销中以 ≥ 0.3% 浓度存在。
4. **§ 751.411 PCTP（五氯苯硫酚，CAS 133-49-3）**：作为橡胶交联剂/塑解剂或任何产品中禁止以 **> 1% w/w（10,000 ppm）** 浓度制造、加工或商业分销。
5. **§ 751.413 HCBD（六氯丁二烯，CAS 87-68-3）**：全面禁止制造、加工和商业分销（含物品）；仅豁免氯代溶剂生产过程中作为非刻意副产物的燃烧处置。
""",
    "US_CA_PROP65": """# 美国加州第65号提案（Proposition 65 / OEHHA）权威条款与警示标签源文件

## 1. 法定机制（关键：不是“ppm 禁售令”，而是“暴露量警示义务”）
- **法律依据**：California Health & Safety Code §§ 25249.5–25249.14（《安全饮用水和有毒物质强制执行法》）；实施细则 **27 CCR Article 6（Clear and Reasonable Warnings）**。
- **核心义务**：任何雇员 ≥ 10 人的企业，向加利福尼亚州销售或分发可能使消费者/工人**暴露**于 OEHHA 清单中致癌或生殖毒性物质的产品前，**必须提供“清晰且合理的警示标签（Clear and Reasonable Warning）”**，除非企业能通过科学暴露评估证明产品导致的每日暴露量低于 OEHHA 公布的**安全港水平（Safe Harbor Levels）**：
  - **NSRL（No Significant Risk Level）**：致癌物无显著风险水平（单位：ug/day）；
  - **MADL（Maximum Allowable Dose Level）**：生殖毒性物质最大允许剂量水平（单位：ug/day）。

## 2. 判定与合规指引（供报告与 Agent MCP 使用）
1. **为何不能仅凭 ppm 判“禁售”**：产品中含有 Prop 65 物质（如 DEHP、铅、甲醛、二氧化钛可吸入粉尘等）在法律上**允许销售**，前提是：① 暴露评估证明低于 NSRL/MADL（例如固化在密闭内部、无皮肤/吸入/经口暴露路径），或 ② 依法张贴 27 CCR 规定的标准警示语（含三角形感叹号图标、`WARNING:` 字样、至少列出 1 种致癌/生殖毒物质名称及 `www.P65Warnings.ca.gov`）。
2. **特别情境**：二氧化钛（CAS 13463-67-7）仅在**空气传播、未结合的可吸入颗粒（airborne, unbound particles of respirable size）**形态下列管；在液态水性涂料/已固化成膜涂层中若无喷雾/打磨粉尘暴露，通常不触发警示（但干粉或喷涂作业须评估）。
""",
    "AFPS_GS_PAK": """# 德国 AfPS GS 2019:01 PAK 多环芳烃（15项 PAH）权威分级限值源文件

## 1. 标准地位与适用对象
- **核心规范**：AfPS GS 2019:01 PAK（由德国产品安全委员会 AfPS 颁布，2020-07-01 强制生效，取代 2014:01 版）。
- **适用范围**：申请德国 **GS（Geprüfte Sicherheit）安全认证**的所有消费品及工具中可触及的橡胶、塑料、涂层、油漆及合成材料部件。
- **受控物质**：共 **15 项多环芳烃（15 EPA PAHs 去掉苊、苊烯、芴）**。

## 2. 表 1（Table 1）产品接触分类与法定限值（单位：mg/kg = ppm）
| 产品类别 | 定义 | 苯并[a]芘等 10 项高危 PAH 单项限值 | 萘 / 菲+芘+蒽+荧蒽 | 15 项 PAH 总和限值 |
|---|---|---|---|---|
| **Category 1** | 预期放入口中的材料，或 3 岁以下儿童玩具中长期（>30秒）接触皮肤的材料 | **< 0.2 ppm** | 萘 < 1；4项总和 < 1 | **< 1 ppm** |
| **Category 2a** | 14 岁以下儿童用品中预期长期（>30秒）或反复短期接触皮肤的材料 | **< 0.2 ppm** | 萘 < 2；4项总和 < 5 | **< 5 ppm** |
| **Category 2b** | 其他消费品中预期长期（>30秒）或反复短期接触皮肤的材料 | **< 0.5 ppm** | 萘 < 2；4项总和 < 10 | **< 10 ppm** |
| **Category 3a** | 14 岁以下儿童用品中仅短期（≤30秒）接触皮肤的材料 | **< 0.5 ppm** | 萘 < 10；4项总和 < 20 | **< 20 ppm** |
| **Category 3b** | 其他消费品中仅短期（≤30秒）接触皮肤的材料 | **< 1 ppm** | 萘 < 10；4项总和 < 50 | **< 50 ppm** |

## 3. Agent MCP 情境判定指引
- 判定前先明确产品是否面向儿童及皮肤接触时长（>30秒 vs ≤30秒），再对照上表对应档位；本库默认录入最严或通用消费品档位限值，超最严档位时须按上表精准确认所属 Category。
""",
    "CN_VOC_STANDARDS": """# 中国强制性涂料/胶粘剂/油墨/清洗剂 VOC 国家标准集群权威条款源文件

## 1. 强制性国家标准清单
1. **GB 30981-2020**《工业防护涂料中有害物质限量》（2020-12-01 实施）：覆盖水性/溶剂型/无溶剂/辐射固化工业防护涂料，规定 VOC 含量（g/L）、苯系物总和、卤代烃总和、甲醇、乙二醇醚及酯类总和、多环芳烃、重金属等强制上限。
2. **GB 38468-2019**《室内地坪涂料中有害物质限量》（2020-07-01 实施）：水性/溶剂型/无溶剂地坪涂料 VOC、游离甲醛、苯系物、游离二异氰酸酯总和（TDI+HDI）、可溶性重金属限量。
3. **GB 33372-2020**《胶粘剂挥发性有机化合物限量》（2020-12-01 实施）：按溶剂型、水基型、本体型及应用领域（建筑、包装、制鞋、木工、汽车等）分级规定 VOC 限量（g/L 或 g/kg）。
4. **GB 38507-2020**《油墨中可挥发性有机化合物(VOCs)含量的限值》（2021-04-01 实施）：溶剂油墨、水性油墨、胶印油墨、能量固化油墨及凹版/柔版油墨 VOC 质量分数上限（%）。
5. **GB 18581-2020**《木器涂料中有害物质限量》与 **GB 18582-2020**《建筑用墙面涂料中有害物质限量》。

## 2. 核算与测试口径（关键）
- **施工状态核算**：GB 30981 / GB 38468 / GB 18581 的 VOC 与有害物质限量均按**产品明示的施工配比混合后（施工状态）**测定；水性涂料 VOC 按扣水后公式计算（GB/T 23986），溶剂型按实测密度与挥发分计算。
- **苯系物 / 乙二醇醚及酯 / 游离二异氰酸酯**：按各自标准规定的同组物质**质量分数加和**判定。
""",
    "ZDHC_MRSL": """# ZDHC MRSL v3.1（生产限用物质清单）权威条款与符合性源文件

## 1. 标准定位与适用范围
- **核心规范**：ZDHC Manufacturing Restricted Substances List (MRSL) Version 3.1。
- **适用对象**：纺织品、服装、鞋类及合成革/高分子材料加工过程中使用的**商业化学制剂（Chemical Formulations）**——包括水性/溶剂型聚氨酯树脂、色浆、助剂、胶粘剂、涂层剂、防水剂、清洗剂等。
- **核心原则**：MRSL 管控的是**输入端化学制剂（湿态配方）**而非仅成品（RSL）；任何列入 MRSL 的受控物质均**严禁刻意添加**，仅允许低于表格规定限值的非刻意痕量杂质存在。

## 2. 章节结构（Chapters 1A–1M）
- **1A 烷基酚及烷基酚聚氧乙烯醚（AP/APEO）**：NP/OP ≤ 250 ppm，NPEO/OPEO ≤ 500 ppm。
- **1B 抗微生物剂与杀菌剂**：邻苯基苯酚（OPP）等。
- **1C 氯化苯与氯化甲苯**：总和 ≤ 1000 ppm。
- **1D 氯酚类**：PCP/TeCP/TriCP 等按对应 ppm 限值。
- **1E 偶氮染料及致癌/致敏分散染料**：特定芳香胺与禁用染料严格限量。
- **1F 阻燃剂**：含溴/含磷受控阻燃剂（TCEP/TCPP/TDCPP/HBCDD/PBDE 等）。
- **1G 乙二醇类 / 乙二醇醚**：EGME/EGEE/EGDME 等 ≤ 50 ppm。
- **1H 卤代溶剂**：二氯甲烷、三氯乙烯、四氯乙烯等严格限值。
- **1I 有机锡化合物**：TBT/TPT/DBT/MBT/DOT 等分级限值。
- **1J 其他受控化学品**：甲醛、PFAS（全氟/多氟化合物禁用）、邻苯二甲酸酯（总和 ≤ 250 ppm）、多环芳烃、重金属（As/Cd/Cr(VI)/Pb/Hg/Ni/Co/Cu 等按纺织/皮革制剂分级限值）、VOC 溶剂（苯、甲苯、二甲苯、DMF、DMAC、NMP 等）。
- **1K–1M 紫外吸收剂、硅氧烷（D4/D5/D6）及工艺管控项**：按对应制剂限值及工艺尽职调查要求执行。
""",
    "BSBL": """# BSBL（行业受控物质基准清单）权威条款与分级源文件

## 1. 规范定位
- **适用范围**：面向涂料、树脂、高分子材料及消费品/工业品供应链的综合性受控化学物质基准清单（覆盖 1,400+ 条化学物质规则）。
- **管控层级**：
  1. **全成员全面禁用项（BAN）**：如特定异噻唑啉酮类杀菌剂（CIT/MIT）等全成员禁用条目，检出即不符合；
  2. **数值限值项（BLACKLIST / LIMIT）**：按清单规定的明确质量浓度限值（ppm）执行，超限即不符合；
  3. **多品类分级项（TIERED_LIMIT）**：针对不同基材或终端应用（如消费品 vs 工业品、室内 vs 室外）设置差异化限值档位，报告须结合具体产品类别对照核验。
""",
    "HSF_001": """# 英业达 HSF-001 企业无有害物质规范（30大类管控细则）权威源文件

## 1. 规范定位与适用范围
- **规范名称**：Inventec HSF-001（英业达无有害物质企业标准）。
- **适用对象**：进入电子整机、服务器、笔记本电脑、PCBA、线缆、塑胶件、涂料、油墨、胶粘剂及包装材料供应链的全部均质材料与化学制剂。
- **核算原则**：按**均质材料**及**固化后干膜**核算；若客户采购协议或物料环保规格书（Green Product Spec）规定了更严限值，以客户协议为准。

## 2. 30 大类受控物质明确判定口径（消除模糊复核）
| 管控大类 | 判定口径 | 默认执行标准 / 限值 |
|---|---|---|
| **RoHS 重金属（第 1–4 类）** | 均质材料分组限量 | 镉及化合物 ≤ 100 ppm；铅、汞、六价铬及化合物 ≤ 1000 ppm |
| **RoHS 溴化阻燃剂（第 9–10 类）** | 均质材料分组限量 | 多溴联苯（PBB）≤ 1000 ppm；多溴二苯醚（PBDE）≤ 1000 ppm |
| **无卤管控项（第 11/13/18/21/23 类）** | 均质材料限量（IEC 61249-2-21） | 溴（Br）≤ 900 ppm；氯（Cl）≤ 900 ppm；氯+溴（Cl+Br）≤ 1500 ppm；无卤产品禁止刻意使用 PVC |
| **HBCDD（第 12 类）** | 禁刻意添加 + 痕量限值 | ≤ 100 ppm（对齐欧盟 POPs） |
| **氯化石蜡（第 17 类）** | 禁刻意添加 + 痕量限值 | ≤ 1000 ppm（SCCP 严禁刻意添加，无卤产品同时满足 Cl ≤ 900 ppm） |
| **全面禁用项（第 14/15/16/19/20/22/27/28 类）** | **全面禁用（检出即不符合）** | PCB、PCN、PCT、双(氯甲基)醚、氯丹、HCH/林丹、UV-320、石棉：不得刻意添加，检出即不符合 |
| **有机锡（第 24–26 类）** | 均质材料分组限量 | TBT、TPT、TBTO（以锡计）≤ 1000 ppm（0.1% w/w） |
| **偶氮芳香胺（第 29 类）** | 接触皮肤部件限量 | ≤ 30 ppm（对齐 REACH 附录 XVII 第 43 条） |
| **甲醛（第 30 类）** | 接触皮肤部件限量 | ≤ 75 ppm（木制品/涂料另须满足释放量标准） |
| **镍及化合物（第 5 类）** | 特定皮肤接触场景管控 | 仅长期直接接触皮肤部件受控（释放量 ≤ 0.5 ug/cm2/周）；非接触皮肤部件免控 |
| **砷 / 铍 / 锑（第 6–8 类）** | 电子供应链受控限值 | 参考管控限值 ≤ 1000 ppm（半导体/光学玻璃/铍铜合金豁免须核对客户规格） |
""",
}


def build_sources() -> None:
    SRC_DIR.mkdir(parents=True, exist_ok=True)
    for pack_path in sorted(REG_DIR.glob("*.json")):
        pack = json.loads(pack_path.read_text(encoding="utf-8"))
        reg = pack["regulation"]
        code = reg["code"]
        prof = reg.get("profile") or {}
        groups = {g["code"]: g for g in pack.get("groups", [])}
        rules = pack.get("rules", [])

        parts: list[str] = []
        preamble = AUTHORITATIVE_PREAMBLES.get(code)
        if preamble:
            parts.append(preamble.strip())
        else:
            parts.append(f"# {reg['name_zh']}（{code}）权威法规源文件")

        parts.append("## 法规元数据与官方出处")
        meta_lines = [
            f"- **法规编码**：`{code}`",
            f"- **中文名称**：{reg['name_zh']}",
            f"- **英文名称**：{reg.get('name_en') or '—'}",
            f"- **适用国家/地区**：{reg['country_region']}",
            f"- **适用行业**：{reg['industry']}",
            f"- **当前版本**：{reg['version']}",
            f"- **发布/主管机构**：{prof.get('authority') or '—'}",
            f"- **生效状态**：{prof.get('status') or '—'}（生效日期：{prof.get('effective_date') or '—'}）",
            f"- **官方出处**：{prof.get('source_ref') or '—'}",
            f"- **核算/测试方法**：{prof.get('calculation_method') or '—'}",
            f"- **豁免总则**：{prof.get('exemption_rules') or '—'}",
        ]
        parts.append("\n".join(meta_lines))

        # Group-by-group clause & limit index (structured for Report & Agent MCP full-text search)
        by_group: dict[str, list[dict]] = defaultdict(list)
        for r in rules:
            by_group[r.get("group_code") or "__UNGROUPED__"].append(r)

        parts.append(f"## 逐组条目与限制条件全量索引（共 {len(by_group)} 组，{len(rules)} 条规则）")
        for gcode, grules in by_group.items():
            gmeta = groups.get(gcode)
            gtitle = f"{gmeta['name_zh']} (`{gcode}`)" if gmeta else "独立受控条目 (`UNGROUPED`)"
            modes = sorted({r.get("rule_mode") or "" for r in grules})
            cts = sorted({r.get("control_type") for r in grules if r.get("control_type")})
            limits = sorted(
                {
                    f"{r['limit_value']:g} {r.get('limit_unit') or 'ppm'}"
                    for r in grules
                    if r.get("limit_value") is not None
                }
            )
            unique_scopes: list[str] = []
            seen_scopes: set[str] = set()
            for r in grules:
                s = (r.get("scope") or "").strip()
                if s and s not in seen_scopes:
                    seen_scopes.add(s)
                    unique_scopes.append(s)
            sample_cas = [
                f"{r['cas_no']}({r.get('substance_name') or ''})".rstrip("()")
                for r in grules[:8]
            ]
            section_lines = [
                f"### {gtitle}",
                f"- **规则数量**：{len(grules)} 条 | **规则模式**：{', '.join(modes)} | **管控类型**：{', '.join(cts) if cts else '标准限值'}",
                f"- **数值限值**：{', '.join(limits) if limits else '无单一数值上限（按禁用/特定条件执行）'}",
                f"- **代表物质 CAS**：{', '.join(sample_cas)}{' 等' if len(grules) > 8 else ''}",
            ]
            if unique_scopes:
                section_lines.append("- **条款细则与适用条件**：")
                for sc in unique_scopes[:20]:
                    section_lines.append(f"  - {sc}")
                if len(unique_scopes) > 20:
                    section_lines.append(f"  - （该组共包含 {len(unique_scopes)} 条细化条款条件，均已完整录入规则表）")
            parts.append("\n".join(section_lines))

        out_path = SRC_DIR / f"{code.lower()}.md"
        out_path.write_text("\n\n".join(parts) + "\n", encoding="utf-8", newline="\n")
        print(f"Built {out_path.relative_to(ROOT).as_posix()} ({out_path.stat().st_size} bytes)")


if __name__ == "__main__":
    clean_packs()
    build_sources()
