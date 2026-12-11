#!/usr/bin/env python3
"""Standardize 6-market x 7-industry taxonomy, extract concrete limit_text,
expand CN_VOC_STANDARDS (GB 18582 / GB 24409), and build 6 export-market waterborne packs."""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REG_DIR = ROOT / "schemas" / "regulations"


def verify_cas(cas: str) -> str:
    if cas.startswith("METRIC:"):
        return cas
    parts = cas.split("-")
    if len(parts) != 3 or not all(p.isdigit() for p in parts):
        raise ValueError(f"Invalid CAS format: {cas}")
    digits = parts[0] + parts[1]
    total = sum(int(d) * (idx + 1) for idx, d in enumerate(reversed(digits)))
    if total % 10 != int(parts[2]):
        raise ValueError(f"Invalid CAS checksum: {cas} (expected {total % 10})")
    return cas


CANONICAL_TAXONOMY: dict[str, tuple[str, str]] = {
    "CN_ROHS": ("中国", "电子电器"),
    "CN_VOC_STANDARDS": ("中国", "涂料与水性材料,胶粘剂与油墨,消费品与玩具"),
    "EU_ROHS": ("欧盟/欧洲", "电子电器"),
    "EU_REACH_SVHC": ("欧盟/欧洲", "全行业通用"),
    "EU_REACH_ANNEX_XVII": (
        "欧盟/欧洲",
        "全行业通用,涂料与水性材料,胶粘剂与油墨,高分子与塑胶,纺织与皮革,电子电器",
    ),
    "EU_POPS": (
        "欧盟/欧洲",
        "全行业通用,涂料与水性材料,胶粘剂与油墨,高分子与塑胶,纺织与皮革,电子电器",
    ),
    "AFPS_GS_PAK": (
        "欧盟/欧洲",
        "消费品与玩具,高分子与塑胶,涂料与水性材料,胶粘剂与油墨,电子电器",
    ),
    "US_CA_PROP65": (
        "北美洲",
        "全行业通用,消费品与玩具,涂料与水性材料,胶粘剂与油墨,高分子与塑胶,纺织与皮革,电子电器",
    ),
    "US_TSCA_PBT": (
        "北美洲",
        "全行业通用,涂料与水性材料,胶粘剂与油墨,高分子与塑胶,电子电器",
    ),
    "ZDHC_MRSL": ("全球/企业标准", "纺织与皮革,涂料与水性材料,高分子与塑胶"),
    "BSBL": ("全球/企业标准", "纺织与皮革,涂料与水性材料,高分子与塑胶"),
    "HSF_001": ("全球/企业标准", "电子电器,涂料与水性材料,高分子与塑胶"),
}


def extract_prop65_limit_text(scope: str) -> str:
    nsrl = re.findall(r"NSRL\s*[^；。;]+", scope)
    madl = re.findall(r"MADL\s*[^；。;]+", scope)
    parts: list[str] = []
    for item in nsrl + madl:
        cleaned = item.strip().rstrip("；;。")
        if cleaned and cleaned not in parts:
            parts.append(cleaned)
    if parts:
        return "; ".join(parts)
    if "未设官方安全港" in scope:
        return "未设官方安全港（须做暴露评估或贴警示标签）"
    return "须按真实暴露量评估或张贴警示标签"


def extract_non_mass_limit_text(code: str, scope: str, control_type: str | None) -> str | None:
    if code == "US_CA_PROP65":
        return extract_prop65_limit_text(scope)
    if "ug/cm2/周" in scope or "μg/cm²/周" in scope or "0.5 ug/cm2" in scope:
        return "表面镍释放 ≤ 0.5 ug/cm²/周（穿刺件 ≤ 0.2 ug/cm²/周）"
    if "0.062 mg/m3" in scope or "0.080 mg/m3" in scope:
        return "甲醛释放 ≤ 0.062 mg/m³（木制品）/ ≤ 0.080 mg/m³（其他物品）"
    m_nh3 = re.search(r"氨释放\s*[<≤]\s*[0-9.]+\s*ppm", scope)
    if m_nh3:
        return m_nh3.group(0)
    control_fallback = {
        "PERMIT_AND_FILING": "须落实法定许可、备案及台账管理",
        "OCCUPATIONAL_CONTROL": "须落实职业暴露防护与限值管理",
        "LABEL_AND_USE": "须落实工业使用包装警示与合规规范",
        "TRAINING_OR_PROCESS": "须落实法定使用规范与警示",
    }
    return control_fallback.get(control_type or "")


def standardize_existing_packs() -> None:
    for pack_path in sorted(REG_DIR.glob("*.json")):
        d = json.loads(pack_path.read_text(encoding="utf-8"))
        code = d["regulation"]["code"]
        if code not in CANONICAL_TAXONOMY:
            continue
        region, industry = CANONICAL_TAXONOMY[code]
        d["regulation"]["country_region"] = region
        d["regulation"]["industry"] = industry

        # Expand CN_VOC_STANDARDS with GB 18582-2020 & GB 24409-2020
        if code == "CN_VOC_STANDARDS":
            existing_groups = {g["code"] for g in d["groups"]}
            extra_groups = [
                {
                    "code": "GRP_CNVOC_GB18582",
                    "name_zh": "GB 18582-2020 建筑用墙面涂料限量",
                    "name_en": "GB 18582-2020 Architectural Wall Coatings Limits",
                    "kind": "GROUP",
                },
                {
                    "code": "GRP_CNVOC_GB24409",
                    "name_zh": "GB 24409-2020 车辆涂料限量",
                    "name_en": "GB 24409-2020 Vehicle Coatings Limits",
                    "kind": "GROUP",
                },
            ]
            for eg in extra_groups:
                if eg["code"] not in existing_groups:
                    d["groups"].append(eg)

            existing_keys = {
                (r.get("group_code"), r["cas_no"], r["rule_mode"], r.get("scope"))
                for r in d["rules"]
            }
            extra_rules = [
                {
                    "group_code": "GRP_CNVOC_GB18582",
                    "cas_no": "METRIC:CN_GB18582_INTERIOR_VOC",
                    "substance_name": "内墙水性涂料 VOC 含量（施工状态扣水后）",
                    "rule_mode": "BLACKLIST",
                    "limit_value": 80.0,
                    "limit_unit": "g/L",
                    "limit_text": "≤ 80 g/L（内墙水性涂料，施工状态）",
                    "scope": "GB 18582-2020 表1：水性内墙涂料施工状态 VOC ≤ 80 g/L（腻子 ≤ 10 g/kg，外墙水性涂料 ≤ 100 g/L）",
                    "control_type": "LIMIT",
                    "applicable_tags": ["sector:coating_ink"],
                },
                {
                    "group_code": "GRP_CNVOC_GB18582",
                    "cas_no": "50-00-0",
                    "substance_name": "甲醛",
                    "rule_mode": "BLACKLIST",
                    "limit_value": 50.0,
                    "limit_unit": "ppm",
                    "scope": "GB 18582-2020 表1：水性建筑墙面涂料游离甲醛限值 ≤ 50 mg/kg（50 ppm）",
                    "control_type": "LIMIT",
                    "applicable_tags": ["sector:coating_ink"],
                },
                {
                    "group_code": "GRP_CNVOC_GB18582",
                    "cas_no": "9016-45-9",
                    "substance_name": "壬基酚聚氧乙烯醚（APEO）",
                    "rule_mode": "BLACKLIST",
                    "limit_value": 1000.0,
                    "limit_unit": "ppm",
                    "scope": "GB 18582-2020 表1：水性墙面涂料烷基酚聚氧乙烯醚（APEO）总和 ≤ 1000 mg/kg（0.1%）",
                    "control_type": "LIMIT",
                    "applicable_tags": ["sector:coating_ink"],
                },
                {
                    "group_code": "GRP_CNVOC_GB24409",
                    "cas_no": "METRIC:CN_GB24409_WB_VOC",
                    "substance_name": "水性车辆涂料 VOC 含量（施工状态）",
                    "rule_mode": "BLACKLIST",
                    "limit_value": 420.0,
                    "limit_unit": "g/L",
                    "limit_text": "≤ 420 g/L（水性车辆面漆/底色漆，底漆 ≤ 250 g/L）",
                    "scope": "GB 24409-2020 表1：水性汽车原厂漆及修补漆施工状态 VOC 限值（面漆/底色漆 ≤ 420 g/L，底漆 ≤ 250 g/L）",
                    "control_type": "LIMIT",
                    "applicable_tags": ["sector:coating_ink"],
                },
                {
                    "group_code": "GRP_CNVOC_GB24409",
                    "cas_no": "7439-92-1",
                    "substance_name": "铅",
                    "rule_mode": "BLACKLIST",
                    "limit_value": 1000.0,
                    "limit_unit": "ppm",
                    "scope": "GB 24409-2020 表4：车辆涂料重金属总铅限值 ≤ 1000 mg/kg（0.1%）",
                    "control_type": "LIMIT",
                    "applicable_tags": ["sector:coating_ink"],
                },
            ]
            for er in extra_rules:
                verify_cas(er["cas_no"])
                key = (er["group_code"], er["cas_no"], er["rule_mode"], er["scope"])
                if key not in existing_keys:
                    d["rules"].append(er)

        lt_count = 0
        for r in d["rules"]:
            if r.get("limit_value") is None:
                lt = extract_non_mass_limit_text(code, r.get("scope") or "", r.get("control_type"))
                if lt:
                    r["limit_text"] = lt
                    lt_count += 1
        with pack_path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(json.dumps(d, ensure_ascii=False, indent=2) + "\n")
        print(f"Standardized {code}: region={region}, industry={industry}, limit_text_added={lt_count}")


def make_rule(
    group_code: str,
    cas_no: str,
    substance_name: str,
    rule_mode: str,
    limit_value: float | None,
    limit_unit: str,
    scope: str,
    control_type: str,
    applicable_tags: list[str] | None = None,
    limit_text: str | None = None,
) -> dict:
    verify_cas(cas_no)
    obj: dict = {
        "group_code": group_code,
        "cas_no": cas_no,
        "substance_name": substance_name,
        "rule_mode": rule_mode,
        "limit_value": limit_value,
        "limit_unit": limit_unit,
        "scope": scope,
        "control_type": control_type,
        "applicable_tags": applicable_tags or [],
    }
    if limit_text:
        obj["limit_text"] = limit_text
    return obj


def build_new_export_packs() -> None:
    packs = [
        # 1. EU BPR + CLP Biocides & Skin Sensitizers for Waterborne Formulations
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "EU_BPR_CLP_BIOCIDES",
                "name_zh": "欧盟 BPR 水性罐内防腐剂与 CLP 致敏警示法规",
                "name_en": "EU BPR (EU) No 528/2012 PT6 & CLP (EC) No 1272/2008 Sensitizer Thresholds",
                "country_region": "欧盟/欧洲",
                "industry": "涂料与水性材料,胶粘剂与油墨",
                "version": "BPR PT6/PT7 + CLP ATP 21 (2025)",
                "profile": {
                    "authority": "欧洲化学品管理局（ECHA）",
                    "status": "强制生效（水性涂料/树脂/乳液/胶粘剂出口欧盟高频必检）",
                    "effective_date": "2013-09-01（CLP ATP 21 BIT 阈值 2025-09-01 生效）",
                    "source_ref": "Regulation (EU) No 528/2012 (BPR) & Regulation (EC) No 1272/2008 (CLP)",
                    "applicable_scenarios": "出口欧盟的水性聚氨酯/丙烯酸乳液、水性涂料、水性油墨、水性胶粘剂及含罐内防腐剂(PT6)/干膜防霉剂(PT7)的液态化学制剂。",
                    "controlled_objects": "MIT、CMIT/MIT(3:1)、BIT、OIT、DCOIT、Bronopol、IPBC、ZPT、戊二醛、甲醛及常见异噻唑啉酮类防腐防霉剂。",
                    "core_requirements": "超过 CLP 特定浓度限值（SCL）即触发强制 H317 皮肤致敏分类及包装危险标签（如 MIT/CMIT/OIT ≥ 15 ppm，BIT ≥ 360 ppm）；达到 SCL 的 1/10 即触发 EUH208 警示语；使用未列入 BPR 批准清单的防腐活性物质禁止投放欧盟。",
                    "exemption_rules": "仅干态固体成品不适用 PT6 罐内防腐，但含杀菌处理的物品须满足 BPR 第 58 条“处理物品”标签要求。",
                    "calculation_method": "按湿态化学制剂总质量分数（ppm w/w）与 CLP 附录 VI 特定浓度限值（SCL）比对判定。",
                },
            },
            "groups": [
                {"code": "GRP_EUBPR_ISOTHIAZOLINONE", "name_zh": "异噻唑啉酮类罐内防腐剂（PT6 / CLP H317）", "name_en": "Isothiazolinone In-Can Preservatives", "kind": "GROUP"},
                {"code": "GRP_EUBPR_OTHER_BIOCIDE", "name_zh": "其他水性防腐剂与干膜防霉剂（PT6 / PT7）", "name_en": "Other Waterborne Biocides & Film Preservatives", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_EUBPR_ISOTHIAZOLINONE", "2682-20-4", "2-甲基-4-异噻唑啉-3-酮（MIT）", "BLACKLIST", 15.0, "ppm", "CLP 附录 VI 特定浓度限值：≥ 15 ppm（0.0015%）强制分类为 Skin Sens. 1A (H317)；≥ 1.5 ppm 须标 EUH208；BPR PT6 审批严格限制消费品用途", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_ISOTHIAZOLINONE", "55965-84-9", "卡松 CMIT/MIT (3:1)", "BLACKLIST", 15.0, "ppm", "CLP 附录 VI 特定浓度限值：≥ 15 ppm（0.0015%）强制分类为 Skin Sens. 1A (H317)；≥ 1.5 ppm 须标 EUH208；水性涂料常用上限须控制在 < 15 ppm", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_ISOTHIAZOLINONE", "2634-33-5", "1,2-苯并异噻唑啉-3-酮（BIT）", "BLACKLIST", 360.0, "ppm", "CLP ATP 21（2025-09-01 强制）收严限值：≥ 360 ppm（0.036%）强制分类为 Skin Sens. 1A (H317)；≥ 36 ppm 须标 EUH208", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_ISOTHIAZOLINONE", "26530-20-1", "2-辛基-4-异噻唑啉-3-酮（OIT）", "BLACKLIST", 15.0, "ppm", "CLP ATP 15 特定浓度限值：≥ 15 ppm（0.0015%）强制分类为 Skin Sens. 1A (H317)；≥ 1.5 ppm 须标 EUH208", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_ISOTHIAZOLINONE", "64359-81-5", "4,5-二氯-2-正辛基-4-异噻唑啉-3-酮（DCOIT）", "BLACKLIST", 15.0, "ppm", "CLP 附录 VI 特定浓度限值：≥ 15 ppm（0.0015%）强制分类为 Skin Sens. 1A (H317)；≥ 1.5 ppm 须标 EUH208", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "52-51-7", "布罗波尔（Bronopol）", "BLACKLIST", 500.0, "ppm", "BPR PT6 罐内防腐评估活性物质：常规水性乳液参考控制 ≤ 500 ppm，高浓度具强刺激性并可能释放甲醛", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "55406-53-6", "3-碘-2-丙炔基丁基氨基甲酸酯（IPBC）", "BLACKLIST", 1000.0, "ppm", "BPR PT6/PT7 干膜防霉剂：CLP Skin Sens. 1 通用限值 1000 ppm（0.1%），≥ 100 ppm 须标 EUH208", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "13463-41-7", "吡啶硫酮锌（ZPT）", "BLACKLIST", 3000.0, "ppm", "CLP 分类为 Repr. 1B（生殖毒性 1B）：≥ 3000 ppm（0.3%）禁止向普通消费者销售（REACH 附录 XVII 第30条联动）", "LIMIT", ["audience:consumer", "sector:coating_ink"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "3811-73-2", "吡啶硫酮钠（SPT）", "BLACKLIST", 1000.0, "ppm", "BPR PT6 罐内防腐剂：≥ 1000 ppm（0.1%）触发 Skin Sens. 1 致敏分类及水生急性高毒标识", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "111-30-8", "戊二醛", "BLACKLIST", 500.0, "ppm", "CLP 附录 VI 特定浓度限值：≥ 500 ppm（0.05%）触发 Skin Sens. 1A (H317) 及呼吸道致敏警示", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "50-00-0", "甲醛", "BLACKLIST", 1000.0, "ppm", "CLP 分类为 Carc. 1B（致癌 1B，≥ 1000 ppm 禁售消费品）且 ≥ 2000 ppm 触发 Skin Sens. 1；欧盟严控甲醛释放体用作消费品罐内防腐", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_EUBPR_OTHER_BIOCIDE", "10605-21-7", "多菌灵（Carbendazim）", "BLACKLIST", 1000.0, "ppm", "CLP 分类为 Muta. 1B / Repr. 1B：≥ 1000 ppm 禁止向普通消费者销售；BPR PT7 干膜防霉仅限获批专业/工业用途", "LIMIT", ["audience:consumer", "sector:coating_ink"]),
            ],
        },
        # 2. EU Paints VOC Directive 2004/42/EC
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "EU_VOC_2004_42",
                "name_zh": "欧盟装饰与修补涂料 VOC 指令 (2004/42/EC)",
                "name_en": "EU Paints Directive 2004/42/EC on VOC Emissions",
                "country_region": "欧盟/欧洲",
                "industry": "涂料与水性材料",
                "version": "Directive 2004/42/EC (Annex II Phase II 现行)",
                "profile": {
                    "authority": "欧盟委员会（European Commission）",
                    "status": "强制生效",
                    "effective_date": "2010-01-01（Phase II 全面生效）",
                    "source_ref": "Directive 2004/42/EC of the European Parliament and of the Council",
                    "applicable_scenarios": "出口欧盟的水性及溶剂型建筑装饰涂料、木器/金属饰面漆、封闭底漆、单/双组分高性能涂料及汽车修补漆。",
                    "controlled_objects": "施工状态下沸点 ≤ 250°C（101.3 kPa）的全部有机挥发物（VOC，单位 g/L）及典型水性成膜助剂/中和剂。",
                    "core_requirements": "水性建筑内墙哑光漆 ≤ 30 g/L、外墙 ≤ 40 g/L、木器/金属饰面漆 ≤ 130 g/L、单/双组分高性能水性漆 ≤ 140 g/L；产品标签须强制标注子类别、欧盟限值及本品最大施工态 VOC 值。",
                    "exemption_rules": "仅用于符合工业排放指令（IED 2010/75/EU）注册工厂内部喷涂的纯工业原厂漆可适用 IED 通道，但进入零售/建筑渠道须严格达标。",
                    "calculation_method": "按即用施工状态测定沸点 ≤ 250°C 有机物（国际标准 11890-1/-2），水性涂料按扣水后 g/L 计。",
                },
            },
            "groups": [
                {"code": "GRP_EUVOC_WB_LIMITS", "name_zh": "附录 II 水性涂料施工态 VOC 限值（g/L）", "name_en": "Annex II Phase II Waterborne VOC Limits", "kind": "GROUP"},
                {"code": "GRP_EUVOC_COSOLVENTS", "name_zh": "水性涂料计入 VOC 的典型助溶剂与中和剂（沸点 ≤ 250°C）", "name_en": "Key VOC Co-solvents & Neutralizers (BP <= 250C)", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_EUVOC_WB_LIMITS", "METRIC:EU_VOC_CAT_A_WB", "内墙/顶棚哑光水性涂料 VOC", "BLACKLIST", 30.0, "g/L", "2004/42/EC 附录 II A 类（a）Phase II：水性内墙哑光漆施工态 VOC ≤ 30 g/L", "LIMIT", ["sector:coating_ink"], "≤ 30 g/L（施工态）"),
                make_rule("GRP_EUVOC_WB_LIMITS", "METRIC:EU_VOC_CAT_C_WB", "外墙矿物基材水性涂料 VOC", "BLACKLIST", 40.0, "g/L", "2004/42/EC 附录 II A 类（c）Phase II：水性外墙漆施工态 VOC ≤ 40 g/L", "LIMIT", ["sector:coating_ink"], "≤ 40 g/L（施工态）"),
                make_rule("GRP_EUVOC_WB_LIMITS", "METRIC:EU_VOC_CAT_D_WB", "室内外木器/金属饰面水性涂料 VOC", "BLACKLIST", 130.0, "g/L", "2004/42/EC 附录 II A 类（d/e）Phase II：水性木器及金属装饰面漆/清漆施工态 VOC ≤ 130 g/L", "LIMIT", ["sector:coating_ink"], "≤ 130 g/L（施工态）"),
                make_rule("GRP_EUVOC_WB_LIMITS", "METRIC:EU_VOC_CAT_I_WB", "单/双组分高性能水性涂料 VOC", "BLACKLIST", 140.0, "g/L", "2004/42/EC 附录 II A 类（i/j）Phase II：单组分/双组分高性能水性防护漆施工态 VOC ≤ 140 g/L", "LIMIT", ["sector:coating_ink"], "≤ 140 g/L（施工态）"),
                make_rule("GRP_EUVOC_WB_LIMITS", "METRIC:EU_VOC_REFINISH_TOPCOAT", "汽车修补面漆/底色漆 VOC", "BLACKLIST", 420.0, "g/L", "2004/42/EC 附录 II B 类（d）汽车修补面漆施工态 VOC ≤ 420 g/L", "LIMIT", ["sector:coating_ink"], "≤ 420 g/L（施工态）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "111-76-2", "乙二醇丁醚（BCS/BG）", "CONDITIONAL", None, "g/L", "沸点 171°C（≤ 250°C），在欧盟 2004/42/EC 下 100% 计入施工态 VOC 总量；须合并核算总 VOC g/L", "TIERED_LIMIT", ["sector:coating_ink"], "全额计入 VOC 总量（依品类 ≤ 30–140 g/L）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "112-34-5", "二乙二醇丁醚（BDG）", "CONDITIONAL", None, "g/L", "沸点 230°C（≤ 250°C），在欧盟 2004/42/EC 下计入 VOC 总量，且 REACH 附录 XVII 第55条限消费品喷漆 < 3%", "TIERED_LIMIT", ["sector:coating_ink"], "计入 VOC 总量（消费品喷漆另限 < 3%）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "34590-94-8", "二丙二醇甲醚（DPM）", "CONDITIONAL", None, "g/L", "沸点 190°C（≤ 250°C），在欧盟 2004/42/EC 下计入施工态 VOC 总量", "TIERED_LIMIT", ["sector:coating_ink"], "全额计入 VOC 总量（依品类 ≤ 30–140 g/L）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "121-44-8", "三乙胺（TEA）", "CONDITIONAL", None, "g/L", "沸点 89°C（≤ 250°C），水性聚氨酯常用中和剂，在欧盟 2004/42/EC 下全额计入 VOC 总量", "TIERED_LIMIT", ["sector:coating_ink"], "全额计入 VOC 总量（依品类 ≤ 30–140 g/L）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "108-01-0", "N,N-二甲基乙醇胺（DMEA）", "CONDITIONAL", None, "g/L", "沸点 135°C（≤ 250°C），水性树脂中和剂，在欧盟 2004/42/EC 下全额计入 VOC 总量", "TIERED_LIMIT", ["sector:coating_ink"], "全额计入 VOC 总量（依品类 ≤ 30–140 g/L）"),
                make_rule("GRP_EUVOC_COSOLVENTS", "124-68-5", "2-氨基-2-甲基-1-丙醇（AMP-95）", "CONDITIONAL", None, "g/L", "沸点 165°C（≤ 250°C），水性涂料多功能助剂，在欧盟 2004/42/EC 下全额计入 VOC 总量", "TIERED_LIMIT", ["sector:coating_ink"], "全额计入 VOC 总量（依品类 ≤ 30–140 g/L）"),
            ],
        },
        # 3. US EPA 40 CFR 59 & California SCAQMD Rule 1113/1168
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "US_VOC_EPA_SCAQMD",
                "name_zh": "美国 EPA 与加州 SCAQMD 水性涂料/胶粘剂 VOC 法规",
                "name_en": "US EPA 40 CFR Part 59 & California SCAQMD Rule 1113 / 1168",
                "country_region": "北美洲",
                "industry": "涂料与水性材料,胶粘剂与油墨",
                "version": "40 CFR 59 + SCAQMD Rule 1113/1168 (2024)",
                "profile": {
                    "authority": "美国环保署及加州南岸空气质量管理局（SCAQMD）",
                    "status": "强制生效（SCAQMD 为北美最严标杆，达标即满足全美绝大多数州）",
                    "effective_date": "现行强制版本（含 2023–2024 PCBTF/t-BAC 淘汰修订）",
                    "source_ref": "40 CFR Part 59 Subpart D; SCAQMD Rule 1113 (Architectural Coatings) & Rule 1168 (Adhesives & Sealants)",
                    "applicable_scenarios": "出口美国及加州的水性建筑涂料、工业维护涂料、木器漆、地坪漆、水性胶粘剂及密封胶。",
                    "controlled_objects": "施工态扣水扣豁免溶剂 VOC 含量（g/L）、禁止使用的卤代溶剂与 HAP 有害空气污染物、以及正在淘汰的 PCBTF/t-BAC。",
                    "core_requirements": "加州 SCAQMD Rule 1113 要求平光/非平光建筑漆及地坪漆 VOC ≤ 50 g/L、工业维护漆 ≤ 100 g/L、木器漆 ≤ 275 g/L；Rule 1168 严禁胶粘剂/密封胶含氯仿、二氯甲烷、四氯乙烯、三氯乙烯等受禁氯代溶剂（≥ 100 ppm 即违规）。",
                    "exemption_rules": "美国联邦豁免丙酮、碳酸二甲酯（DMC）等光化学惰性溶剂，但加州 SCAQMD 已逐步取消 PCBTF 与乙酸叔丁酯（t-BAC）豁免。",
                    "calculation_method": "按美国联邦第 24 号方法测定扣水扣豁免溶剂后施工态 VOC（g/L）。",
                },
            },
            "groups": [
                {"code": "GRP_USVOC_SCAQMD_LIMITS", "name_zh": "SCAQMD Rule 1113 / 1168 施工态 VOC 限值（g/L）", "name_en": "SCAQMD Rule 1113/1168 VOC Limits", "kind": "GROUP"},
                {"code": "GRP_USVOC_PROHIBITED_HAPS", "name_zh": "受禁氯代溶剂与严格管控空气有害溶剂（HAPs）", "name_en": "Prohibited Chlorinated Solvents & Regulated HAPs", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_USVOC_SCAQMD_LIMITS", "METRIC:SCAQMD_1113_ARCH", "加州建筑平光/非平光/地坪涂料 VOC", "BLACKLIST", 50.0, "g/L", "SCAQMD Rule 1113：平光漆、非平光漆及地坪涂料扣水后施工态 VOC ≤ 50 g/L", "LIMIT", ["sector:coating_ink"], "≤ 50 g/L（SCAQMD 扣水施工态）"),
                make_rule("GRP_USVOC_SCAQMD_LIMITS", "METRIC:SCAQMD_1113_IM", "加州工业维护涂料（IM）VOC", "BLACKLIST", 100.0, "g/L", "SCAQMD Rule 1113：工业维护涂料施工态 VOC ≤ 100 g/L（美国联邦 40 CFR 59 为 ≤ 450 g/L）", "LIMIT", ["sector:coating_ink"], "≤ 100 g/L（SCAQMD）/ ≤ 450 g/L（联邦基准）"),
                make_rule("GRP_USVOC_SCAQMD_LIMITS", "METRIC:SCAQMD_1113_WOOD", "加州木器涂料 VOC", "BLACKLIST", 275.0, "g/L", "SCAQMD Rule 1113：木器面漆/清漆施工态 VOC ≤ 275 g/L（水性体系建议 ≤ 100 g/L）", "LIMIT", ["sector:coating_ink"], "≤ 275 g/L（SCAQMD 施工态）"),
                make_rule("GRP_USVOC_SCAQMD_LIMITS", "METRIC:SCAQMD_1168_ADH", "加州通用/木工/建筑胶粘剂 VOC", "BLACKLIST", 50.0, "g/L", "SCAQMD Rule 1168：室内地毯/木材/多功能建筑胶粘剂施工态 VOC ≤ 50 g/L（部分特种胶 ≤ 100–250 g/L）", "LIMIT", ["sector:adhesive"], "≤ 50 g/L（通用胶粘剂）"),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "75-09-2", "二氯甲烷", "BLACKLIST", 100.0, "ppm", "SCAQMD Rule 1168 及美国联邦 TSCA 第6条：严禁在涂料脱漆剂及胶粘剂中使用（≥ 100 ppm 违规）", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "127-18-4", "四氯乙烯", "BLACKLIST", 100.0, "ppm", "SCAQMD Rule 1168 禁止含氯化合物（≥ 100 ppm 违规）且美国联邦 TSCA 第6条全面收严淘汰", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "79-01-6", "三氯乙烯", "BLACKLIST", 100.0, "ppm", "SCAQMD Rule 1168 禁止含氯化合物（≥ 100 ppm 违规）且美国联邦 TSCA 第6条全面禁止", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "67-66-3", "氯仿（三氯甲烷）", "BLACKLIST", 100.0, "ppm", "SCAQMD Rule 1168 明确禁止作为胶粘剂/密封胶组分（≥ 100 ppm 违规）", "LIMIT", ["sector:adhesive"]),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "98-56-6", "对氯三氟甲苯（PCBTF）", "CONDITIONAL", None, "ppm", "加州 SCAQMD Rule 1113/1168 修订案已取消豁免并逐步禁止（致癌风险），出口加州配方须淘汰替换", "SCENARIO_BAN", ["sector:coating_ink", "sector:adhesive"], "加州逐步禁止使用（取消 VOC 豁免）"),
                make_rule("GRP_USVOC_PROHIBITED_HAPS", "872-50-4", "N-甲基吡咯烷酮（NMP）", "CONDITIONAL", None, "ppm", "美国联邦 TSCA 风险管理规则（2024）对 NMP 实施严格浓度上限与职业暴露防护要求（消费品限值及防护要求）", "OCCUPATIONAL_CONTROL", ["sector:coating_ink", "sector:adhesive"], "TSCA 风险管控（职业暴露防护/消费品限值）"),
            ],
        },
        # 4. Canada CEPA Prohibition of Certain Toxic Substances Regulations
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "CA_CEPA_PROHIBITION",
                "name_zh": "加拿大 CEPA 禁用特定有毒物质法规",
                "name_en": "Canada CEPA Prohibition of Certain Toxic Substances Regulations (SOR/2012-285)",
                "country_region": "北美洲",
                "industry": "全行业通用,涂料与水性材料,胶粘剂与油墨,高分子与塑胶,电子电器",
                "version": "SOR/2012-285 (含 2025 修订案：PFAS / DP / DBDPE)",
                "profile": {
                    "authority": "加拿大环境与气候变化部（ECCC）及加拿大卫生部",
                    "status": "强制生效",
                    "effective_date": "2013-03-14（持续修订纳入 DP/DBDPE 及取消部分 PFAS 豁免）",
                    "source_ref": "Canadian Environmental Protection Act, 1999 (CEPA) — SOR/2012-285",
                    "applicable_scenarios": "出口加拿大市场的化学物质、水性涂料/树脂/助剂、胶粘剂、塑胶件及制成品。",
                    "controlled_objects": "PFOS、PFOA、长链全氟羧酸（LC-PFCAs）、HBCDD、PBDEs、得克隆（DP）、十溴二苯乙烷（DBDPE）、短链氯化石蜡（SCCP）、多氯化萘（PCN）、三丁基锡（TBT）、石棉、六氯丁二烯（HCBD）。",
                    "core_requirements": "列入禁用附表的有毒物质全面禁止在加拿大制造、使用、销售、要约销售或进口（仅极少数有时限豁免用途例外），检出刻意添加即不符合。",
                    "exemption_rules": "非刻意痕量存在（incidental presence）须有供应链尽职调查证明；部分航空航天/军工/替换件享有有限过渡期。",
                    "calculation_method": "按化学制剂或成品组分全物质筛查判定，禁止刻意添加。",
                },
            },
            "groups": [
                {"code": "GRP_CACEPA_PFAS", "name_zh": "受禁全氟/多氟烷基物质（PFOS / PFOA / LC-PFCAs）", "name_en": "Prohibited PFAS", "kind": "GROUP"},
                {"code": "GRP_CACEPA_FR_POPS", "name_zh": "受禁阻燃剂与持久性有机污染物（PBDE / HBCDD / DP / DBDPE / SCCP / PCN / TBT）", "name_en": "Prohibited Flame Retardants & POPs", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_CACEPA_PFAS", "1763-23-1", "全氟辛烷磺酸（PFOS）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止制造、使用、销售及进口（含涂料/防水防油助剂）", "BAN"),
                make_rule("GRP_CACEPA_PFAS", "335-67-1", "全氟辛酸（PFOA）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止制造、使用、销售及进口", "BAN"),
                make_rule("GRP_CACEPA_PFAS", "375-95-1", "全氟壬酸（PFNA，C9 LC-PFCA）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：长链全氟羧酸（C9–C20）全面禁止", "BAN"),
                make_rule("GRP_CACEPA_PFAS", "335-76-2", "全氟癸酸（PFDA，C10 LC-PFCA）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：长链全氟羧酸（C9–C20）全面禁止", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "1163-19-5", "十溴二苯醚（DecaBDE）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：PBDEs 全面禁止制造、使用、销售及进口", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "25637-99-4", "六溴环十二烷（HBCDD）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止（含发泡聚苯乙烯及涂层阻燃剂）", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "3194-55-6", "1,2,5,6,9,10-六溴环十二烷（HBCDD）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "13560-89-9", "得克隆（Dechlorane Plus, DP）", "BLACKLIST", None, "ppm", "加拿大 CEPA 修订案：禁止制造、使用、销售及进口（除少数限时豁免外）", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "84852-53-9", "十溴二苯乙烷（DBDPE）", "BLACKLIST", None, "ppm", "加拿大 CEPA 修订案：禁止制造、使用、销售及进口（除少数限时豁免外）", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "85535-84-8", "短链氯化石蜡（SCCP, C10-13）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "70776-03-3", "多氯化萘（PCN）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "688-73-3", "三丁基锡（TBT）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止（防污漆及高分子稳定剂）", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "87-68-3", "六氯丁二烯（HCBD）", "BLACKLIST", None, "ppm", "加拿大 CEPA 禁用特定有毒物质法规：全面禁止", "BAN"),
                make_rule("GRP_CACEPA_FR_POPS", "1332-21-4", "石棉", "BLACKLIST", None, "ppm", "加拿大《禁止石棉及含石棉制品法规》（SOR/2018-196）：全面禁止进口、销售与使用", "BAN"),
            ],
        },
        # 5. Middle East GCC / Saudi SASO / UAE Chemicals & Paint Regulations
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "ME_GCC_SASO_CHEMICALS",
                "name_zh": "中东 GCC / 沙特 SASO 涂料与化学品强制法规",
                "name_en": "Middle East GCC GSO / Saudi SASO Paint Lead (90 ppm), VOC & RoHS Regulations",
                "country_region": "中东",
                "industry": "涂料与水性材料,胶粘剂与油墨,电子电器,消费品与玩具",
                "version": "GSO 2530 / SASO 2629 / SASO RoHS (2021-2025)",
                "profile": {
                    "authority": "海湾阿拉伯国家合作委员会标准化组织（GSO）及沙特标准局（SASO）/ 阿联酋 MoIAT",
                    "status": "强制生效（出口沙特须经 SABER 平台清关认证，阿联酋须符合 ECAS/EQM）",
                    "effective_date": "2021-07-09（SASO RoHS）及现行 GSO/SASO 涂料限铅标准",
                    "source_ref": "GSO 2530 / SASO 2629 (Lead in Paints ≤ 90 ppm); Saudi SASO Technical Regulation for Restriction of Hazardous Substances in Electrical and Electronic Equipment (SASO RoHS)",
                    "applicable_scenarios": "出口沙特阿拉伯、阿联酋、卡塔尔、科威特、阿曼、巴林等中东海湾国家的水性建筑涂料、工业防护漆、油墨、胶粘剂、电子产品及消费品。",
                    "controlled_objects": "涂料干膜总铅（≤ 90 ppm，比 RoHS 严 11 倍！）、可溶性/总重金属（Cd/Hg/Cr6+/As/Sb）、SASO RoHS 10 项受限物质、水性涂料甲醛/苯/APEO 及 VOC。",
                    "core_requirements": "中东海湾及沙特强制要求装饰及建筑/工业涂料总铅 ≤ 90 ppm（干膜计），远严于 1000 ppm；出口沙特电子电器须全面符合 SASO RoHS（Cd ≤ 100 ppm，其余 9 项 ≤ 1000 ppm）；水性内墙涂料须控制 VOC 与游离甲醛。",
                    "exemption_rules": "SASO RoHS 豁免条款基本对齐 EU RoHS 附录 III；工业特种防腐漆豁免须在 SABER 认证时提交专项说明。",
                    "calculation_method": "涂料含铅按固化后干膜总铅质量分数（mg/kg = ppm）测定；电子电器按均质材料核算。",
                },
            },
            "groups": [
                {"code": "GRP_ME_LEAD_90PPM", "name_zh": "海湾 GSO / 沙特 SASO 涂料含铅 90 ppm 强制禁令", "name_en": "GCC/SASO 90 ppm Total Lead in Paint Limit", "kind": "GROUP"},
                {"code": "GRP_ME_HEAVY_METALS_ROHS", "name_zh": "沙特 SASO RoHS 及涂料受限重金属/邻苯", "name_en": "Saudi SASO RoHS & Restricted Heavy Metals", "kind": "GROUP"},
                {"code": "GRP_ME_WB_VOC_ADDITIVES", "name_zh": "中东水性涂料 VOC、甲醛与受限溶剂", "name_en": "GCC Waterborne Paint VOC & Restricted Additives", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_ME_LEAD_90PPM", "7439-92-1", "铅", "GROUP_SUM", 90.0, "ppm", "GSO 2530 / 沙特 SASO 2629 / 阿联酋 ECAS：涂料干膜总铅强制上限 ≤ 90 ppm（严禁含铅颜料与催干剂）", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_LEAD_90PPM", "1317-36-8", "一氧化铅（密陀僧）", "GROUP_SUM", 90.0, "ppm", "GSO 2530 / 沙特 SASO 2629：含铅化合物折算总铅 ≤ 90 ppm（干膜计）", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_LEAD_90PPM", "1314-41-6", "四氧化三铅（红丹）", "GROUP_SUM", 90.0, "ppm", "GSO 2530 / 沙特 SASO 2629：含铅防锈颜料折算总铅 ≤ 90 ppm（干膜计）", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_LEAD_90PPM", "7758-97-6", "铬酸铅（铬黄）", "GROUP_SUM", 90.0, "ppm", "GSO 2530 / 沙特 SASO 2629：含铅颜料折算总铅 ≤ 90 ppm（干膜计）", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_LEAD_90PPM", "598-63-0", "碳酸铅", "GROUP_SUM", 90.0, "ppm", "GSO 2530 / 沙特 SASO 2629：含铅化合物折算总铅 ≤ 90 ppm（干膜计）", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "7440-43-9", "镉", "BLACKLIST", 100.0, "ppm", "沙特 SASO RoHS 及海湾消费品标准：均质材料/涂层总镉 ≤ 100 ppm（玩具可迁移镉另限 ≤ 75 ppm）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "7439-97-6", "汞", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS：均质材料汞 ≤ 1000 ppm（建筑涂料严禁刻意添加含汞杀菌剂，可迁移汞 ≤ 60 ppm）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "18540-29-9", "六价铬", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS：均质材料六价铬 ≤ 1000 ppm（玩具/涂层可迁移铬 ≤ 60 ppm）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "117-81-7", "邻苯二甲酸二(2-乙基己基)酯（DEHP）", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS 及 GSO 玩具技术法规：≤ 1000 ppm（0.1%）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "84-74-2", "邻苯二甲酸二丁酯（DBP）", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS 及 GSO 玩具技术法规：≤ 1000 ppm（0.1%）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "85-68-7", "邻苯二甲酸丁苄酯（BBP）", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS 及 GSO 玩具技术法规：≤ 1000 ppm（0.1%）", "LIMIT"),
                make_rule("GRP_ME_HEAVY_METALS_ROHS", "84-69-5", "邻苯二甲酸二异丁酯（DIBP）", "BLACKLIST", 1000.0, "ppm", "沙特 SASO RoHS：≤ 1000 ppm（0.1%）", "LIMIT"),
                make_rule("GRP_ME_WB_VOC_ADDITIVES", "METRIC:ME_GSO_WB_PAINT_VOC", "中东水性建筑涂料 VOC 含量", "BLACKLIST", 100.0, "g/L", "阿联酋绿色建筑规范 / GSO 水性乳胶漆要求：水性内墙/建筑涂料施工态 VOC ≤ 100 g/L（迪拜/阿布扎比绿色项目内墙平光 ≤ 50 g/L）", "LIMIT", ["sector:coating_ink"], "≤ 100 g/L（阿联酋绿色建筑内墙 ≤ 50 g/L）"),
                make_rule("GRP_ME_WB_VOC_ADDITIVES", "50-00-0", "甲醛", "BLACKLIST", 100.0, "ppm", "海湾地区水性乳胶漆及室内建材规范：游离甲醛参考限值 ≤ 100 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_ME_WB_VOC_ADDITIVES", "71-43-2", "苯", "BLACKLIST", 1000.0, "ppm", "中东化学品进口及涂料安全规范：严禁刻意添加苯溶剂，杂质上限 ≤ 1000 ppm（0.1%）", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_ME_WB_VOC_ADDITIVES", "1332-21-4", "石棉", "BLACKLIST", None, "ppm", "海湾 GCC 各国海关全面禁止石棉及含石棉涂料/建材进口", "BAN"),
            ],
        },
        # 6. Africa Core Export Markets Paint & Chemicals Regulations
        {
            "schema_version": "1.0",
            "regulation": {
                "code": "AF_PAINT_CHEMICALS",
                "name_zh": "非洲核心市场（东非 EAC / 南非 / 尼日利亚 / 埃及）涂料与化学品法规",
                "name_en": "Africa Core Markets (EAC EAS 847/848, South Africa SANS, Nigeria SON) Paint Lead 90 ppm & Chemical Restrictions",
                "country_region": "非洲",
                "industry": "涂料与水性材料,胶粘剂与油墨,消费品与玩具",
                "version": "EAC EAS 847/848 / South Africa / Nigeria SON (2024)",
                "profile": {
                    "authority": "东非共同体（EAC / 肯尼亚 KEBS）、南非标准局（SABS）、尼日利亚标准局（SON）、埃及标准局（EOS）",
                    "status": "强制生效（出口肯尼亚 PVoC、尼日利亚 SONCAP、坦桑尼亚 TBS、埃及 GOEIC 装船前清关必检）",
                    "effective_date": "2018–2024 各国陆续强制生效",
                    "source_ref": "EAS 847 / EAS 848 (East African Paint Standards, Total Lead ≤ 90 ppm); South Africa Hazardous Substances Act (Lead in Paint ≤ 90 ppm); Nigeria SON NIS 269 / NESREA Regulations; UNEP Lead Paint Law",
                    "applicable_scenarios": "出口肯尼亚、坦桑尼亚、乌干达、卢旺达、南非、尼日利亚、加纳、喀麦隆、埃及、摩洛哥等非洲核心市场的水性建筑乳胶漆、工业涂料、树脂与胶粘剂。",
                    "controlled_objects": "涂料干膜总铅（强制 ≤ 90 ppm）、禁用重金属（汞/镉/六价铬/砷）、石棉、多氯联苯（PCB）、游离甲醛、苯及水性乳胶漆 VOC。",
                    "core_requirements": "肯尼亚（KEBS）、南非、尼日利亚（SONCAP）、坦桑尼亚、喀麦隆等非洲核心市场已强制实施 90 ppm 涂料含铅上限（干膜计），装船前符合性检验（PVoC / SONCAP）须提供含铅 ≤ 90 ppm 检测报告；全面禁止石棉与 PCB。",
                    "exemption_rules": "部分工业特种防腐漆须在目的国装船前检验（PVoC/SONCAP）声明非消费/非建筑用途并核验当地豁免。",
                    "calculation_method": "按涂料固化后干膜总铅质量分数（mg/kg = ppm，参照国际标准 6503 消解测定）核算。",
                },
            },
            "groups": [
                {"code": "GRP_AF_LEAD_90PPM", "name_zh": "非洲多国强制涂料总铅 ≤ 90 ppm 禁令（EAC / 南非 / 尼日利亚）", "name_en": "Africa Mandatory 90 ppm Total Lead in Paint Ban", "kind": "GROUP"},
                {"code": "GRP_AF_TOXIC_METALS_BANS", "name_zh": "非洲出口涂料与化学品受限重金属及禁用物质", "name_en": "Africa Restricted Heavy Metals & Banned Chemicals", "kind": "GROUP"},
            ],
            "rules": [
                make_rule("GRP_AF_LEAD_90PPM", "7439-92-1", "铅", "GROUP_SUM", 90.0, "ppm", "东非 EAS 847/848（肯尼亚 KEBS PVoC）、南非危险物质法案、尼日利亚 SONCAP：涂料干膜总铅强制上限 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_LEAD_90PPM", "1317-36-8", "一氧化铅", "GROUP_SUM", 90.0, "ppm", "非洲多国涂料含铅法规：含铅原料折算干膜总铅 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_LEAD_90PPM", "1314-41-6", "四氧化三铅（红丹）", "GROUP_SUM", 90.0, "ppm", "非洲多国涂料含铅法规：含铅防锈颜料折算干膜总铅 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_LEAD_90PPM", "7758-97-6", "铬酸铅（铬黄）", "GROUP_SUM", 90.0, "ppm", "非洲多国涂料含铅法规：含铅颜料折算干膜总铅 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_LEAD_90PPM", "598-63-0", "碳酸铅", "GROUP_SUM", 90.0, "ppm", "非洲多国涂料含铅法规：含铅化合物折算干膜总铅 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_LEAD_90PPM", "1344-37-2", "颜料黄 34（铬酸铅/硫酸铅）", "GROUP_SUM", 90.0, "ppm", "非洲多国涂料含铅法规：含铅无机颜料折算干膜总铅 ≤ 90 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "7439-97-6", "汞", "BLACKLIST", 10.0, "ppm", "东非 EAS / 水俣公约缔约国涂料管控：严禁含汞杀菌剂与颜料，痕量上限 ≤ 10 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "7440-43-9", "镉", "BLACKLIST", 100.0, "ppm", "非洲出口建筑/消费品涂料标准：禁止含镉颜料，上限 ≤ 100 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "18540-29-9", "六价铬", "BLACKLIST", 100.0, "ppm", "非洲出口涂料标准：严禁铬酸盐颜料，六价铬上限 ≤ 100 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "7440-38-2", "砷", "BLACKLIST", 100.0, "ppm", "非洲出口涂料标准：总砷参考上限 ≤ 100 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "71-43-2", "苯", "BLACKLIST", 1000.0, "ppm", "非洲出口涂料及胶粘剂安全规范：严禁苯作为溶剂，杂质上限 ≤ 1000 ppm", "LIMIT", ["sector:coating_ink", "sector:adhesive"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "50-00-0", "甲醛", "BLACKLIST", 100.0, "ppm", "东非/南非水性乳胶漆规范：游离甲醛参考限值 ≤ 100 ppm", "LIMIT", ["sector:coating_ink"]),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "1332-21-4", "石棉", "BLACKLIST", None, "ppm", "南非、埃及及东非多国全面禁止石棉及含石棉建材涂料进口", "BAN"),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "1336-36-3", "多氯联苯（PCB）", "BLACKLIST", None, "ppm", "斯德哥尔摩公约非洲缔约国全面禁止进口与使用", "BAN"),
                make_rule("GRP_AF_TOXIC_METALS_BANS", "METRIC:AF_WB_EMULSION_VOC", "非洲水性乳胶漆 VOC 含量", "BLACKLIST", 100.0, "g/L", "东非 EAS 847 / 南非水性乳胶漆标准参考：水性建筑乳胶漆施工态 VOC ≤ 100 g/L", "LIMIT", ["sector:coating_ink"], "≤ 100 g/L（水性乳胶漆）"),
            ],
        },
    ]

    for pack in packs:
        code = pack["regulation"]["code"]
        out_path = REG_DIR / f"{code.lower()}.json"
        with out_path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(json.dumps(pack, ensure_ascii=False, indent=2) + "\n")
        print(f"Created {out_path.relative_to(ROOT).as_posix()} ({len(pack['rules'])} rules)")


if __name__ == "__main__":
    standardize_existing_packs()
    build_new_export_packs()
