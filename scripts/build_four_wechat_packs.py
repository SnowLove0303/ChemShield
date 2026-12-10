#!/usr/bin/env python3
"""
Build 4 WeChat-archive-derived L1 regulation packs and 2 incremental upgrades
(bringing ChemShield from 31 to 35 authoritative regulations):
  1. CN_HJ_ECOLABEL_COATINGS (China Eco-Label Ten-Ring HJ 2537-2014 / HJ/T 414-2007 / HJ 2541-2016)
  2. CN_CONTROLLED_CHEMICALS_THREE_LISTS (China Precursor / Explosive Precursor / Strictly Restricted Toxic Lists)
  3. US_EU_FCM_COATINGS (US FDA 21 CFR 175.300/175.105/176.170 & EU (EU) No 10/2011 & (EU) 2024/3190 & Swiss SR 817.023.21)
  4. TW_TCCSCA_CONTROLLED (Taiwan TCCSCA Toxic & Concern Chemical Substances including 2025-2026 PFAS updates)
  + Upgrade 1: IKEA_IOS_MAT (add 2026-08 IOS-MAT-0207 amendment: 111-76-2, 15625-89-5)
  + Upgrade 2: EU_REACH_SVHC (add SGS 254th potential SVHC warning: 108-46-3 Resorcinol)
"""

from __future__ import annotations

import json
import re
from collections import defaultdict
from pathlib import Path

REPO_ROOT = Path(r"F:\项目\通用级法律法规系统")
REG_DIR = REPO_ROOT / "schemas" / "regulations"
SRC_MD_DIR = REPO_ROOT / "schemas" / "sources"


def is_valid_cas(cas: str) -> bool:
    m = re.fullmatch(r"([1-9]\d{1,6})-(\d{2})-(\d)", cas.strip())
    if not m:
        return False
    digits = m.group(1) + m.group(2)
    check = int(m.group(3))
    return (sum(int(c) * (i + 1) for i, c in enumerate(reversed(digits))) % 10) == check


def clean_text(s: str) -> str:
    return re.sub(r"\s+", " ", (s or "").replace("·", " ").replace("\r", " ").replace("\n", " ")).strip()


def make_rule(
    group_code: str,
    cas_no: str,
    name: str,
    limit_value: float | None,
    limit_unit: str,
    limit_text: str,
    scope: str,
    control_type: str = "LIMIT",
    rule_mode: str = "BLACKLIST",
    tags: list[str] | None = None,
) -> dict:
    return {
        "group_code": group_code,
        "cas_no": cas_no.strip(),
        "substance_name": clean_text(name)[:140],
        "rule_mode": rule_mode,
        "limit_value": limit_value,
        "limit_unit": limit_unit,
        "limit_text": clean_text(limit_text),
        "scope": clean_text(scope)[:280],
        "control_type": control_type,
        "applicable_tags": tags or ["sector:general"],
    }


def build_source_md(pack: dict, intro_md: str) -> str:
    reg = pack["regulation"]
    prof = reg["profile"]
    lines = [
        f"# {reg['name_zh']}（{reg['code']}）权威法规源文件",
        "",
        intro_md.strip(),
        "",
        "## 法规元数据与官方出处",
        "",
        f"- **法规编码**：`{reg['code']}`",
        f"- **中文名称**：{reg['name_zh']}",
        f"- **英文名称**：{reg.get('name_en') or ''}",
        f"- **适用国家/地区**：{reg['country_region']}",
        f"- **适用行业**：{reg['industry']}",
        f"- **当前版本**：{reg['version']}",
        f"- **发布/主管机构**：{prof.get('authority') or ''}",
        f"- **生效状态**：{prof.get('status') or ''}（生效日期：{prof.get('effective_date') or ''}）",
        f"- **官方出处**：{prof.get('source_ref') or ''}",
        f"- **核算/测试方法**：{prof.get('calculation_method') or ''}",
        f"- **豁免总则**：{prof.get('exemption_rules') or ''}",
        "",
        f"## 分组汇总（共 {len(pack['groups'])} 组，{len(pack['rules'])} 条规则）",
        "",
    ]
    by_grp: dict[str, list[dict]] = defaultdict(list)
    for r in pack["rules"]:
        by_grp[r.get("group_code") or "UNGROUPED"].append(r)

    for g in pack["groups"]:
        g_rules = by_grp.get(g["code"], [])
        samples = "、".join(
            f"{r['cas_no']}({(r.get('substance_name') or '')[:22]})" for r in g_rules[:8]
        )
        lines.append(f"### {g['name_zh']} (`{g['code']}`)")
        lines.append(f"- **规则数量**：{len(g_rules)} 条")
        if samples:
            lines.append(f"- **代表物质 CAS**：{samples}")
        lines.append("")
    return "\n".join(lines).strip() + "\n"


def make_group(code: str, name_zh: str, name_en: str, kind: str = "GROUP") -> dict:
    return {"code": code, "name_zh": name_zh, "name_en": name_en, "kind": kind}


def make_source_doc(doc_id: str, title: str, official_ref: str, source_url: str, source_path: str) -> dict:
    return {
        "doc_id": doc_id,
        "title": title,
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": official_ref,
        "source_url": source_url,
        "source_path": source_path,
        "content_markdown": "",
    }


def write_pack_and_source(pack_filename: str, source_filename: str, pack: dict, intro_md: str) -> None:
    pack = {"schema_version": "1.0", **pack}
    # Deduplicate (group_code, cas_no) & validate every CAS first so counts in MD are exact
    deduped_rules = []
    seen_keys = set()
    for r in pack["rules"]:
        c = r["cas_no"].strip()
        assert c.startswith("METRIC:") or is_valid_cas(c), f"Invalid CAS {c} in {pack_filename}"
        key = (r.get("group_code"), c)
        if key in seen_keys:
            continue
        seen_keys.add(key)
        deduped_rules.append(r)
    pack["rules"] = deduped_rules

    source_md = build_source_md(pack, intro_md).replace("·", " ")
    SRC_MD_DIR.mkdir(parents=True, exist_ok=True)
    (SRC_MD_DIR / source_filename).write_text(source_md, encoding="utf-8", newline="\n")

    if pack["regulation"].get("source_documents"):
        pack["regulation"]["source_documents"][0]["content_markdown"] = source_md
        pack["regulation"]["source_documents"][0]["source_path"] = f"schemas/sources/{source_filename}"

    raw_json = json.dumps(pack, ensure_ascii=False, indent=2).replace("·", " ")
    assert "·" not in raw_json, f"Middle dot detected in {pack_filename}"
    (REG_DIR / pack_filename).write_text(raw_json + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] {pack_filename}: {len(pack['groups'])} groups, {len(pack['rules'])} rules")


# ---------------------------------------------------------------------------
# 1. CN_HJ_ECOLABEL_COATINGS (中国环境标志十环认证：HJ 2537-2014 / HJ/T 414-2007 / HJ 2541-2016)
# ---------------------------------------------------------------------------
def build_cn_hj_ecolabel() -> None:
    tags = ["sector:coatings", "sector:adhesives", "market:cn"]
    groups = [
        make_group("GRP_HJ_GLYCOL_ETHERS", "十环认证限制乙二醇醚及其酯类（HJ 2537-2014 / HJ 2541-2016）", "Glycol Ethers and Esters"),
        make_group("GRP_HJ_BENZENE_SERIES", "十环认证苯系物总量与禁用苯（HJ 2537-2014 / HJ/T 414-2007）", "Benzene Series Compounds"),
        make_group("GRP_HJ_HALOGENATED_HC", "十环认证禁用卤代烃类溶剂（HJ 2537-2014 / HJ 2541-2016）", "Halogenated Hydrocarbons"),
        make_group("GRP_HJ_APEO", "十环认证禁用烷基酚聚氧乙烯醚（APEO）", "Alkylphenol Ethoxylates (APEO)"),
        make_group("GRP_HJ_FORMALDEHYDE_ISOCYANATE", "十环认证游离甲醛与游离二异氰酸酯限量", "Free Formaldehyde and Diisocyanates"),
        make_group("GRP_HJ_PHTHALATES", "十环认证受限邻苯二甲酸酯类增塑剂", "Restricted Phthalates"),
        make_group("GRP_HJ_SOLUBLE_METALS", "十环认证可溶性重金属限量（铅/镉/铬/汞）", "Soluble Heavy Metals"),
    ]

    rules: list[dict] = []

    glycol_ethers = [
        ("109-86-4", "乙二醇甲醚", 300.0),
        ("110-49-6", "乙二醇甲醚醋酸酯", 300.0),
        ("110-80-5", "乙二醇乙醚", 300.0),
        ("111-15-9", "乙二醇乙醚醋酸酯", 300.0),
        ("110-71-4", "乙二醇二甲醚", 300.0),
        ("629-14-1", "乙二醇二乙醚", 300.0),
        ("111-96-6", "二乙二醇二甲醚", 300.0),
        ("112-36-7", "二乙二醇二乙醚", 300.0),
        ("112-49-2", "三乙二醇二甲醚", 300.0),
        ("111-76-2", "乙二醇丁醚", 300.0),
        ("112-07-2", "乙二醇丁醚醋酸酯", 300.0),
        ("111-77-3", "二乙二醇甲醚", 300.0),
        ("112-34-5", "二乙二醇丁醚", 300.0),
        ("1589-47-5", "2-甲氧基丙醇", 300.0),
        ("70657-70-4", "2-甲氧基丙醇醋酸酯", 300.0),
    ]
    for cas, name, lim in glycol_ethers:
        rules.append(
            make_rule(
                "GRP_HJ_GLYCOL_ETHERS",
                cas,
                name,
                lim,
                "ppm",
                "总和 <= 300 mg/kg（不得人为添加）",
                "依据 HJ 2537-2014 水性涂料与 HJ 2541-2016 胶粘剂要求，乙二醇醚及其酯类总和不得超过 300 mg/kg，且不得人为添加。",
                "LIMIT",
                tags=tags,
            )
        )

    benzene_series = [
        ("71-43-2", "苯", 0.0, "BAN", "不得人为添加（检出限以下）", "依据 HJ 2537-2014 与 HJ 2541-2016，严禁将苯作为溶剂或原料人为添加。"),
        ("108-88-3", "甲苯", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014，水性内墙涂料苯、甲苯、二甲苯及乙苯总和限值 100 mg/kg，外墙及水性木器涂料 300 mg/kg。"),
        ("100-41-4", "乙苯", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014，乙苯计入苯系物总量管控，内墙限值 100 mg/kg，外墙及木器涂料 300 mg/kg。"),
        ("1330-20-7", "二甲苯（混合异构体）", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014 与 HJ 2541-2016，二甲苯计入苯系物总量限值管控。"),
        ("95-47-6", "邻二甲苯", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014，邻二甲苯计入苯系物总量限值管控。"),
        ("108-38-3", "间二甲苯", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014，间二甲苯计入苯系物总量限值管控。"),
        ("106-42-3", "对二甲苯", 100.0, "LIMIT", "苯系物总和 <= 100 mg/kg（内墙）/ <= 300 mg/kg（外墙木器）", "依据 HJ 2537-2014，对二甲苯计入苯系物总量限值管控。"),
    ]
    for cas, name, lim, ct, ltxt, sc in benzene_series:
        rules.append(make_rule("GRP_HJ_BENZENE_SERIES", cas, name, lim, "ppm", ltxt, sc, ct, tags=tags))

    halogenated = [
        ("75-09-2", "二氯甲烷"),
        ("67-66-3", "三氯甲烷（氯仿）"),
        ("56-23-5", "四氯化碳"),
        ("75-34-3", "1,1-二氯乙烷"),
        ("107-06-2", "1,2-二氯乙烷"),
        ("71-55-6", "1,1,1-三氯乙烷"),
        ("79-00-5", "1,1,2-三氯乙烷"),
        ("78-87-5", "1,2-二氯丙烷"),
        ("79-01-6", "三氯乙烯"),
        ("127-18-4", "四氯乙烯"),
        ("95-50-1", "邻二氯苯"),
        ("106-46-7", "对二氯苯"),
    ]
    for cas, name in halogenated:
        rules.append(
            make_rule(
                "GRP_HJ_HALOGENATED_HC",
                cas,
                name,
                500.0,
                "ppm",
                "卤代烃总和 <= 500 mg/kg（不得人为添加）",
                "依据 HJ 2537-2014 水性涂料及 HJ 2541-2016 胶粘剂要求，卤代烃溶剂不得人为添加，检出总量不超过 500 mg/kg。",
                "LIMIT",
                tags=tags,
            )
        )

    apeos = [
        ("25154-52-3", "壬基酚（混合异构体）"),
        ("104-40-5", "4-壬基酚"),
        ("84852-15-3", "4-支链壬基酚"),
        ("9016-45-9", "壬基酚聚氧乙烯醚（NPEO）"),
        ("26027-38-3", "对壬基酚聚氧乙烯醚"),
        ("68412-54-4", "支链壬基酚聚氧乙烯醚"),
        ("140-66-9", "4-叔辛基酚"),
        ("1806-26-4", "4-辛基酚"),
        ("9002-93-1", "辛基酚聚氧乙烯醚（OPEO）"),
        ("9036-19-5", "对叔辛基酚聚氧乙烯醚"),
    ]
    for cas, name in apeos:
        rules.append(
            make_rule(
                "GRP_HJ_APEO",
                cas,
                name,
                1000.0,
                "ppm",
                "<= 1000 mg/kg（不得人为添加）",
                "依据 HJ 2537-2014 与 HJ 2541-2016，烷基酚聚氧乙烯醚（APEO）及对应烷基酚不得人为添加，总量限值 1000 mg/kg。",
                "LIMIT",
                tags=tags,
            )
        )

    form_iso = [
        ("50-00-0", "甲醛（游离甲醛）", 50.0, "ppm", "<= 50 mg/kg（水性内墙）/ <= 100 mg/kg（外墙木器及水基胶）", "依据 HJ 2537-2014，水性内墙涂料游离甲醛限值 50 mg/kg，外墙涂料、水性木器涂料及 HJ 2541-2016 水基胶粘剂限值 100 mg/kg。"),
        ("584-84-9", "2,4-甲苯二异氰酸酯（2,4-TDI）", 1000.0, "ppm", "游离 TDI <= 1000 mg/kg（0.1%）", "依据 HJ/T 414-2007 与 HJ 2541-2016 聚氨酯类涂料及胶粘剂要求，游离 TDI 含量不得超过 0.1%（1000 mg/kg）。"),
        ("91-08-7", "2,6-甲苯二异氰酸酯（2,6-TDI）", 1000.0, "ppm", "游离 TDI <= 1000 mg/kg（0.1%）", "依据 HJ/T 414-2007 与 HJ 2541-2016，游离 TDI 异构体总和不得超过 0.1%（1000 mg/kg）。"),
        ("26471-62-5", "甲苯二异氰酸酯（TDI 混合异构体）", 1000.0, "ppm", "游离 TDI <= 1000 mg/kg（0.1%）", "依据 HJ/T 414-2007 与 HJ 2541-2016，游离 TDI 总量不得超过 0.1%（1000 mg/kg）。"),
        ("822-06-0", "六亚甲基二异氰酸酯（HDI 单体）", 2000.0, "ppm", "游离 HDI <= 2000 mg/kg（0.2%）", "参照国内涂料大厂十环配套固化剂标准，水性聚氨酯固化剂中游离 HDI 单体应严控在 0.2%（2000 mg/kg）以内。"),
        ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯（MDI）", 1000.0, "ppm", "游离二异氰酸酯 <= 1000 mg/kg（0.1%）", "依据 HJ 2541-2016 聚氨酯胶粘剂环保要求，严格控制游离二异氰酸酯单体残留。"),
    ]
    for cas, name, lim, unit, ltxt, sc in form_iso:
        rules.append(make_rule("GRP_HJ_FORMALDEHYDE_ISOCYANATE", cas, name, lim, unit, ltxt, sc, "LIMIT", tags=tags))

    phthalates = [
        ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯（DEHP）"),
        ("84-74-2", "邻苯二甲酸二丁酯（DBP）"),
        ("85-68-7", "邻苯二甲酸丁苄酯（BBP）"),
        ("84-69-5", "邻苯二甲酸二异丁酯（DIBP）"),
        ("117-84-0", "邻苯二甲酸二正辛酯（DNOP）"),
        ("28553-12-0", "邻苯二甲酸二异壬酯（DINP）"),
        ("26761-40-0", "邻苯二甲酸二异癸酯（DIDP）"),
    ]
    for cas, name in phthalates:
        rules.append(
            make_rule(
                "GRP_HJ_PHTHALATES",
                cas,
                name,
                1000.0,
                "ppm",
                "总和 <= 1000 mg/kg（0.1%，不得人为添加）",
                "依据 HJ 2537-2014 与 HJ 2541-2016，受限邻苯二甲酸酯类增塑剂不得人为添加，总和限值 1000 mg/kg。",
                "LIMIT",
                tags=tags,
            )
        )

    metals = [
        ("7439-92-1", "铅（以可溶性铅计）", 90.0, "可溶性铅 <= 90 mg/kg"),
        ("7440-43-9", "镉（以可溶性镉计）", 75.0, "可溶性镉 <= 75 mg/kg"),
        ("7440-47-3", "铬（以可溶性铬计）", 60.0, "可溶性铬 <= 60 mg/kg"),
        ("18540-29-9", "六价铬", 60.0, "可溶性铬 <= 60 mg/kg（且不得人为添加六价铬化合物）"),
        ("7439-97-6", "汞（以可溶性汞计）", 60.0, "可溶性汞 <= 60 mg/kg（不得人为添加汞化合物）"),
        ("7758-97-6", "铬酸铅", 90.0, "含铅及六价铬颜料禁止人为添加（可溶性铅 <= 90 mg/kg）"),
        ("1309-60-0", "二氧化铅", 90.0, "含铅化合物受可溶性铅 <= 90 mg/kg 限制"),
    ]
    for cas, name, lim, ltxt in metals:
        rules.append(
            make_rule(
                "GRP_HJ_SOLUBLE_METALS",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据 HJ 2537-2014 与 HJ/T 414-2007，涂料产品可溶性重金属限量要求为铅 <= 90 mg/kg、镉 <= 75 mg/kg、铬 <= 60 mg/kg、汞 <= 60 mg/kg。",
                "LIMIT",
                tags=tags,
            )
        )

    pack = {
        "regulation": {
            "code": "CN_HJ_ECOLABEL_COATINGS",
            "name_zh": "中国环境标志（十环认证）涂料与胶粘剂标准（HJ 2537 / HJ 2541 / HJ/T 414）",
            "name_en": "China Environmental Labeling Technical Requirements for Coatings and Adhesives",
            "country_region": "中国",
            "industry": "涂料与水性材料,胶粘剂与油墨",
            "version": "HJ 2537-2014 / HJ 2541-2016 / HJ/T 414-2007 现行版",
            "profile": {
                "authority": "中国生态环境部（原环境保护部）",
                "status": "现行有效",
                "effective_date": "2014-07-01 / 2016-05-01",
                "source_ref": "HJ 2537-2014《环境标志产品技术要求 水性涂料》、HJ 2541-2016《环境标志产品技术要求 胶粘剂》、HJ/T 414-2007《室内装饰装修用溶剂型木器涂料》",
                "calculation_method": "按产品施工状态或液态配方质量分数（mg/kg，ppm）核算，乙二醇醚类、苯系物、卤代烃、邻苯二甲酸酯按组加和判定。",
                "exemption_rules": "外墙涂料与水性木器涂料苯系物总和放宽至 300 mg/kg、游离甲醛放宽至 100 mg/kg；本库默认以最严内墙涂料限值触发风险预警。",
            },
            "source_documents": [
                make_source_doc(
                    "cn_hj_ecolabel_coatings_authoritative",
                    "中国环境标志（十环认证）涂料与胶粘剂标准权威说明",
                    "HJ 2537-2014 / HJ 2541-2016 / HJ/T 414-2007",
                    "https://www.mee.gov.cn/",
                    "schemas/sources/cn_hj_ecolabel_coatings.md",
                )
            ],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本法规包整合中国环境标志（十环认证）在涂料、水性材料与胶粘剂领域的三大核心标准："
        "`HJ 2537-2014`（水性涂料）、`HJ 2541-2016`（胶粘剂）与 `HJ/T 414-2007`（室内装饰装修用溶剂型木器涂料），"
        "满足北新嘉宝莉、立邦、三棵树等国内头部涂料企业的原材料十环合规准入核查需求。"
    )
    write_pack_and_source("cn_hj_ecolabel_coatings.json", "cn_hj_ecolabel_coatings.md", pack, intro)


# ---------------------------------------------------------------------------
# 2. CN_CONTROLLED_CHEMICALS_THREE_LISTS (中国易制毒 + 易制爆 + 严格限制有毒化学品三清单)
# ---------------------------------------------------------------------------
def build_cn_three_lists() -> None:
    tags = ["sector:general", "market:cn"]
    groups = [
        make_group("GRP_CN_PRECURSOR_C1", "第一类易制毒化学品（公安部高危管制前体）", "Class I Drug Precursors"),
        make_group("GRP_CN_PRECURSOR_C2", "第二类易制毒化学品（管制化学配剂）", "Class II Drug Precursors"),
        make_group("GRP_CN_PRECURSOR_C3", "第三类易制毒化学品（常用管制溶剂与酸碱）", "Class III Drug Precursors"),
        make_group("GRP_CN_EXPLOSIVE_PRECURSORS", "易制爆危险化学品名录（公安部 2017 年版）", "Explosive Precursor Hazardous Chemicals"),
        make_group("GRP_CN_STRICTLY_RESTRICTED_TOXICS", "中国严格限制的有毒化学品名录（2023/2025 年版）", "Strictly Restricted Toxic Chemicals"),
    ]

    rules: list[dict] = []

    precursor_c1 = [
        ("103-79-7", "1-苯基-2-丙酮"),
        ("4676-39-5", "3,4-亚甲基二氧苯基-2-丙酮"),
        ("120-57-0", "胡椒醛（洋茉莉醛）"),
        ("94-59-7", "黄樟素"),
        ("120-58-1", "异黄樟素"),
        ("118-92-3", "邻氨基苯甲酸"),
        ("299-42-3", "麻黄素（麻黄碱）"),
        ("90-82-4", "伪麻黄素（伪麻黄碱）"),
        ("14838-15-4", "去甲麻黄素（苯丙醇胺）"),
        ("60-79-7", "麦角新碱"),
        ("113-15-5", "麦角胺"),
        ("82-58-6", "麦角酸"),
        ("21409-26-7", "4-苯胺基-N-苯乙基哌啶（ANPP）"),
        ("39742-60-4", "N-苯乙基-4-哌啶酮（NPP）"),
        ("288573-56-8", "4-苯胺基-1-叔丁氧羰基哌啶（4-AP）"),
        ("5449-12-7", "α-苯乙酰乙酸甲酯（MAPA）"),
        ("13605-48-6", "3,4-亚甲基二氧苯基-2-丙酮缩水甘油酸甲酯"),
        ("20320-59-6", "α-苯乙酰乙腈（APAAN）"),
    ]
    for cas, name in precursor_c1:
        rules.append(
            make_rule(
                "GRP_CN_PRECURSOR_C1",
                cas,
                name,
                0.0,
                "ppm",
                "第一类易制毒化学品（严禁擅自采购使用，须公安许可）",
                "列入《易制毒化学品的分类和品种目录》第一类，生产、经营、购买、运输与进出口须取得公安机关及主管部门严格许可。",
                "BAN",
                tags=tags,
            )
        )

    precursor_c2 = [
        ("103-82-2", "苯乙酸"),
        ("108-24-7", "醋酸酐（乙酸酐）"),
        ("67-66-3", "三氯甲烷（氯仿）"),
        ("60-29-7", "乙醚"),
        ("110-89-4", "哌啶"),
        ("7726-95-6", "溴素"),
        ("93-55-0", "1-苯基-1-丙酮（苯丙酮）"),
        ("1451-82-7", "2-溴-4-甲基苯丙酮"),
        ("5337-93-9", "4-甲基苯丙酮"),
    ]
    for cas, name in precursor_c2:
        rules.append(
            make_rule(
                "GRP_CN_PRECURSOR_C2",
                cas,
                name,
                0.0,
                "ppm",
                "第二类易制毒化学品（须备案证明与双人双锁台账管理）",
                "列入《易制毒化学品的分类和品种目录》第二类，含该组分之混合物须核实公安备案与流向申报要求。",
                "TRAINING_OR_PROCESS",
                tags=tags,
            )
        )

    precursor_c3 = [
        ("108-88-3", "甲苯"),
        ("67-64-1", "丙酮"),
        ("78-93-3", "甲基乙基酮（丁酮）"),
        ("7722-64-7", "高锰酸钾"),
        ("7664-93-9", "硫酸"),
        ("7647-01-0", "盐酸"),
        ("96-48-0", "γ-丁内酯（GBL）"),
    ]
    for cas, name in precursor_c3:
        rules.append(
            make_rule(
                "GRP_CN_PRECURSOR_C3",
                cas,
                name,
                0.0,
                "ppm",
                "第三类易制毒化学品（须购买备案与使用台账登记）",
                "列入《易制毒化学品的分类和品种目录》第三类，常规溶剂或酸碱混合物在境内采购及大厂 HSE 登记时须如实申报。",
                "TRAINING_OR_PROCESS",
                tags=tags,
            )
        )

    explosive_precursors = [
        ("7697-37-2", "硝酸"),
        ("6484-52-2", "硝酸铵"),
        ("7757-79-1", "硝酸钾"),
        ("7631-99-4", "硝酸钠"),
        ("10022-31-8", "硝酸钡"),
        ("10042-76-9", "硝酸锶"),
        ("7761-88-8", "硝酸银"),
        ("10099-74-8", "硝酸铅"),
        ("10124-37-5", "硝酸钙"),
        ("10377-60-3", "硝酸镁"),
        ("10025-91-9", "三氯化锑"),
        ("3811-04-9", "氯酸钾"),
        ("7775-09-9", "氯酸钠"),
        ("7601-90-3", "高氯酸"),
        ("7778-74-7", "高氯酸钾"),
        ("7601-89-0", "高氯酸钠"),
        ("7790-98-9", "高氯酸铵"),
        ("7791-03-9", "高氯酸锂"),
        ("7778-50-9", "重铬酸钾"),
        ("10588-01-9", "重铬酸钠"),
        ("7789-09-5", "重铬酸铵"),
        ("7722-84-1", "过氧化氢（双氧水，含量 >= 8%）"),
        ("1313-60-6", "过氧化钠"),
        ("17014-71-0", "过氧化钾"),
        ("1304-29-6", "过氧化钡"),
        ("1305-79-9", "过氧化钙"),
        ("1335-26-8", "过氧化镁"),
        ("1314-22-3", "过氧化锌"),
        ("94-36-0", "过氧化二苯甲酰（BPO）"),
        ("1338-23-4", "过氧化甲乙酮"),
        ("79-21-0", "过氧乙酸"),
        ("7722-64-7", "高锰酸钾"),
        ("10101-50-5", "高锰酸钠"),
        ("7723-14-0", "红磷"),
        ("7704-34-9", "硫磺"),
        ("7429-90-5", "铝粉"),
        ("7439-95-4", "镁粉"),
        ("7440-66-6", "锌粉"),
        ("7440-23-5", "金属钠"),
        ("7440-09-7", "金属钾"),
        ("7439-93-2", "金属锂"),
        ("16940-66-2", "硼氢化钠"),
        ("13762-51-1", "硼氢化钾"),
        ("16853-85-3", "氢化铝锂"),
        ("100-97-0", "六亚甲基四胺（乌洛托品）"),
        ("75-52-5", "硝基甲烷"),
        ("79-24-3", "硝基乙烷"),
        ("74-89-5", "一甲胺"),
        ("107-15-3", "乙二胺"),
        ("115-77-5", "季戊四醇"),
        ("88-89-1", "2,4,6-三硝基苯酚（苦味酸）"),
        ("121-14-2", "2,4-二硝基甲苯"),
        ("606-20-2", "2,6-二硝基甲苯"),
        ("99-65-0", "间二硝基苯"),
        ("100-25-4", "对二硝基苯"),
        ("7775-27-1", "过硫酸钠"),
        ("7727-21-1", "过硫酸钾"),
        ("7727-54-0", "过硫酸铵"),
        ("10544-72-6", "四氧化二氮"),
        ("7783-06-4", "硫化氢"),
    ]
    for cas, name in explosive_precursors:
        rules.append(
            make_rule(
                "GRP_CN_EXPLOSIVE_PRECURSORS",
                cas,
                name,
                0.0,
                "ppm",
                "易制爆危险化学品（须实名登记、治安备案及流向监控）",
                "列入公安部《易制爆危险化学品名录（2017年版）》，涉及生产、储存、购买与大厂 HSE 准入时须申报并落实治安管控。",
                "TRAINING_OR_PROCESS",
                tags=tags,
            )
        )

    strictly_restricted = [
        ("1763-23-1", "全氟辛基磺酸（PFOS）"),
        ("2795-39-3", "全氟辛基磺酸钾"),
        ("307-35-7", "全氟辛基磺酰氟（PFOSF）"),
        ("335-67-1", "全氟辛酸（PFOA）"),
        ("3825-26-1", "全氟辛酸铵（APFO）"),
        ("355-46-4", "全氟己基磺酸（PFHxS）"),
        ("7439-97-6", "汞"),
        ("7487-94-7", "氯化汞"),
        ("21908-53-2", "氧化汞"),
        ("1600-27-7", "乙酸汞"),
        ("75-74-1", "四甲基铅"),
        ("78-00-2", "四乙基铅"),
        ("85535-84-8", "短链氯化石蜡（C10-C13，SCCP）"),
        ("25637-99-4", "六溴环十二烷（HBCDD）"),
        ("3194-55-6", "1,2,5,6,9,10-六溴环十二烷"),
        ("1163-19-5", "十溴二苯醚（DecaBDE）"),
        ("32534-81-9", "五溴二苯醚"),
        ("32536-52-0", "八溴二苯醚"),
        ("1336-36-3", "多氯联苯（PCBs）"),
        ("56-35-9", "氧化双(三丁基锡)（TBTO）"),
        ("1461-22-9", "氯化三丁基锡"),
        ("12001-28-4", "青石棉"),
        ("12172-73-5", "铁石棉"),
        ("12001-29-5", "温石棉"),
        ("118-74-1", "六氯苯（HCB）"),
        ("87-86-5", "五氯苯酚（PCP）"),
        ("87-68-3", "六氯丁二烯（HCBD）"),
        ("13560-89-9", "得克隆（Dechlorane Plus）"),
        ("25973-55-1", "UV-328"),
        ("72-43-5", "甲氧滴滴涕"),
    ]
    for cas, name in strictly_restricted:
        rules.append(
            make_rule(
                "GRP_CN_STRICTLY_RESTRICTED_TOXICS",
                cas,
                name,
                0.0,
                "ppm",
                "中国严格限制的有毒化学品（进出口须办环境管理放行通知单）",
                "列入生态环境部、商务部与海关总署联合发布的《中国严格限制的有毒化学品名录》，进出口须申领环境管理放行通知单。",
                "BAN",
                tags=tags,
            )
        )

    pack = {
        "regulation": {
            "code": "CN_CONTROLLED_CHEMICALS_THREE_LISTS",
            "name_zh": "中国危险与重点管制化学品三清单（易制毒/易制爆/严格限制有毒）",
            "name_en": "China Controlled Chemical Three Lists (Precursors, Explosive Precursors, Strictly Restricted Toxics)",
            "country_region": "中国",
            "industry": "全行业通用,涂料与水性材料,胶粘剂与油墨",
            "version": "易制毒目录（2024-2025修订）/ 易制爆名录（2017）/ 严格限制有毒名录（2023-2025）",
            "profile": {
                "authority": "公安部、生态环境部、商务部、海关总署",
                "status": "现行有效",
                "effective_date": "2023-01-01 / 2024-09-01",
                "source_ref": "《易制毒化学品的分类和品种目录》、公安部《易制爆危险化学品名录（2017年版）》、《中国严格限制的有毒化学品名录》",
                "calculation_method": "按配方或原料 CAS 号精确命中识别；第一类易制毒与严格限制有毒化学品触发高危禁止/许可阻断，第二/三类易制毒及易制爆触发强制申报与台账管控警示。",
                "exemption_rules": "部分低浓度混合物（如过氧化氢低于 8%）在公安治安管控中存在豁免情形，但填报阿克苏诺贝尔 TRAQ 与立邦 HSE 登记表时均须如实披露。",
            },
            "source_documents": [
                make_source_doc(
                    "cn_controlled_chemicals_three_lists_authoritative",
                    "中国危险与重点管制化学品三清单权威说明",
                    "易制毒目录 / 易制爆名录 / 中国严格限制的有毒化学品名录",
                    "https://www.mee.gov.cn/",
                    "schemas/sources/cn_controlled_chemicals_three_lists.md",
                )
            ],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本法规包整合中国境内采购、生产、仓储及大厂准入（阿克苏诺贝尔 TRAQ、立邦 HSE V4.1、PPG 等）必查的三大法定管制清单："
        "《易制毒化学品的分类和品种目录》（一/二/三类）、《易制爆危险化学品名录》与《中国严格限制的有毒化学品名录》。"
    )
    write_pack_and_source(
        "cn_controlled_chemicals_three_lists.json",
        "cn_controlled_chemicals_three_lists.md",
        pack,
        intro,
    )


# ---------------------------------------------------------------------------
# 3. US_EU_FCM_COATINGS (欧美食品接触涂层与胶粘剂法规：FDA 21 CFR + EU 10/2011 + EU 2024/3190 + Swiss)
# ---------------------------------------------------------------------------
def build_us_eu_fcm() -> None:
    tags = ["sector:coatings", "sector:adhesives", "contact:food", "market:eu", "market:na"]
    groups = [
        make_group("GRP_EU_2024_3190_BISPHENOLS", "欧盟 (EU) 2024/3190 食品接触材料双酚及环氧衍生物禁令", "EU 2024/3190 Bisphenols Ban"),
        make_group("GRP_EU_10_2011_MONOMERS_SML", "欧盟 (EU) No 10/2011 与 FDA 21 CFR 175.300 涂层关键单体残留/迁移限制", "FCM Coating Monomers SML"),
        make_group("GRP_EU_US_FCM_PAA_AMINES", "食品接触材料初级芳香胺（PAA）零检出限制", "Primary Aromatic Amines (PAA)"),
        make_group("GRP_EU_US_FCM_ADDITIVES", "食品接触涂层与油墨受限增塑剂、光引发剂与 PFAS", "FCM Restricted Additives and Photoinitiators"),
        make_group("GRP_EU_US_FCM_METALS", "食品接触材料重金属特定迁移与禁限要求", "FCM Heavy Metals SML"),
    ]

    rules: list[dict] = []

    bisphenols = [
        ("80-05-7", "双酚 A（BPA）", 0.0, "BAN", "禁止有意添加（(EU) 2024/3190 全面禁令）", "依据欧盟法规 (EU) 2024/3190（2025-01-20 生效，废止 2018/213），禁止在食品接触清漆、涂层、塑料、油墨与胶粘剂中有意使用双酚 A。"),
        ("80-09-1", "双酚 S（BPS）", 0.0, "BAN", "禁止有意添加（(EU) 2024/3190 危害双酚类）", "双酚 S 具有统一分类生殖毒性与内分泌干扰危害，受欧盟 (EU) 2024/3190 食品接触禁令限制。"),
        ("620-92-8", "双酚 F（BPF）", 0.0, "BAN", "受限双酚替代物（须核查 (EU) 2024/3190 与瑞士清单）", "欧盟食品接触涂层严格管控双酚 F 及相关环氧衍生物，避免有害替代。"),
        ("1478-61-1", "双酚 AF（BPAF）", 0.0, "BAN", "禁止有意添加（(EU) 2024/3190 危害双酚类）", "双酚 AF 属欧盟统一分类危害双酚类，禁止用于食品接触涂层与胶粘剂。"),
        ("77-40-7", "双酚 B（BPB）", 0.0, "BAN", "禁止有意添加（(EU) 2024/3190 危害双酚类）", "双酚 B 属高关注内分泌干扰双酚类，禁止用于食品接触涂层与包装材料。"),
        ("1675-54-3", "双酚 A 二缩水甘油醚（BADGE）", 0.0, "BAN", "禁止用于食品接触涂层（(EU) 2024/3190 与 (EC) 1895/2005）", "依据 (EU) 2024/3190 食品接触双酚衍生物禁令（大容量 >1000L 储罐除外），BADGE 不得用于一般食品接触涂层。"),
        ("2095-03-6", "双酚 F 二缩水甘油醚（BFDGE）", 0.0, "BAN", "禁止使用（(EC) 1895/2005）", "依据欧盟 (EC) 1895/2005 法规，食品接触涂层与胶粘剂禁止使用 BFDGE。"),
    ]
    for cas, name, lim, ct, ltxt, sc in bisphenols:
        rules.append(make_rule("GRP_EU_2024_3190_BISPHENOLS", cas, name, lim, "ppm", ltxt, sc, ct, tags=tags))

    monomers = [
        ("79-06-1", "丙烯酰胺", 0.01, "SML <= 0.01 mg/kg（不得检出）", "欧盟 (EU) No 10/2011 附件 I 规定丙烯酰胺特定迁移限量为不得检出（0.01 mg/kg）。"),
        ("107-13-1", "丙烯腈", 0.01, "SML <= 0.01 mg/kg（不得检出）", "欧盟 (EU) No 10/2011 与 FDA 21 CFR 175.300 均要求丙烯腈单体迁移不得检出（DL=0.01 mg/kg）。"),
        ("75-01-4", "氯乙烯单体（VCM）", 0.01, "残留 <= 1 mg/kg 且 SML 不得检出（0.01 mg/kg）", "欧盟 (EU) No 10/2011 规定材料中残留 <= 1 mg/kg 且迁移不得检出。"),
        ("75-35-4", "偏二氯乙烯", 0.01, "SML 不得检出（0.01 mg/kg）", "欧盟 (EU) No 10/2011 与 FDA 21 CFR 175.300 严格限制偏二氯乙烯单体残留。"),
        ("106-99-0", "1,3-丁二烯", 0.01, "残留 <= 1 mg/kg 且 SML 不得检出", "欧盟 (EU) No 10/2011 规定 1,3-丁二烯残留不得超过 1 mg/kg 且迁移不得检出。"),
        ("50-00-0", "甲醛", 15.0, "SML <= 15 mg/kg", "欧盟 (EU) No 10/2011 附件 I 规定甲醛特定迁移限量 SML = 15 mg/kg。"),
        ("75-07-0", "乙醛", 6.0, "SML <= 6 mg/kg", "欧盟 (EU) No 10/2011 规定乙醛特定迁移限量 SML = 6 mg/kg。"),
        ("108-78-1", "三聚氰胺", 2.5, "SML <= 2.5 mg/kg（婴幼儿用品 1.0 mg/kg）", "欧盟 (EU) No 10/2011 规定三聚氰胺 SML = 2.5 mg/kg，婴幼儿食品接触产品 1.0 mg/kg。"),
        ("108-95-2", "苯酚", 3.0, "SML <= 3 mg/kg", "欧盟 (EU) No 10/2011 规定苯酚 SML = 3 mg/kg，FDA 21 CFR 175.300 亦严格限制酚醛涂层游离酚。"),
        ("100-42-5", "苯乙烯", 40.0, "低残留受控单体（FDA 21 CFR 175.300 / EU 10/2011 修订关注）", "食品接触丙烯酸苯乙烯树脂需严控游离苯乙烯单体残留及迁移。"),
        ("140-88-5", "丙烯酸乙酯", 6.0, "SML(T) <= 6 mg/kg（以丙烯酸计）", "欧盟 (EU) No 10/2011 附件 I 组限值 SML(T) = 6 mg/kg。"),
        ("141-32-2", "丙烯酸丁酯", 6.0, "SML(T) <= 6 mg/kg（以丙烯酸计）", "欧盟 (EU) No 10/2011 附件 I 组限值 SML(T) = 6 mg/kg。"),
        ("80-62-6", "甲基丙烯酸甲酯（MMA）", 6.0, "SML(T) <= 6 mg/kg（以甲基丙烯酸计）", "欧盟 (EU) No 10/2011 附件 I 组限值 SML(T) = 6 mg/kg。"),
        ("584-84-9", "2,4-甲苯二异氰酸酯（TDI）", 1.0, "终产品残留 <= 1 mg/kg（以 NCO 计）", "欧盟 (EU) No 10/2011 附件 I 规定聚氨酯食品接触涂层/胶粘剂终产品中游离异氰酸酯残留 <= 1 mg/kg（以 NCO 计）。"),
        ("91-08-7", "2,6-甲苯二异氰酸酯", 1.0, "终产品残留 <= 1 mg/kg（以 NCO 计）", "欧盟 (EU) No 10/2011 聚氨酯涂层与胶粘剂游离异氰酸酯残留 <= 1 mg/kg。"),
        ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯（MDI）", 1.0, "终产品残留 <= 1 mg/kg（以 NCO 计）", "欧盟 (EU) No 10/2011 规定终产品中游离 MDI 残留 <= 1 mg/kg（以 NCO 计）。"),
        ("822-06-0", "六亚甲基二异氰酸酯（HDI）", 1.0, "终产品残留 <= 1 mg/kg（以 NCO 计）", "欧盟 (EU) No 10/2011 规定终产品中游离 HDI 残留 <= 1 mg/kg（以 NCO 计）。"),
        ("4098-71-9", "异佛尔酮二异氰酸酯（IPDI）", 1.0, "终产品残留 <= 1 mg/kg（以 NCO 计）", "欧盟 (EU) No 10/2011 规定终产品中游离 IPDI 残留 <= 1 mg/kg（以 NCO 计）。"),
        ("106-89-8", "环氧氯丙烷", 1.0, "残留 <= 1 mg/kg 且 SML 不得检出", "欧盟 (EU) No 10/2011 规定环氧树脂原料环氧氯丙烷残留不得超过 1 mg/kg。"),
        ("75-21-8", "环氧乙烷", 1.0, "残留 <= 1 mg/kg 且 SML 不得检出", "欧盟 (EU) No 10/2011 规定环氧乙烷残留不得超过 1 mg/kg。"),
    ]
    for cas, name, lim, ltxt, sc in monomers:
        rules.append(make_rule("GRP_EU_10_2011_MONOMERS_SML", cas, name, lim, "ppm", ltxt, sc, "LIMIT", tags=tags))

    paas = [
        ("62-53-3", "苯胺"),
        ("95-53-4", "邻甲苯胺"),
        ("95-80-7", "2,4-二氨基甲苯"),
        ("101-77-9", "4,4'-二氨基二苯甲烷（MDA）"),
        ("101-80-4", "4,4'-二氨基二苯醚"),
        ("92-87-5", "联苯胺"),
        ("91-94-1", "3,3'-二氯联苯胺"),
        ("90-04-0", "邻氨基苯甲醚"),
        ("106-47-8", "对氯苯胺"),
        ("95-69-2", "4-氯邻甲苯胺"),
        ("120-71-8", "2-甲氧基-5-甲基苯胺"),
        ("101-14-4", "4,4'-亚甲基双(2-氯苯胺)（MOCA）"),
    ]
    for cas, name in paas:
        rules.append(
            make_rule(
                "GRP_EU_US_FCM_PAA_AMINES",
                cas,
                name,
                0.002,
                "ppm",
                "不得检出（CMR 级 PAA <= 0.002 mg/kg，其余 <= 0.01 mg/kg）",
                "依据欧盟 (EU) No 10/2011 附件 II（(EU) 2020/1245 修订），聚氨酯胶粘剂与涂层迁移出的 CMR 1A/1B 级初级芳香胺不得检出（0.002 mg/kg）。",
                "BAN",
                tags=tags,
            )
        )

    additives = [
        ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯（DEHP）", 0.6, "SML <= 0.6 mg/kg（(EU) 2023/1442 修订）"),
        ("84-74-2", "邻苯二甲酸二丁酯（DBP）", 0.12, "SML <= 0.12 mg/kg（(EU) 2023/1442 修订）"),
        ("85-68-7", "邻苯二甲酸丁苄酯（BBP）", 6.0, "SML <= 6 mg/kg（(EU) 2023/1442 修订）"),
        ("28553-12-0", "邻苯二甲酸二异壬酯（DINP）", 1.8, "SML <= 1.8 mg/kg（与 DIDP 合计限制）"),
        ("26761-40-0", "邻苯二甲酸二异癸酯（DIDP）", 1.8, "SML <= 1.8 mg/kg（禁止接触脂肪类食品）"),
        ("119-61-9", "二苯甲酮（光引发剂）", 0.6, "SML <= 0.6 mg/kg（EU 10/2011 & 瑞士 SR 817.023.21）"),
        ("134-84-9", "4-甲基二苯甲酮（光引发剂）", 0.6, "与二苯甲酮组限值 SML(T) <= 0.6 mg/kg"),
        ("5495-84-1", "2-异丙基硫杂蒽酮（ITX 光引发剂）", 0.05, "瑞士油墨法规 SML <= 0.05 mg/kg"),
        ("75980-60-8", "二苯基(2,4,6-三甲基苯甲酰基)氧化膦（TPO）", 0.01, "欧盟 CMR 1B 级，禁止用于食品接触油墨与 UV 涂层（瑞士 SR 817.023.21）"),
        ("335-67-1", "全氟辛酸（PFOA）", 0.0, "禁止用于食品接触纸板与防油涂层（FDA 2024 撤销防油 PFAS 授权）"),
        ("1763-23-1", "全氟辛基磺酸（PFOS）", 0.0, "禁止用于食品接触涂层与包装材料"),
        ("25154-52-3", "壬基酚（NP）", 0.0, "禁止用于食品接触塑料与涂层（未列入 EU 10/2011 授权清单）"),
    ]
    for cas, name, lim, ltxt in additives:
        ct = "BAN" if lim == 0.0 else "LIMIT"
        rules.append(
            make_rule(
                "GRP_EU_US_FCM_ADDITIVES",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据欧盟 (EU) No 10/2011（含 (EU) 2023/1442 修订）、瑞士 SR 817.023.21 及美国 FDA 21 CFR 175/176 食品接触涂层要求执行。",
                ct,
                tags=tags,
            )
        )

    metals = [
        ("7439-92-1", "铅", 0.01, "不得检出（SML <= 0.01 mg/kg）"),
        ("7440-43-9", "镉", 0.002, "不得检出（SML <= 0.002 mg/kg）"),
        ("7439-97-6", "汞", 0.01, "不得检出（SML <= 0.01 mg/kg）"),
        ("7440-38-2", "砷", 0.01, "不得检出（SML <= 0.01 mg/kg）"),
        ("18540-29-9", "六价铬", 0.01, "不得检出（SML <= 0.01 mg/kg）"),
        ("7440-36-0", "锑", 0.04, "SML <= 0.04 mg/kg"),
        ("7440-39-3", "钡", 1.0, "SML <= 1.0 mg/kg"),
        ("7440-48-4", "钴", 0.05, "SML <= 0.05 mg/kg"),
        ("7440-02-0", "镍", 0.02, "SML <= 0.02 mg/kg"),
        ("7440-50-8", "铜", 5.0, "SML <= 5.0 mg/kg"),
    ]
    for cas, name, lim, ltxt in metals:
        rules.append(
            make_rule(
                "GRP_EU_US_FCM_METALS",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据欧盟 (EU) No 10/2011 附件 II（(EU) 2020/1245 修订）与美国 FDA 食品接触重金属管控要求。",
                "LIMIT",
                tags=tags,
            )
        )

    pack = {
        "regulation": {
            "code": "US_EU_FCM_COATINGS",
            "name_zh": "欧美食品接触涂层与胶粘剂法规（FDA 21 CFR / EU 10/2011 / EU 2024/3190）",
            "name_en": "US FDA 21 CFR 175/176 & EU (EU) No 10/2011 & (EU) 2024/3190 Food Contact Coatings",
            "country_region": "欧盟/欧洲,北美洲",
            "industry": "涂料与水性材料,胶粘剂与油墨,高分子与塑胶",
            "version": "EU 2024/3190 (2025生效) & EU 10/2011 (2023/1442) & FDA 21 CFR 175.300/175.105",
            "profile": {
                "authority": "欧盟委员会（EC）、美国食品药品监督管理局（FDA）、瑞士联邦食品安全局（FSVO）",
                "status": "现行有效",
                "effective_date": "2025-01-20（EU 2024/3190 生效）",
                "source_ref": "Regulation (EU) 2024/3190、Regulation (EU) No 10/2011、US FDA 21 CFR 175.300 / 175.105 / 176.170、Swiss Ordinance SR 817.023.21",
                "calculation_method": "配方中禁止有意添加的双酚/PFAS/PAA 触发直接禁令判定；受特定迁移限量（SML）管控的单体与助剂按配方残留风险提示并对照 SML 实测复核。",
                "exemption_rules": "欧盟 (EU) 2024/3190 仅对容积大于 1000 升的大型食品储罐内壁涂层及特定滤膜保留极窄豁免，普通食品包装与罐头涂层须在过渡期内彻底无双酚 A。",
            },
            "source_documents": [
                make_source_doc(
                    "us_eu_fcm_coatings_authoritative",
                    "欧美食品接触涂层与胶粘剂法规权威说明",
                    "Regulation (EU) 2024/3190 & (EU) No 10/2011 & US FDA 21 CFR 175.300",
                    "https://eur-lex.europa.eu/",
                    "schemas/sources/us_eu_fcm_coatings.md",
                )
            ],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本法规包对应阿克苏诺贝尔 TRAQ 2024 v11.0 第五部分（Food Contact Europe & North America）核心要求，"
        "整合欧盟 `(EU) 2024/3190` 食品接触材料双酚禁令（2025-01-20 生效）、`(EU) No 10/2011` 关键单体/PAA/重金属迁移限量、"
        "瑞士 `SR 817.023.21` 包装油墨与 UV 涂层光引发剂要求，以及美国 `FDA 21 CFR 175.300 / 175.105 / 176.170` 涂层与胶粘剂规范。"
    )
    write_pack_and_source("us_eu_fcm_coatings.json", "us_eu_fcm_coatings.md", pack, intro)


# ---------------------------------------------------------------------------
# 4. TW_TCCSCA_CONTROLLED (中国台湾地区毒性及关注化学物质列管清单 TCCSCA)
# ---------------------------------------------------------------------------
def build_tw_tccsca() -> None:
    tags = ["sector:general", "market:tw"]
    groups = [
        make_group("GRP_TW_PFAS_TOXIC_CONCERN", "台湾 TCCSCA 列管 PFAS 毒化物与关注化学物质（2025-2027 新制）", "Taiwan TCCSCA PFAS Controls"),
        make_group("GRP_TW_PHTHALATES_ED", "台湾 TCCSCA 列管邻苯二甲酸酯类与内分泌干扰物", "Taiwan TCCSCA Phthalates and Endocrine Disruptors"),
        make_group("GRP_TW_SOLVENTS_MONOMERS", "台湾 TCCSCA 列管有机溶剂、氯代烃与高危单体", "Taiwan TCCSCA Solvents and Monomers"),
        make_group("GRP_TW_METALS_ORGANOTIN", "台湾 TCCSCA 列管重金属、有机锡与石棉", "Taiwan TCCSCA Metals and Organotins"),
        make_group("GRP_TW_CONCERN_CHEMICALS", "台湾 TCCSCA 公告关注化学物质代表项", "Taiwan TCCSCA Concerned Chemical Substances"),
    ]

    rules: list[dict] = []

    tw_pfas = [
        ("335-67-1", "全氟辛酸（PFOA）", 1000.0, "第一类毒性化学物质（管制浓度 >= 0.1%，逐步禁限）"),
        ("3825-26-1", "全氟辛酸铵（APFO）", 1000.0, "第一类毒性化学物质（PFOA 盐类，管制浓度 >= 0.1%）"),
        ("1763-23-1", "全氟辛基磺酸（PFOS）", 1000.0, "第一类毒性化学物质（禁用/限特定用途）"),
        ("2795-39-3", "全氟辛基磺酸钾", 1000.0, "第一类毒性化学物质（PFOS 盐类）"),
        ("307-35-7", "全氟辛基磺酰氟（PFOSF）", 1000.0, "第一类毒性化学物质（PFOS 前体）"),
        ("355-46-4", "全氟己基磺酸（PFHxS）", 1000.0, "第一类毒性化学物质（2024-2025 升级毒化物）"),
        ("375-95-1", "全氟壬酸（PFNA，C9）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("335-76-2", "全氟癸酸（PFDA，C10）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("2058-94-8", "全氟十一烷酸（PFUnDA，C11）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("307-55-1", "全氟十二烷酸（PFDoDA，C12）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("72629-94-8", "全氟十三烷酸（PFTrDA，C13）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("376-06-7", "全氟十四烷酸（PFTeDA，C14）", 1000.0, "长链全氟羧酸毒化物/关注化学物质（>= 0.1% 须核可与申报）"),
        ("375-73-5", "全氟丁基磺酸（PFBS）", 1000.0, "PFAS 关注化学物质（>= 0.1% 须标示及每季申报）"),
        ("307-24-4", "全氟己酸（PFHxA）", 1000.0, "PFAS 关注化学物质（>= 0.1% 须标示及每季申报）"),
        ("13252-13-6", "六氟环氧丙烷二聚酸（HFPO-DA / GenX）", 1000.0, "PFAS 关注化学物质（>= 0.1% 须标示及每季申报）"),
    ]
    for cas, name, lim, ltxt in tw_pfas:
        rules.append(
            make_rule(
                "GRP_TW_PFAS_TOXIC_CONCERN",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据台湾环境部化管署 TCCSCA 2024-2026 年 PFAS 分流管制新制，PFOA/PFOS/PFHxS 及长链 PFCA 列管毒化物，169 项 PFAS 关注化学物质达 0.1% 须核可与申报。",
                "LIMIT",
                tags=tags,
            )
        )

    tw_phthalates = [
        ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯（DEHP）", 1000.0, "第一、二类毒性化学物质（管制浓度 >= 0.1%）"),
        ("84-74-2", "邻苯二甲酸二丁酯（DBP）", 1000.0, "第一、二类毒性化学物质（管制浓度 >= 0.1%）"),
        ("85-68-7", "邻苯二甲酸丁苄酯（BBP）", 1000.0, "第一、二类毒性化学物质（管制浓度 >= 0.1%）"),
        ("117-84-0", "邻苯二甲酸二正辛酯（DNOP）", 1000.0, "第一类毒性化学物质（管制浓度 >= 0.1%）"),
        ("28553-12-0", "邻苯二甲酸二异壬酯（DINP）", 1000.0, "第一类毒性化学物质（管制浓度 >= 0.1%）"),
        ("26761-40-0", "邻苯二甲酸二异癸酯（DIDP）", 1000.0, "第四类毒性化学物质（管制浓度 >= 0.1%）"),
        ("84-69-5", "邻苯二甲酸二异丁酯（DIBP）", 1000.0, "第一、二类毒性化学物质（管制浓度 >= 0.1%）"),
        ("131-11-3", "邻苯二甲酸二甲酯（DMP）", 10000.0, "第四类毒性化学物质（管制浓度 >= 1%）"),
        ("84-66-2", "邻苯二甲酸二乙酯（DEP）", 10000.0, "第四类毒性化学物质（管制浓度 >= 1%）"),
        ("25154-52-3", "壬基酚（NP）", 1000.0, "第一类毒性化学物质（禁用家用清洁剂，管制浓度 >= 0.1%）"),
        ("9016-45-9", "壬基酚聚氧乙烯醚（NPEO）", 1000.0, "第一类毒性化学物质（管制浓度 >= 0.1%）"),
        ("80-05-7", "双酚 A（BPA）", 10000.0, "第四类毒性化学物质（内分泌干扰关注，管制浓度 >= 1%）"),
    ]
    for cas, name, lim, ltxt in tw_phthalates:
        rules.append(
            make_rule(
                "GRP_TW_PHTHALATES_ED",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据台湾 TCCSCA 公告列管毒性化学物质清单，达管制浓度须取得核可文件并按规定申報运作记录。",
                "LIMIT",
                tags=tags,
            )
        )

    tw_solvents = [
        ("71-43-2", "苯", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("50-00-0", "甲醛", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("75-09-2", "二氯甲烷", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("67-66-3", "三氯甲烷（氯仿）", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("56-23-5", "四氯化碳", 10000.0, "第一、二类毒性化学物质（管制浓度 >= 1%）"),
        ("107-06-2", "1,2-二氯乙烷", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("79-01-6", "三氯乙烯", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("127-18-4", "四氯乙烯", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("75-01-4", "氯乙烯", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("107-13-1", "丙烯腈", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("79-06-1", "丙烯酰胺", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("68-12-2", "N,N-二甲基甲酰胺（DMF）", 10000.0, "第四类毒性化学物质（管制浓度 >= 1%）"),
        ("75-21-8", "环氧乙烷", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("106-89-8", "环氧氯丙烷", 10000.0, "第二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("584-84-9", "2,4-甲苯二异氰酸酯（TDI）", 10000.0, "第三类毒性化学物质（管制浓度 >= 1%）"),
        ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯（MDI）", 10000.0, "第四类毒性化学物质（管制浓度 >= 1%）"),
    ]
    for cas, name, lim, ltxt in tw_solvents:
        rules.append(
            make_rule(
                "GRP_TW_SOLVENTS_MONOMERS",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据台湾 TCCSCA 列管毒性化学物质及其运作管理事项，达管制浓度须依法办理核可、标示与运作申报。",
                "LIMIT",
                tags=tags,
            )
        )

    tw_metals = [
        ("7439-97-6", "汞", 10000.0, "第一类毒性化学物质（管制浓度 >= 1%）"),
        ("7440-43-9", "镉及其化合物", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("1309-60-0", "二氧化铅（含铅化合物代表）", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("7758-97-6", "铬酸铅", 10000.0, "第一、二类毒性化学物质（管制浓度 >= 1%）"),
        ("7778-50-9", "重铬酸钾（六价铬）", 10000.0, "第二类毒性化学物质（管制浓度 >= 1%）"),
        ("1327-53-3", "三氧化二砷", 10000.0, "第一、二、三类毒性化学物质（管制浓度 >= 1%）"),
        ("56-35-9", "氧化双(三丁基锡)（TBTO）", 1000.0, "第一类毒性化学物质（禁用防污漆，管制浓度 >= 0.1%）"),
        ("12001-29-5", "温石棉", 10000.0, "第一类毒性化学物质（全面禁用）"),
    ]
    for cas, name, lim, ltxt in tw_metals:
        rules.append(
            make_rule(
                "GRP_TW_METALS_ORGANOTIN",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据台湾 TCCSCA 列管毒性化学物质清单，重金属化合物、有机锡与石棉受第一至三类毒化物严格管制。",
                "LIMIT",
                tags=tags,
            )
        )

    tw_concern = [
        ("10024-97-2", "氧化亚氮（笑气）", 0.0, "公告关注化学物质（须核可、标示与逐笔记录，禁止网购）"),
        ("110-63-4", "1,4-丁二醇（BDO）", 10000.0, "公告关注化学物质（管制浓度 >= 1%，须核可与申报）"),
        ("6484-52-2", "硝酸铵", 0.0, "具危害性关注化学物质（须核可与防灾应变）"),
        ("7664-39-3", "氢氟酸（氟化氢）", 10000.0, "具危害性关注化学物质（须核可、标示与防灾）"),
        ("62-53-3", "苯胺", 10000.0, "公告关注化学物质（须核可与记录申报）"),
        ("75-52-5", "硝基甲烷", 0.0, "具危害性关注化学物质（须核可与记录）"),
    ]
    for cas, name, lim, ltxt in tw_concern:
        rules.append(
            make_rule(
                "GRP_TW_CONCERN_CHEMICALS",
                cas,
                name,
                lim,
                "ppm",
                ltxt,
                "依据台湾环境部公告关注化学物质清单（TCCSCA），运作达管制门槛须取得核可、落实包装标示及定期申报。",
                "TRAINING_OR_PROCESS",
                tags=tags,
            )
        )

    pack = {
        "regulation": {
            "code": "TW_TCCSCA_CONTROLLED",
            "name_zh": "中国台湾地区毒性及关注化学物质列管清单（TCCSCA）",
            "name_en": "Taiwan Toxic and Concerned Chemical Substances Control Act (TCCSCA) List",
            "country_region": "中国台湾",
            "industry": "全行业通用,涂料与水性材料,电子电器,高分子与塑胶",
            "version": "TCCSCA 2025-2026 列管毒化物与 169 项 PFAS 关注化学物质新制",
            "profile": {
                "authority": "台湾环境部化学物质管理署（CHA / MOENV）",
                "status": "现行有效",
                "effective_date": "2025-05-01 / 2027-01-01（PFAS 关注物质全面申报）",
                "source_ref": "《毒性及关注化学物质管理法》（TCCSCA）列管毒性化学物质（第1-4类）及公告关注化学物质清单",
                "calculation_method": "按各列管物质法定管制浓度（通常为 0.1% 或 1%）进行判定，超过管制浓度即触发核可、标示、SDS 及定期申报义务。",
                "exemption_rules": "2026 年底定案之 169 项 PFAS 关注化学物质自 2027 年 1 月 1 日起全面实施每季定期申报（含 2 年缓冲调适期）。",
            },
            "source_documents": [
                make_source_doc(
                    "tw_tccsca_controlled_authoritative",
                    "中国台湾地区毒性及关注化学物质列管清单（TCCSCA）权威说明",
                    "TCCSCA Toxic and Concerned Chemical Substances List (2025-2026)",
                    "https://toxic.moenv.gov.tw/",
                    "schemas/sources/tw_tccsca_controlled.md",
                )
            ],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本法规包对应阿克苏诺贝尔 TRAQ 2024 v11.0 Table 16（TCSCA / TCCSCA）核查要求，"
        "覆盖中国台湾地区《毒性及关注化学物质管理法》核心第 1–4 类列管毒性化学物质（邻苯二甲酸酯、双酚 A、壬基酚、有机氯溶剂、重金属、有机锡）"
        "以及 2025–2026 年最新增修之 PFAS 毒化物与 169 项 PFAS 关注化学物质代表项。"
    )
    write_pack_and_source("tw_tccsca_controlled.json", "tw_tccsca_controlled.md", pack, intro)


# ---------------------------------------------------------------------------
# Upgrade 1: IKEA_IOS_MAT (Add 2026-08 IOS-MAT-0207 amendment items)
# ---------------------------------------------------------------------------
def upgrade_ikea_ios_mat() -> None:
    p = REG_DIR / "ikea_ios_mat.json"
    data = json.loads(p.read_text(encoding="utf-8"))
    existing_keys = {(r.get("group_code"), r.get("cas_no")) for r in data["rules"]}
    added = 0

    amendment_rules = [
        make_rule(
            "GRP_IKEA_COATING_0207",
            "111-76-2",
            "乙二醇丁醚（2-丁氧基乙醇）",
            0.0,
            "ppm",
            "不允许含有（IOS-MAT-0207 2026-08 修订案）",
            "依据宜家 IOS-MAT-0207 最新修订案（2026-08 客户自我声明 VRM-08A），表面涂层与水性涂料中不允许含有乙二醇丁醚（111-76-2）。",
            "BAN",
            tags=["sector:coatings", "sector:furniture"],
        ),
        make_rule(
            "GRP_IKEA_COATING_0207",
            "15625-89-5",
            "三羟甲基丙烷三丙烯酸酯（TMPTA）",
            10000.0,
            "ppm",
            "<= 10000 mg/kg（1%，IOS-MAT-0207 2026-08 修订案）",
            "依据宜家 IOS-MAT-0207 最新修订案（2026-08 客户自我声明 VRM-08A），UV 固化及表面涂层中三羟甲基丙烷三丙烯酸酯含量不得超过 1%（10000 ppm）。",
            "LIMIT",
            tags=["sector:coatings", "sector:furniture"],
        ),
    ]
    amendment_keys = {("GRP_IKEA_COATING_0207", "111-76-2"), ("GRP_IKEA_COATING_0207", "15625-89-5")}
    data["rules"] = [r for r in data["rules"] if (r.get("group_code"), r.get("cas_no")) not in amendment_keys]
    for r in amendment_rules:
        assert is_valid_cas(r["cas_no"])
        data["rules"].append(r)
        added += 1

    data["regulation"]["version"] = "IOS-MAT-0207 AA-2291517-7 (含 2026-08 修订案) & 配套宜家规范"
    raw = json.dumps(data, ensure_ascii=False, indent=2).replace("·", " ")
    p.write_text(raw + "\n", encoding="utf-8", newline="\n")

    src_p = SRC_MD_DIR / "ikea_ios_mat.md"
    if src_p.is_file():
        md = src_p.read_text(encoding="utf-8")
        marker = "### 2026-08 IOS-MAT-0207 修订案增量"
        if marker not in md:
            md = md.rstrip() + (
                "\n\n"
                + marker
                + "\n"
                + "- 新增禁止物质：`111-76-2`（乙二醇丁醚 / 2-丁氧基乙醇，不允许含有）。\n"
                + "- 新增限值物质：`15625-89-5`（三羟甲基丙烷三丙烯酸酯 TMPTA，限值 <= 1% / 10000 ppm）。\n"
            )
            md = md.replace("·", " ")
            src_p.write_text(md, encoding="utf-8", newline="\n")
            if data["regulation"].get("source_documents"):
                data["regulation"]["source_documents"][0]["content_markdown"] = md
                raw = json.dumps(data, ensure_ascii=False, indent=2).replace("·", " ")
                p.write_text(raw + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] ikea_ios_mat.json upgraded (+{added} rules, total={len(data['rules'])})")


# ---------------------------------------------------------------------------
# Upgrade 2: EU_REACH_SVHC (Add SGS 254th potential SVHC warning: 108-46-3)
# ---------------------------------------------------------------------------
def upgrade_eu_reach_svhc() -> None:
    p = REG_DIR / "eu_reach_svhc.json"
    data = json.loads(p.read_text(encoding="utf-8"))

    # Replace or append GRP_SVHC_POTENTIAL_254 with exact schema fields
    data["groups"] = [g for g in data["groups"] if g.get("code") != "GRP_SVHC_POTENTIAL_254"]
    data["groups"].append(
        make_group(
            "GRP_SVHC_POTENTIAL_254",
            "SGS 254项潜在 SVHC 关注警示项（间苯二酚）",
            "SGS 254th Potential SVHC (Resorcinol)",
            "GROUP",
        )
    )

    existing_cas = {r.get("cas_no") for r in data["rules"]}
    added = 0
    if "108-46-3" not in existing_cas:
        assert is_valid_cas("108-46-3")
        data["rules"].append(
            make_rule(
                "GRP_SVHC_POTENTIAL_254",
                "108-46-3",
                "间苯二酚（潜在 SVHC 第254项）",
                1000.0,
                "ppm",
                "< 1000 mg/kg（0.1%，SGS 潜在 SVHC 警示项）",
                "欧洲化学品管理局（ECHA）253 项正式清单之外，SGS 254 项报告额外加测之潜在 SVHC（内分泌干扰关注），建议配方含量严控在 0.1% 以下。",
                "LIMIT",
                tags=["sector:general", "market:eu"],
            )
        )
        added = 1

    data["regulation"]["version"] = "EC 1907/2006（2026-02 第36批 253项 + SGS第254项潜在SVHC）"

    src_p = SRC_MD_DIR / "eu_reach_svhc.md"
    if src_p.is_file():
        md = src_p.read_text(encoding="utf-8")
        marker = "### SGS 254项报告对齐补充（潜在 SVHC）"
        if marker not in md:
            md = md.rstrip() + (
                "\n\n"
                + marker
                + "\n"
                + "- 除 ECHA 截至 2026-02 发布的 253 项正式 SVHC 外，为对齐第三方检测机构 SGS 254 项测试报告，新增第 254 项潜在 SVHC 警示物质：`108-46-3`（间苯二酚，建议限值 < 0.1% / 1000 ppm）。\n"
            )
            src_p.write_text(md, encoding="utf-8", newline="\n")
            if data["regulation"].get("source_documents"):
                data["regulation"]["source_documents"][0]["content_markdown"] = md

    raw = json.dumps(data, ensure_ascii=False, indent=2)
    p.write_text(raw + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] eu_reach_svhc.json upgraded (+{added} rules, total={len(data['rules'])})")


def main() -> None:
    print("Building 4 new WeChat-derived regulation packs & 2 upgrades...")
    build_cn_hj_ecolabel()
    build_cn_three_lists()
    build_us_eu_fcm()
    build_tw_tccsca()
    upgrade_ikea_ios_mat()
    upgrade_eu_reach_svhc()
    print("Done.")


if __name__ == "__main__":
    main()
