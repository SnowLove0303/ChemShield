#!/usr/bin/env python3
"""
Build 8 global, regional & key-account L1 regulation packs (2025-2026 latest editions),
bringing ChemShield from 23 to 31 authoritative regulations:
  1. GADSL (Global Automotive Declarable Substance List 2025/2026)
  2. SONY_SS00259 (Sony SS-00259 24th Edition, enforced 2026-06-01)
  3. EU_PPWR_PACKAGING (EU PPWR (EU) 2025/40 effective 2026-08-12 & US TPCH)
  4. CN_GB4806_10_FCM (China GB 4806.10-2025 effective 2026-09-02 & GB 9685)
  5. US_CPSIA_ASTM_F963 (US CPSIA 16 CFR 1303/1307 & ASTM F963-23)
  6. OEKO_TEX_STANDARD_100 (OEKO-TEX Standard 100 2025/2026 Edition)
  7. CN_NEW_POLLUTANTS (China Key Controlled New Pollutants 14 Categories + 2025-2026)
  8. JP_CSCL_KR_KREACH (Japan CSCL Class I 2025/2026 & Korea K-REACH/CCA 2025/2026)
"""

from __future__ import annotations

import json
import re
from collections import defaultdict
from pathlib import Path

REPO_ROOT = Path(r"F:\项目\通用级法律法规系统")
REG_DIR = REPO_ROOT / "schemas" / "regulations"
SRC_MD_DIR = REPO_ROOT / "schemas" / "sources"
CATALOG_TSV = REPO_ROOT / "schemas" / "catalogs" / "iecsc_cas_catalog.tsv"


def is_valid_cas(cas: str) -> bool:
    m = re.fullmatch(r"([1-9]\d{1,6})-(\d{2})-(\d)", cas.strip())
    if not m:
        return False
    digits = m.group(1) + m.group(2)
    check = int(m.group(3))
    return (sum(int(c) * (i + 1) for i, c in enumerate(reversed(digits))) % 10) == check


def clean_text(s: str) -> str:
    return re.sub(r"\s+", " ", (s or "").replace("·", " ").replace("\r", " ").replace("\n", " ")).strip()


def load_iecsc_zh_map() -> dict[str, str]:
    zh_map: dict[str, str] = {}
    if not CATALOG_TSV.is_file():
        return zh_map
    with CATALOG_TSV.open("r", encoding="utf-8", errors="ignore") as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 2 and parts[0] and parts[1]:
                zh_map[parts[0].strip()] = clean_text(parts[1])
    return zh_map


def load_existing_pack_cas(filename: str) -> list[tuple[str, str]]:
    p = REG_DIR / filename
    if not p.is_file():
        return []
    data = json.loads(p.read_text(encoding="utf-8"))
    out = []
    seen = set()
    for r in data.get("rules", []):
        c = r.get("cas_no", "").strip()
        if is_valid_cas(c) and c not in seen:
            seen.add(c)
            out.append((c, clean_text(r.get("substance_name") or "")))
    return out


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
        samples = ", ".join(
            f"{r['cas_no']}({(r.get('substance_name') or '')[:22]})" for r in g_rules[:8]
        )
        lines.append(f"### {g['name_zh']} (`{g['code']}`)")
        lines.append(f"- **规则数量**：{len(g_rules)} 条")
        if samples:
            lines.append(f"- **代表物质 CAS**：{samples}")
        lines.append("")
    return "\n".join(lines).strip() + "\n"


def write_pack_and_source(pack_filename: str, source_filename: str, pack: dict, intro_md: str):
    source_md = build_source_md(pack, intro_md).replace("·", " ")
    SRC_MD_DIR.mkdir(parents=True, exist_ok=True)
    (SRC_MD_DIR / source_filename).write_text(source_md, encoding="utf-8", newline="\n")

    if pack["regulation"].get("source_documents"):
        pack["regulation"]["source_documents"][0]["content_markdown"] = source_md
        pack["regulation"]["source_documents"][0]["source_path"] = f"schemas/sources/{source_filename}"

    # Deduplicate (group_code, cas_no) & validate every CAS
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

    raw_json = json.dumps(pack, ensure_ascii=False, indent=2).replace("·", " ")
    assert "·" not in raw_json, f"Middle dot detected in {pack_filename}"
    (REG_DIR / pack_filename).write_text(raw_json + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] {pack_filename}: {len(pack['groups'])} groups, {len(pack['rules'])} rules")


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
        "cas_no": cas_no,
        "substance_name": clean_text(name)[:140],
        "rule_mode": rule_mode,
        "limit_value": limit_value,
        "limit_unit": limit_unit,
        "limit_text": clean_text(limit_text),
        "scope": clean_text(scope)[:280],
        "control_type": control_type,
        "applicable_tags": tags or ["sector:general"],
    }


# Shared authoritative substance families (all check-digits verified)
PFAS_CORE = [
    ("335-67-1", "全氟辛酸 (PFOA)"),
    ("3825-26-1", "全氟辛酸铵 (APFO)"),
    ("1763-23-1", "全氟辛烷磺酸 (PFOS)"),
    ("2795-39-3", "全氟辛烷磺酸钾 (PFOS-K)"),
    ("29081-56-9", "全氟辛烷磺酸铵 (PFOS-NH4)"),
    ("307-35-7", "全氟辛基磺酰氟 (PFOSF)"),
    ("754-91-6", "全氟辛烷磺酰胺 (PFOSA)"),
    ("376-14-7", "2-(N-乙基全氟辛烷磺酰胺基)甲基丙烯酸乙酯"),
    ("355-46-4", "全氟己烷磺酸 (PFHxS)"),
    ("3871-99-6", "全氟己烷磺酸钾 (PFHxS-K)"),
    ("423-50-7", "全氟己烷磺酰氟 (PFHxSF)"),
    ("307-24-4", "全氟己酸 (PFHxA)"),
    ("375-95-1", "全氟壬酸 (PFNA)"),
    ("335-76-2", "全氟癸酸 (PFDA)"),
    ("2058-94-8", "全氟十一烷酸 (PFUnDA)"),
    ("307-55-1", "全氟十二烷酸 (PFDoDA)"),
    ("72629-94-8", "全氟十三烷酸 (PFTrDA)"),
    ("376-06-7", "全氟十四烷酸 (PFTeDA)"),
    ("13252-13-6", "全氟-2-丙氧基丙酸 (HFPO-DA / GenX)"),
    ("375-73-5", "全氟丁烷磺酸 (PFBS)"),
    ("678-39-7", "8:2 氟调聚醇 (8:2 FTOH)"),
    ("647-42-7", "6:2 氟调聚醇 (6:2 FTOH)"),
    ("27619-97-2", "6:2 氟调聚磺酸 (6:2 FTS)"),
    ("1478-61-1", "双酚 AF (BPAF)"),
]

PHTHALATES_8 = [
    ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯 (DEHP)"),
    ("84-74-2", "邻苯二甲酸二丁酯 (DBP)"),
    ("85-68-7", "邻苯二甲酸丁苄酯 (BBP)"),
    ("84-69-5", "邻苯二甲酸二异丁酯 (DIBP)"),
    ("28553-12-0", "邻苯二甲酸二异壬酯 (DINP)"),
    ("68515-48-0", "支链邻苯二甲酸二异壬酯 (DINP)"),
    ("26761-40-0", "邻苯二甲酸二异癸酯 (DIDP)"),
    ("68515-49-1", "支链邻苯二甲酸二异癸酯 (DIDP)"),
    ("117-84-0", "邻苯二甲酸二正辛酯 (DnOP)"),
    ("131-18-0", "邻苯二甲酸二正戊酯 (DnPP / DPENP)"),
    ("84-61-7", "邻苯二甲酸二环己酯 (DCHP)"),
    ("84-75-3", "邻苯二甲酸二正己酯 (DnHP)"),
]

ORGANOTINS = [
    ("56-35-9", "双(三丁基锡)氧化物 (TBTO)"),
    ("1461-22-9", "三丁基氯化锡 (TBTCl)"),
    ("77-58-7", "二月桂酸二丁基锡 (DBTDL)"),
    ("818-08-6", "二丁基氧化锡 (DBTO)"),
    ("683-18-1", "二丁基二氯化锡 (DBTC)"),
    ("870-08-6", "二辛基氧化锡 (DOTO)"),
    ("3648-18-8", "二月桂酸二辛基锡 (DOTL)"),
    ("639-58-7", "三苯基氯化锡 (TPhTCl)"),
]

CARCINOGENIC_PAA = [
    ("92-67-1", "4-氨基联苯"),
    ("92-87-5", "联苯胺"),
    ("95-69-2", "4-氯邻甲苯胺"),
    ("91-59-8", "2-萘胺"),
    ("97-56-3", "邻氨基偶氮甲苯"),
    ("99-55-8", "5-硝基邻甲苯胺"),
    ("106-47-8", "对氯苯胺"),
    ("615-05-4", "2,4-二氨基苯甲醚"),
    ("101-77-9", "4,4'-二氨基二苯甲烷 (MDA)"),
    ("91-94-1", "3,3'-二氯联苯胺"),
    ("119-90-4", "3,3'-二甲氧基联苯胺"),
    ("119-93-7", "3,3'-二甲基联苯胺"),
    ("838-88-0", "4,4'-二氨基-3,3'-二甲基二苯甲烷"),
    ("120-71-8", "2-甲氧基-5-甲基苯胺"),
    ("101-14-4", "4,4'-亚甲基双(2-氯苯胺) (MOCA)"),
    ("101-80-4", "4,4'-二氨基二苯醚"),
    ("139-65-1", "4,4'-二氨基二苯硫醚"),
    ("95-53-4", "邻甲苯胺"),
    ("95-80-7", "2,4-二氨基甲苯"),
    ("137-17-7", "2,4,5-三甲基苯胺"),
    ("90-04-0", "邻氨基苯甲醚"),
    ("60-09-3", "4-氨基偶氮苯"),
    ("62-53-3", "苯胺"),
]

PAHS_15 = [
    ("50-32-8", "苯并[a]芘 (BaP)"),
    ("192-97-2", "苯并[e]芘 (BeP)"),
    ("56-55-3", "苯并[a]蒽 (BaA)"),
    ("218-01-9", "䓛 (CHR)"),
    ("205-99-2", "苯并[b]荧蒽 (BbFA)"),
    ("205-82-3", "苯并[j]荧蒽 (BjFA)"),
    ("207-08-9", "苯并[k]荧蒽 (BkFA)"),
    ("53-70-3", "二苯并[a,h]蒽 (DBAhA)"),
    ("191-24-2", "苯并[g,h,i]苝"),
    ("193-39-5", "茚并[1,2,3-cd]芘"),
    ("91-20-3", "萘"),
    ("85-01-8", "菲"),
    ("129-00-0", "芘"),
    ("206-44-0", "荧蒽"),
    ("120-12-7", "蒽"),
]


# ---------------------------------------------------------------------------
# 1. GADSL (2025/2026)
# ---------------------------------------------------------------------------
def build_gadsl(zh_map: dict[str, str]):
    groups = [
        {"code": "GRP_GADSL_P_METALS", "name_zh": "P 禁止类：ELV 重金属（铅、镉、汞、六价铬）", "name_en": "Prohibited Heavy Metals (ELV)", "kind": "GROUP"},
        {"code": "GRP_GADSL_P_PFAS", "name_zh": "P 禁止类：PFAS 全氟物质（含 2025–2026 升级禁止项）", "name_en": "Prohibited PFAS & Fluorinated Substances", "kind": "GROUP"},
        {"code": "GRP_GADSL_P_POPS_FR", "name_zh": "P 禁止类：UV-328、得克隆、阻燃剂与斯德哥尔摩 POPs", "name_en": "Prohibited UV-328, Dechlorane Plus & POPs", "kind": "GROUP"},
        {"code": "GRP_GADSL_DP_PHTHALATES", "name_zh": "D/P 邻苯二甲酸酯类增塑剂", "name_en": "Phthalates (D/P)", "kind": "GROUP"},
        {"code": "GRP_GADSL_DP_TIN_SILOXANE_BP", "name_zh": "D/P 有机锡、硅氧烷（D4/D5/D6/L4）与双酚类", "name_en": "Organotins, Siloxanes & Bisphenols", "kind": "GROUP"},
        {"code": "GRP_GADSL_DP_VOC_ISOCYANATE", "name_zh": "D/P 汽车涂装与内饰挥发物、异氰酸酯及防腐剂", "name_en": "Automotive Coating VOCs, Isocyanates & Biocides", "kind": "GROUP"},
        {"code": "GRP_GADSL_D_SVHC", "name_zh": "D 申报类：IMDS / REACH SVHC 联动汽车申报物质", "name_en": "Declarable SVHC & IMDS Substances", "kind": "GROUP"},
    ]

    rules: list[dict] = []
    tags = ["sector:coating_ink", "sector:adhesive", "sector:polymer"]

    # P: ELV heavy metals
    for cas, name, lim, note in [
        ("7439-92-1", "铅 (Lead)", 1000.0, "GADSL 分类 D/P：欧盟报废车辆指令均质材料限值 ≤ 1000 ppm（0.1%），特定豁免合金除外"),
        ("7440-43-9", "镉 (Cadmium)", 100.0, "GADSL 分类 P：报废车辆指令均质材料禁止超 100 ppm（0.01%）"),
        ("7439-97-6", "汞 (Mercury)", 1000.0, "GADSL 分类 P：报废车辆指令均质材料禁止超 1000 ppm（0.1%）"),
        ("18540-29-9", "六价铬 (Chromium VI)", 1000.0, "GADSL 分类 P：防腐涂层与电镀层严禁含六价铬（≤ 1000 ppm）"),
        ("1333-82-0", "三氧化铬", 1000.0, "GADSL 分类 P：六价铬化合物，汽车防腐涂层禁用"),
        ("7758-97-6", "铬酸铅", 1000.0, "GADSL 分类 P：含铅及六价铬颜料，汽车涂料严禁使用"),
        ("7440-38-2", "砷及其化合物", 1000.0, "GADSL 分类 D/P：超过 1000 ppm 须在 IMDS 强制申报"),
        ("1309-64-4", "三氧化二锑", 1000.0, "GADSL 分类 D：阻燃协效剂与聚酯催化剂，≥ 1000 ppm 强制申报"),
        ("7440-02-0", "镍及其化合物", 1000.0, "GADSL 分类 D/P：接触皮肤部件受限，≥ 1000 ppm 申报"),
    ]:
        rules.append(make_rule("GRP_GADSL_P_METALS", cas, name, lim, "ppm", f"≤ {lim:g} ppm（GADSL / ELV 限值）", note, "LIMIT", "BLACKLIST", tags))

    # P: PFAS (incl. 2025-2026 reclassifications to P)
    pfas_extra = PFAS_CORE + [
        ("69278-80-4", "C7-13 全氟脂肪酸乙胺盐"),
        ("34362-49-7", "丙烯酸 1,1,2,2-四氢全氟十六烷基酯"),
    ]
    for cas, name in pfas_extra:
        rules.append(make_rule(
            "GRP_GADSL_P_PFAS", cas, name, 0.0, "ppm",
            "禁止添加 (P，或遵循 POPs 痕量上限 0.025 ppm)",
            "GADSL 2025–2026 分类 P：全氟及多氟烷基物质，汽车涂料/密封件/内饰件严禁故意添加并在 IMDS 强制管控",
            "BAN", "BLACKLIST", tags,
        ))

    # P: UV-328, Dechlorane Plus, POPs, flame retardants
    for cas, name, lim, note in [
        ("25973-55-1", "紫外线吸收剂 UV-328", 1.0, "GADSL 2025–2026 分类 P：欧盟 POPs (EU) 2025/843 与日本 CSCL 禁用，汽车清漆/塑料需逐步清零（豁免备件除外）"),
        ("13560-89-9", "得克隆 (Dechlorane Plus)", 1.0, "GADSL 2025–2026 分类 P：氯化阻燃剂，斯德哥尔摩公约与欧盟 POPs 禁用"),
        ("1163-19-5", "十溴二苯醚 (DecaBDE)", 10.0, "GADSL 分类 P：溴系阻燃剂禁止使用（POPs 痕量 10 ppm）"),
        ("84852-53-9", "十溴二苯乙烷 (DBDPE)", 1000.0, "GADSL 分类 D：溴系阻燃剂替代品，IMDS ≥ 1000 ppm 申报并受 SVHC 关注"),
        ("85535-84-8", "短链氯化石蜡 (SCCPs)", 0.0, "GADSL 分类 P：严禁用于汽车密封胶、涂料与橡胶"),
        ("85535-85-9", "中链氯化石蜡 (MCCPs)", 1000.0, "GADSL 分类 D/P：≥ 1000 ppm 强制申报并面临全球淘汰"),
        ("25637-99-4", "六溴环十二烷 (HBCDD)", 100.0, "GADSL 分类 P：POPs 阻燃剂禁用"),
        ("79-94-7", "四溴双酚 A (TBBPA)", 1000.0, "GADSL 分类 D：反应型/添加型溴系阻燃剂 ≥ 1000 ppm 申报"),
        ("115-96-8", "磷酸三(2-氯乙基)酯 (TCEP)", 1000.0, "GADSL 分类 D/P：汽车内饰泡棉与涂层阻燃剂受限"),
        ("13674-87-8", "磷酸三(1,3-二氯-2-丙基)酯 (TDCPP)", 1000.0, "GADSL 分类 D/P：汽车内饰阻燃剂受限"),
        ("1336-36-3", "多氯联苯 (PCBs)", 0.0, "GADSL 分类 P：严禁含有"),
        ("87-86-5", "五氯苯酚 (PCP)", 5.0, "GADSL 分类 P：POPs 禁用"),
        ("624-49-7", "富马酸二甲酯 (DMFu)", 0.1, "GADSL 分类 P：防霉剂严禁超 0.1 ppm"),
    ]:
        rules.append(make_rule(
            "GRP_GADSL_P_POPS_FR", cas, name, lim, "ppm",
            "禁止添加 (0 ppm)" if lim == 0.0 else f"≤ {lim:g} ppm（GADSL 2025–2026）",
            note, "BAN" if lim == 0.0 else "LIMIT", "BLACKLIST", tags,
        ))

    # D/P: Phthalates
    for cas, name in PHTHALATES_8:
        rules.append(make_rule(
            "GRP_GADSL_DP_PHTHALATES", cas, name, 1000.0, "ppm",
            "≤ 1000 ppm (0.1% w/w，GADSL D/P)",
            "GADSL 分类 D/P：汽车内饰涂层、PVC 皮革与密封胶增塑剂超过 0.1% 强制申报或禁用",
            "LIMIT", "BLACKLIST", tags,
        ))

    # D/P: Organotins, Siloxanes, Bisphenols
    for cas, name in ORGANOTINS:
        rules.append(make_rule(
            "GRP_GADSL_DP_TIN_SILOXANE_BP", cas, name, 1000.0, "ppm",
            "≤ 1000 ppm（以锡计，GADSL D/P）",
            "GADSL 分类 D/P：聚氨酯涂料与胶粘剂有机锡催化剂受严格限制（三取代有机锡禁用）",
            "LIMIT", "BLACKLIST", tags,
        ))
    for cas, name in [
        ("556-67-2", "八甲基环四硅氧烷 (D4)"),
        ("541-02-6", "十甲基环五硅氧烷 (D5)"),
        ("540-97-6", "十二甲基环六硅氧烷 (D6)"),
        ("141-62-8", "十甲基四硅氧烷 (L4)"),
        ("80-05-7", "双酚 A (BPA)"),
        ("80-09-1", "双酚 S (BPS)"),
        ("25154-52-3", "壬基酚 (NP)"),
        ("84852-15-3", "支链 4-壬基酚"),
        ("9016-45-9", "壬基酚聚氧乙烯醚 (NPEO)"),
    ]:
        rules.append(make_rule(
            "GRP_GADSL_DP_TIN_SILOXANE_BP", cas, name, 1000.0, "ppm",
            "≤ 1000 ppm (0.1% w/w，GADSL D/P)",
            "GADSL 分类 D/P：有机硅消泡剂残余环硅氧烷、双酚及 APEO 表面活性剂超过 0.1% 强制申报",
            "LIMIT", "BLACKLIST", tags,
        ))

    # D/P: Automotive coating VOC, isocyanates, biocides
    for cas, name, lim, note in [
        ("50-00-0", "甲醛", 1000.0, "GADSL 分类 D/P：汽车内饰件甲醛散发与涂层残余重点管控"),
        ("71-43-2", "苯", 1000.0, "GADSL 分类 D/P：汽车涂装溶剂苯含量受限"),
        ("108-88-3", "甲苯", 1000.0, "GADSL 分类 D/P：汽车胶粘剂与涂料溶剂 ≥ 0.1% 申报"),
        ("100-42-5", "苯乙烯", 1000.0, "GADSL 分类 D：树脂残余单体 ≥ 0.1% 申报"),
        ("872-50-4", "N-甲基吡咯烷酮 (NMP)", 1000.0, "GADSL 分类 D/P：水性聚氨酯助溶剂，≥ 0.1% 申报且受 REACH 附录 XVII 限制"),
        ("68-12-2", "N,N-二甲基甲酰胺 (DMF)", 1000.0, "GADSL 分类 D/P：聚氨酯溶剂，≥ 0.1% 申报并受欧盟严格限制"),
        ("127-19-5", "N,N-二甲基乙酰胺 (DMAC)", 1000.0, "GADSL 分类 D/P：生殖毒性溶剂，≥ 0.1% 申报"),
        ("584-84-9", "2,4-甲苯二异氰酸酯 (2,4-TDI)", 1000.0, "GADSL 分类 D/P：聚氨酯固化剂游离单体管控"),
        ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯 (MDI)", 1000.0, "GADSL 分类 D/P：聚氨酯固化剂游离单体管控"),
        ("822-06-0", "1,6-己二异氰酸酯 (HDI)", 1000.0, "GADSL 分类 D：脂肪族聚氨酯固化剂游离单体申报"),
        ("4098-71-9", "异佛尔酮二异氰酸酯 (IPDI)", 1000.0, "GADSL 分类 D：水性聚氨酯核心单体，游离单体申报"),
        ("2682-20-4", "2-甲基-4-异噻唑啉-3-酮 (MIT)", 15.0, "GADSL 分类 D：致敏防腐剂，≥ 15 ppm 触发致敏分类与申报"),
        ("26530-20-1", "2-辛基-4-异噻唑啉-3-酮 (OIT)", 15.0, "GADSL 分类 D：防霉剂致敏申报"),
    ]:
        rules.append(make_rule("GRP_GADSL_DP_VOC_ISOCYANATE", cas, name, lim, "ppm", f"≤ {lim:g} ppm（GADSL D/P）", note, "LIMIT", "BLACKLIST", tags))

    # D: Pull full EU REACH SVHC (344 CAS) into GADSL Declarable group (all REACH SVHCs are auto-declarable in GADSL/IMDS at 0.1%!)
    already = {r["cas_no"] for r in rules}
    for cas, sname in load_existing_pack_cas("eu_reach_svhc.json"):
        if cas in already:
            continue
        already.add(cas)
        zh = zh_map.get(cas, "") or sname or cas
        rules.append(make_rule(
            "GRP_GADSL_D_SVHC", cas, zh, 1000.0, "ppm",
            "≤ 1000 ppm (0.1% w/w，GADSL 申报阈值 D)",
            "GADSL 分类 D（IMDS 强制申报）：同步欧盟 REACH SVHC 候选清单，均质材料 ≥ 0.1% 须在 IMDS 材料数据表中申报",
            "LIMIT", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "GADSL",
            "name_zh": "全球汽车申报物质清单 (GADSL 2025/2026)",
            "name_en": "Global Automotive Declarable Substance List (GADSL 2025/2026)",
            "country_region": "全球/企业标准",
            "industry": "涂料与水性材料,胶粘剂与油墨,高分子与塑胶",
            "version": "GADSL 2025/2026（含 PFAS 升级禁止、UV-328、得克隆及 IMDS/SVHC 联动）",
            "profile": {
                "authority": "全球汽车利益相关方组织（GASG）",
                "status": "现行全球汽车供应链准入基准（主机厂 IMDS/CAMDS 申报必检）",
                "effective_date": "2026-02-01（年度滚动更新）",
                "source_ref": "GASG Global Automotive Declarable Substance List (2025/2026); IMDS / ELV 2000/53/EC",
                "applicable_scenarios": "供应汽车主机厂（新能源汽车、乘用车、商用车）的水性汽车涂料、内外饰树脂、密封胶、胶粘剂及零部件。",
                "controlled_objects": "报废车辆指令四大重金属、升级为禁止类(P)的 PFAS、UV-328、得克隆、邻苯、有机锡、环硅氧烷、异氰酸酯及全量 REACH SVHC 申报物质。",
                "core_requirements": "区分禁止类(P)与申报类(D/P)：均质材料超过 0.1%（1000 ppm）或更严法定限值须在 IMDS/CAMDS 如实申报，禁止类物质不得故意添加。",
                "exemption_rules": "部分报废车辆指令重金属合金及汽车售后备件 UV-328/得克隆享有法定期限豁免，须对照最新豁免表核验。",
                "calculation_method": "按汽车零部件均质材料（或干膜涂层）质量分数（ppm w/w）对照 GADSL 报告阈值判定。",
            },
            "source_documents": [{
                "doc_id": "gadsl_authoritative",
                "title": "全球汽车申报物质清单 GADSL (2025/2026) 权威源文件",
                "doc_type": "ENTERPRISE_SPEC",
                "language": "zh-CN / en",
                "official_ref": "GADSL 2025/2026; IMDS; EU ELV 2000/53/EC",
                "source_url": "https://www.gadsl.org/",
                "source_path": "schemas/sources/gadsl.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准对齐全球汽车利益相关方组织（GASG）最新 **GADSL 2025/2026** 汽车供应链申报与禁止清单，"
        "重点同步 2025–2026 年多项 **PFAS 升级为禁止类（P）**、**UV-328（25973-55-1）** 与 **得克隆（13560-89-9）** 全球淘汰条款，"
        "并全量联动欧盟 REACH SVHC 344 个 CAS 作为 IMDS 0.1% 强制申报基线。"
    )
    write_pack_and_source("gadsl.json", "gadsl.md", pack, intro)


# ---------------------------------------------------------------------------
# 2. SONY_SS00259 (24th Edition, enforced 2026-06-01)
# ---------------------------------------------------------------------------
def build_sony_ss00259(zh_map: dict[str, str]):
    groups = [
        {"code": "GRP_SONY_METALS", "name_zh": "Level 1 重金属管控（铅、镉、汞、六价铬、镍）", "name_en": "Heavy Metals (Level 1)", "kind": "GROUP"},
        {"code": "GRP_SONY_PHTHALATES", "name_zh": "Level 1 邻苯二甲酸酯限制（10 项 ≤ 1000 ppm）", "name_en": "Phthalates (Level 1)", "kind": "GROUP"},
        {"code": "GRP_SONY_HALOGEN_FR", "name_zh": "Level 1/2 卤素阻燃剂、SCCP/MCCP 与无卤控制（900/1500 ppm）", "name_en": "Halogens, MCCPs & Flame Retardants", "kind": "GROUP"},
        {"code": "GRP_SONY_PFAS", "name_zh": "Level 1/2 PFAS 全氟物质与总有机氟（≤ 100 ppm）", "name_en": "PFAS & Total Organic Fluorine (24th Ed.)", "kind": "GROUP"},
        {"code": "GRP_SONY_TIN_BP_SILOXANE", "name_zh": "Level 1/2 有机锡、双酚类、APEO 与环硅氧烷", "name_en": "Organotins, Bisphenols, APEO & Siloxanes", "kind": "GROUP"},
        {"code": "GRP_SONY_PAHS_SOLVENTS", "name_zh": "Level 1 多环芳烃、甲醛、富马酸二甲酯与特定溶剂", "name_en": "PAHs, Formaldehyde & Restricted Solvents", "kind": "GROUP"},
    ]
    tags = ["sector:electronics", "sector:coating_ink", "sector:polymer"]
    rules: list[dict] = []

    for cas, name, lim, note in [
        ("7440-43-9", "镉及其化合物", 100.0, "Sony SS-00259 第24版 Level 1：塑料/涂料/油墨中镉 < 100 ppm（包装材料四大重金属总和 < 100 ppm）"),
        ("7439-92-1", "铅及其化合物", 100.0, "Sony SS-00259 第24版 Level 1：涂料/油墨/表面处理总铅 < 100 ppm（一般电子均质材料 < 1000 ppm）"),
        ("7439-97-6", "汞及其化合物", 1000.0, "Sony SS-00259 第24版 Level 1：禁止故意添加（均质材料 < 1000 ppm）"),
        ("18540-29-9", "六价铬及其化合物", 1000.0, "Sony SS-00259 第24版 Level 1：禁止故意添加（均质材料 < 1000 ppm）"),
        ("7758-97-6", "铬酸铅", 100.0, "Sony SS-00259 Level 1：含铅/六价铬颜料严禁用于涂料与油墨"),
        ("1306-23-6", "硫化镉", 100.0, "Sony SS-00259 Level 1：含镉颜料严禁使用"),
        ("7440-02-0", "镍（长期接触皮肤部件）", 500.0, "Sony SS-00259 Level 1：耳机/穿戴设备接触皮肤表面镍释放 ≤ 0.5 ug/cm2/week"),
    ]:
        rules.append(make_rule("GRP_SONY_METALS", cas, name, lim, "ppm", f"< {lim:g} ppm（Sony SS-00259 第24版）", note, "LIMIT", "BLACKLIST", tags))

    for cas, name in PHTHALATES_8[:10]:
        rules.append(make_rule(
            "GRP_SONY_PHTHALATES", cas, name, 1000.0, "ppm",
            "< 1000 ppm (0.1% w/w)",
            "Sony SS-00259 第24版 Level 1：所有部件、涂层、油墨与包装塑料中受控邻苯 < 1000 ppm",
            "LIMIT", "BLACKLIST", tags,
        ))

    for cas, name, lim, note in [
        ("1163-19-5", "十溴二苯醚 (DecaBDE)", 10.0, "Sony SS-00259 第24版 Level 1：严禁使用多溴二苯醚"),
        ("32534-81-9", "五溴二苯醚", 10.0, "Sony SS-00259 第24版 Level 1：严禁使用"),
        ("32536-52-0", "八溴二苯醚", 10.0, "Sony SS-00259 第24版 Level 1：严禁使用"),
        ("59536-65-1", "多溴联苯 (PBBs)", 1000.0, "Sony SS-00259 第24版 Level 1：严禁使用"),
        ("25637-99-4", "六溴环十二烷 (HBCDD)", 100.0, "Sony SS-00259 第24版 Level 1：POPs 阻燃剂禁用"),
        ("85535-84-8", "短链氯化石蜡 (SCCPs)", 0.0, "Sony SS-00259 第24版 Level 1：禁止故意添加"),
        ("85535-85-9", "中链氯化石蜡 (MCCPs)", 1000.0, "Sony SS-00259 第24版加强管控：塑料/涂料/胶粘剂中 MCCP 严控（< 1000 ppm）"),
        ("13560-89-9", "得克隆 (Dechlorane Plus)", 1.0, "Sony SS-00259 第24版 Level 1：同步斯德哥尔摩公约全面禁用"),
        ("84852-53-9", "十溴二苯乙烷 (DBDPE)", 900.0, "Sony SS-00259 无卤规范：溴系阻燃剂按无卤标准 Br ≤ 900 ppm（Cl+Br ≤ 1500 ppm）"),
        ("79-94-7", "四溴双酚 A (TBBPA)", 900.0, "Sony SS-00259 无卤规范：印制电路板/外壳无卤要求 Br ≤ 900 ppm"),
        ("115-96-8", "磷酸三(2-氯乙基)酯 (TCEP)", 1000.0, "Sony SS-00259 Level 1：氯代磷酸酯阻燃剂受限"),
        ("1336-36-3", "多氯联苯 (PCBs)", 0.0, "Sony SS-00259 Level 1：禁止含有"),
        ("25973-55-1", "紫外线吸收剂 UV-328", 1.0, "Sony SS-00259 第24版 Level 1：禁止用于塑料外壳与表面涂层"),
        ("3846-71-7", "酚类紫外吸收剂 UV-320", 1000.0, "Sony SS-00259 Level 1：禁止故意添加"),
        ("3864-99-1", "紫外线吸收剂 UV-327", 1000.0, "Sony SS-00259 Level 1：禁止用于电子塑料与涂层"),
        ("36437-37-3", "紫外线吸收剂 UV-350", 1000.0, "Sony SS-00259 Level 1：禁止用于电子塑料与涂层"),
    ]:
        rules.append(make_rule(
            "GRP_SONY_HALOGEN_FR", cas, name, lim, "ppm",
            "禁止故意添加 (0 ppm)" if lim == 0.0 else f"< {lim:g} ppm（Sony SS-00259 第24版）",
            note, "BAN" if lim == 0.0 else "LIMIT", "BLACKLIST", tags,
        ))

    # PFAS (24th Ed: total organic fluorine <= 100 ppm + individual PFAS bans)
    rules.append(make_rule(
        "GRP_SONY_PFAS", "METRIC:SONY_TOTAL_ORGANIC_FLUORINE", "总有机氟 (Total Organic Fluorine / PFAS 筛查)",
        100.0, "ppm", "≤ 100 ppm (0.01% w/w，纺织/皮革/涂层 PFAS 总有机氟上限)",
        "Sony SS-00259 第24版（2026-06-01 实施）：纺织品与天然/合成皮革制品禁止故意添加 PFAS 且总有机氟 ≤ 100 ppm",
        "LIMIT", "BLACKLIST", tags,
    ))
    for cas, name in PFAS_CORE:
        rules.append(make_rule(
            "GRP_SONY_PFAS", cas, name, 0.025, "ppm",
            "≤ 0.025 ppm (25 ppb，禁止故意添加)",
            "Sony SS-00259 第24版 Level 1：全面禁用 PFOA、PFOS、PFHxS、C9-C14 PFCA 及 PFHxA 相关全氟物质",
            "LIMIT", "BLACKLIST", tags,
        ))

    # Organotins, bisphenols, APEO, siloxanes
    for cas, name in ORGANOTINS:
        rules.append(make_rule(
            "GRP_SONY_TIN_BP_SILOXANE", cas, name, 1000.0, "ppm",
            "< 1000 ppm（以锡计；三取代有机锡禁止故意添加）",
            "Sony SS-00259 第24版 Level 1：三丁基锡/三苯基锡全面禁止，二丁基锡/二辛基锡 < 1000 ppm",
            "LIMIT", "BLACKLIST", tags,
        ))
    for cas, name, lim in [
        ("80-05-7", "双酚 A (BPA)", 200.0),
        ("80-09-1", "双酚 S (BPS)", 1000.0),
        ("25154-52-3", "壬基酚 (NP)", 1000.0),
        ("84852-15-3", "支链 4-壬基酚", 1000.0),
        ("9016-45-9", "壬基酚聚氧乙烯醚 (NPEO)", 1000.0),
        ("556-67-2", "八甲基环四硅氧烷 (D4)", 1000.0),
        ("541-02-6", "十甲基环五硅氧烷 (D5)", 1000.0),
        ("540-97-6", "十二甲基环六硅氧烷 (D6)", 1000.0),
    ]:
        rules.append(make_rule(
            "GRP_SONY_TIN_BP_SILOXANE", cas, name, lim, "ppm",
            f"< {lim:g} ppm（Sony SS-00259 第24版）",
            "Sony SS-00259 第24版管控：塑料、涂层、热敏纸与助剂中双酚、APEO 与环硅氧烷受限",
            "LIMIT", "BLACKLIST", tags,
        ))

    # PAHs, formaldehyde, DMFu, solvents
    for cas, name in PAHS_15[:10]:
        rules.append(make_rule(
            "GRP_SONY_PAHS_SOLVENTS", cas, name, 1.0, "ppm",
            "≤ 1 ppm（长期接触皮肤橡胶/塑料/涂层；玩具 ≤ 0.5 ppm）",
            "Sony SS-00259 第24版 Level 1：接触人体部件多环芳烃严控 ≤ 1 ppm",
            "LIMIT", "BLACKLIST", tags,
        ))
    for cas, name, lim, note in [
        ("50-00-0", "甲醛", 75.0, "Sony SS-00259 第24版：音箱木质板材、纺织品及表面涂层游离甲醛严控"),
        ("624-49-7", "富马酸二甲酯 (DMFu)", 0.1, "Sony SS-00259 Level 1：干燥剂/防霉剂严禁超 0.1 ppm"),
        ("71-43-2", "苯", 1000.0, "Sony SS-00259 Level 1：制造工艺与涂层溶剂禁用苯"),
        ("872-50-4", "N-甲基吡咯烷酮 (NMP)", 1000.0, "Sony SS-00259 制程与材料重点管控溶剂"),
        ("68-12-2", "N,N-二甲基甲酰胺 (DMF)", 1000.0, "Sony SS-00259 制程与材料重点管控溶剂"),
        ("108-88-3", "甲苯", 1000.0, "Sony SS-00259 胶粘剂与喷涂溶剂限值 < 1000 ppm"),
    ]:
        rules.append(make_rule("GRP_SONY_PAHS_SOLVENTS", cas, name, lim, "ppm", f"≤ {lim:g} ppm（Sony SS-00259 第24版）", note, "LIMIT", "BLACKLIST", tags))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "SONY_SS00259",
            "name_zh": "索尼 SS-00259 部件与材料环境管理物质技术标准（第24版）",
            "name_en": "Sony SS-00259 24th Edition (Management Regulations for Environment-Related Substances)",
            "country_region": "全球/企业标准",
            "industry": "电子电器,涂料与水性材料,高分子与塑胶",
            "version": "第24版（2026年5月1日发布，2026年6月1日强制生效）",
            "profile": {
                "authority": "索尼集团（Sony Group Corporation）",
                "status": "现行强制绿色伙伴（Green Partner）准入标准",
                "effective_date": "2026-06-01",
                "source_ref": "Sony Technical Standard SS-00259 24th Edition (May 2026)",
                "applicable_scenarios": "供应索尼及消费电子供应链的电子外壳涂料、水性油墨、胶粘剂、塑料、纺织/皮革配件及包装材料。",
                "controlled_objects": "重金属（涂料总铅 < 100 ppm）、10 项邻苯、卤素阻燃剂与无卤要求、中短链氯化石蜡、PFAS（纺织/皮革总有机氟 ≤ 100 ppm）、UV-328、得克隆、有机锡及 PAHs。",
                "core_requirements": "严禁故意添加 Level 1 禁用物质；第24版进一步收严 PFAS、MCCP、UV-328、得克隆及双酚类阈值，超标材料直接拒收。",
                "exemption_rules": "仅适用 SS-00259 第24版正式附录列明的电子元器件特定豁免项。",
                "calculation_method": "按均质材料质量分数（ppm w/w）与总有机氟（TOF）方法核算。",
            },
            "source_documents": [{
                "doc_id": "sony_ss00259_authoritative",
                "title": "索尼 SS-00259 第24版（2026年6月生效）环境管理物质技术标准权威源文件",
                "doc_type": "ENTERPRISE_SPEC",
                "language": "zh-CN / en",
                "official_ref": "Sony SS-00259 24th Edition (Enforced June 1, 2026)",
                "source_url": "https://www.sony.com/en/SonyInfo/procurementinfo/ss00259/",
                "source_path": "schemas/sources/sony_ss00259.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准严格对齐索尼集团于 **2026年5月1日发布、2026年6月1日强制实施的 SS-00259 第24版**，"
        "重点纳入消费电子涂层/油墨严控的涂料总铅 < 100 ppm、无卤阻燃（Br ≤ 900 ppm）、MCCP/SCCP、UV-328、得克隆、"
        "以及纺织与皮革部件 PFAS 总有机氟 ≤ 100 ppm 核心红线。"
    )
    write_pack_and_source("sony_ss00259.json", "sony_ss00259.md", pack, intro)


# ---------------------------------------------------------------------------
# 3. EU_PPWR_PACKAGING ((EU) 2025/40 effective 2026-08-12 & US TPCH)
# ---------------------------------------------------------------------------
def build_eu_ppwr_packaging():
    groups = [
        {"code": "GRP_PPWR_HEAVY_METALS_SUM", "name_zh": "包装四大重金属加和（Pb + Cd + Hg + Cr(VI) ≤ 100 ppm）", "name_en": "Packaging Heavy Metals Sum (<= 100 ppm)", "kind": "GROUP"},
        {"code": "GRP_PPWR_PFAS_FCM", "name_zh": "食品接触包装 PFAS 强制限值（单项 25 ppb / 总和 250 ppb / 总氟 50 ppm）", "name_en": "Food-Contact Packaging PFAS (Art. 5(5))", "kind": "GROUP"},
        {"code": "GRP_TPCH_PHTHALATES", "name_zh": "美国 TPCH 包装邻苯二甲酸酯限制（≤ 100 ppm）", "name_en": "US TPCH Packaging Phthalates (<= 100 ppm)", "kind": "GROUP"},
        {"code": "GRP_PPWR_INK_COATING_RISK", "name_zh": "包装油墨与光油高风险物质（双酚 A / 光引发剂 / 苯）", "name_en": "Packaging Ink & Coating High-Risk Substances", "kind": "GROUP"},
    ]
    tags = ["sector:coating_ink", "sector:adhesive", "contact:food_or_mouth"]
    rules: list[dict] = []

    # Heavy metals sum <= 100 ppm (GROUP_SUM)
    for cas, name in [
        ("7439-92-1", "铅 (Lead)"),
        ("7440-43-9", "镉 (Cadmium)"),
        ("7439-97-6", "汞 (Mercury)"),
        ("18540-29-9", "六价铬 (Chromium VI)"),
        ("7758-97-6", "铬酸铅"),
        ("1306-23-6", "硫化镉"),
        ("1333-82-0", "三氧化铬"),
    ]:
        rules.append(make_rule(
            "GRP_PPWR_HEAVY_METALS_SUM", cas, name, 100.0, "ppm",
            "≤ 100 ppm（Pb+Cd+Hg+Cr(VI) 四项总和上限）",
            "欧盟 PPWR (EU) 2025/40 第5(4)条 & 美国 TPCH：所有包装及包装油墨/涂层/胶粘剂四大重金属总和 ≤ 100 mg/kg",
            "LIMIT", "GROUP_SUM", ["sector:coating_ink", "sector:adhesive"],
        ))

    # Food-contact packaging PFAS: single 25 ppb (0.025 ppm), sum 250 ppb (0.25 ppm), total fluorine 50 ppm
    rules.append(make_rule(
        "GRP_PPWR_PFAS_FCM", "METRIC:PPWR_TOTAL_FLUORINE", "食品接触包装总氟 / 聚合态 PFAS (Total Fluorine)",
        50.0, "ppm", "≤ 50 ppm（总氟含聚合态 PFAS 上限；超标须提供非 PFAS 证明）",
        "欧盟 PPWR (EU) 2025/40 第5(5)条（2026-08-12 强制）：食品接触包装总氟（含聚合态 PFAS）≤ 50 mg/kg",
        "LIMIT", "BLACKLIST", tags,
    ))
    for cas, name in PFAS_CORE:
        rules.append(make_rule(
            "GRP_PPWR_PFAS_FCM", cas, name, 0.025, "ppm",
            "≤ 0.025 ppm (25 ppb，单项非聚合 PFAS；总和 ≤ 250 ppb)",
            "欧盟 PPWR (EU) 2025/40 第5(5)条（2026-08-12 强制）& 美国 TPCH：食品接触包装严禁故意添加 PFAS，单项非聚合 PFAS ≤ 25 ppb、总和 ≤ 250 ppb",
            "LIMIT", "BLACKLIST", tags,
        ))

    # US TPCH Phthalates <= 100 ppm
    for cas, name in PHTHALATES_8:
        rules.append(make_rule(
            "GRP_TPCH_PHTHALATES", cas, name, 100.0, "ppm",
            "≤ 100 ppm（美国 TPCH 包装邻苯限值）",
            "美国 TPCH（2021 修订版，覆盖 19+ 州）：包装及包装印刷油墨/胶粘剂禁止故意添加邻苯，偶发含量 ≤ 100 ppm",
            "LIMIT", "BLACKLIST", ["sector:coating_ink", "sector:adhesive"],
        ))

    # Packaging ink/coating high-risk substances
    for cas, name, lim, note in [
        ("80-05-7", "双酚 A (BPA)", 0.0, "欧盟 (EU) 2024/3190 食品接触材料全面禁用双酚 A（2025年起生效）"),
        ("119-61-9", "二苯甲酮 (Benzophenone)", 0.6, "欧盟食品包装 UV 油墨光引发剂特定迁移限值 ≤ 0.6 mg/kg"),
        ("71-43-2", "苯", 5.0, "包装印刷油墨与胶粘剂苯残余严控 ≤ 5 ppm"),
        ("108-88-3", "甲苯", 1000.0, "食品包装油墨与胶粘剂甲苯残余严控"),
        ("85535-84-8", "短链氯化石蜡 (SCCPs)", 0.0, "包装材料与油墨严禁含有"),
    ]:
        rules.append(make_rule(
            "GRP_PPWR_INK_COATING_RISK", cas, name, lim, "ppm",
            "禁止添加 (0 ppm)" if lim == 0.0 else f"≤ {lim:g} ppm",
            note, "BAN" if lim == 0.0 else "LIMIT", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "EU_PPWR_PACKAGING",
            "name_zh": "欧盟新包装法规 (EU) 2025/40 (PPWR) 与美国 TPCH 包装法规",
            "name_en": "EU Packaging and Packaging Waste Regulation (EU) 2025/40 (PPWR) & US TPCH",
            "country_region": "欧盟/欧洲",
            "industry": "胶粘剂与油墨,涂料与水性材料,高分子与塑胶",
            "version": "Regulation (EU) 2025/40（2026年8月12日全面实施）+ US TPCH 2021 修订版",
            "profile": {
                "authority": "欧洲议会与欧盟理事会 & 美国包装有毒物质清除联盟（TPCH）",
                "status": "强制生效（出口欧美包装油墨、水性光油、包装胶粘剂必检）",
                "effective_date": "2026-08-12（EU PPWR 全面实施）",
                "source_ref": "欧盟包装与包装废弃物法规 (EU) 2025/40 第5(4)-(5)条；美国 TPCH 包装模型法 (2021)",
                "applicable_scenarios": "出口欧盟与美国的食品及非食品包装印刷油墨、水性上光油、阻隔涂层、复合胶粘剂及塑料/纸质包装基材。",
                "controlled_objects": "四大重金属（铅+镉+汞+六价铬 ≤ 100 ppm）、食品接触包装 PFAS（单项 25 ppb / 总和 250 ppb / 总氟 50 ppm）、TPCH 邻苯（≤ 100 ppm）及 BPA。",
                "core_requirements": "所有包装四大重金属总和 ≤ 100 ppm；食品接触包装自 2026年8月12日起强制执行 PFAS 三档上限；美国 TPCH 额外限制所有邻苯 ≤ 100 ppm。",
                "exemption_rules": "若总氟超 50 ppm 但可提供技术证据证明完全源于非 PFAS 氟化物，可在 EU PPWR 符合性声明中豁免。",
                "calculation_method": "重金属按四种元素质量分数加和判定；非聚合 PFAS 按靶向定量（ppb）判定，聚合 PFAS 按总氟（ppm）筛查。",
            },
            "source_documents": [{
                "doc_id": "eu_ppwr_packaging_authoritative",
                "title": "欧盟新包装法规 PPWR (EU) 2025/40（2026年8月12日实施）与美国 TPCH 权威源文件",
                "doc_type": "OFFICIAL_TEXT",
                "language": "zh-CN / en",
                "official_ref": "Regulation (EU) 2025/40 Art. 5; US TPCH 2021",
                "source_url": "https://eur-lex.europa.eu/eli/reg/2025/40/oj",
                "source_path": "schemas/sources/eu_ppwr_packaging.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准整合 **欧盟新包装法规 PPWR（Regulation (EU) 2025/40，2026年8月12日全面强制实施）** 第 5 条与 **美国 TPCH 包装模型法**，"
        "核心覆盖所有包装四大重金属加和 ≤ 100 ppm、食品接触包装 PFAS 强制三档限值（单项 25 ppb、总和 250 ppb、总氟 50 ppm）及美国 TPCH 邻苯 ≤ 100 ppm。"
    )
    write_pack_and_source("eu_ppwr_packaging.json", "eu_ppwr_packaging.md", pack, intro)


# ---------------------------------------------------------------------------
# 4. CN_GB4806_10_FCM (GB 4806.10-2025 effective 2026-09-02 & GB 9685)
# ---------------------------------------------------------------------------
def build_cn_gb4806_10_fcm():
    groups = [
        {"code": "GRP_GB4806_GENERAL", "name_zh": "GB 4806.10-2025 通用理化与重金属指标（2026-09-02 实施）", "name_en": "General Physicochemical & Heavy Metal Limits", "kind": "GROUP"},
        {"code": "GRP_GB4806_PAA_ND", "name_zh": "GB 4806.10-2025 新增芳香族伯胺（PAA）迁移总量不得检出（≤ 0.01 mg/kg）", "name_en": "Primary Aromatic Amines (ND <= 0.01 mg/kg)", "kind": "GROUP"},
        {"code": "GRP_GB4806_EPOXY_BP", "name_zh": "环氧涂层双酚类与 BADGE 特定迁移限值（SML）", "name_en": "Epoxy Bisphenols & BADGE SMLs", "kind": "GROUP"},
        {"code": "GRP_GB4806_ISOCYANATE", "name_zh": "聚氨酯涂层异氰酸酯单体残留限值（≤ 1 mg/kg）", "name_en": "Isocyanate Monomer Residual Limits", "kind": "GROUP"},
        {"code": "GRP_GB4806_MONOMER_ADDITIVE", "name_zh": "丙烯酸/苯乙烯/甲醛/邻苯/防腐剂特定迁移限值（GB 9685）", "name_en": "Monomers, Plasticizers & Biocides SMLs", "kind": "GROUP"},
    ]
    tags = ["sector:coating_ink", "contact:food_or_mouth"]
    rules: list[dict] = []

    rules.append(make_rule(
        "GRP_GB4806_GENERAL", "METRIC:GB4806_10_OVERALL_MIGRATION", "食品接触涂层总迁移量",
        10.0, "mg/dm2", "≤ 10 mg/dm2（婴幼儿专用产品 ≤ 60 mg/kg）",
        "GB 4806.10-2025 表1（2026-09-02 实施，新增覆盖纸与纸板食品接触涂层）：直接接触食品涂层总迁移量上限",
        "LIMIT", "BLACKLIST", tags,
    ))
    rules.append(make_rule(
        "GRP_GB4806_GENERAL", "7439-92-1", "重金属（以铅 Pb 计）",
        1.0, "ppm", "≤ 1.0 mg/kg（4% 乙酸浸泡液迁移限值）",
        "GB 4806.10-2025 表1：食品接触用涂料及涂层重金属（以 Pb 计）≤ 1.0 mg/kg",
        "LIMIT", "BLACKLIST", tags,
    ))
    rules.append(make_rule(
        "GRP_GB4806_GENERAL", "7440-43-9", "镉（食品接触涂层重金属迁移）",
        1.0, "ppm", "≤ 1.0 mg/kg（按重金属总量及严禁添加重金属着色剂控制）",
        "GB 4806.10-2025 & GB 9685：食品接触涂层严禁使用含镉颜料",
        "LIMIT", "BLACKLIST", tags,
    ))
    rules.append(make_rule(
        "GRP_GB4806_GENERAL", "18540-29-9", "六价铬（食品接触涂层）",
        0.01, "ppm", "不得检出 (≤ 0.01 mg/kg)",
        "GB 4806.10-2025：食品接触涂层严禁使用六价铬防锈颜料",
        "LIMIT", "BLACKLIST", tags,
    ))

    # PAA <= 0.01 mg/kg ND (new mandatory index in GB 4806.10-2025!)
    for cas, name in CARCINOGENIC_PAA:
        rules.append(make_rule(
            "GRP_GB4806_PAA_ND", cas, name, 0.01, "ppm",
            "不得检出（检出限 0.01 mg/kg，GB 4806.10-2025 新增强制指标）",
            "GB 4806.10-2025 表1 新增指标：含芳香族异氰酸酯或偶氮着色剂的食品接触涂层，芳香族伯胺迁移总量不得检出（DL = 0.01 mg/kg）",
            "LIMIT", "BLACKLIST", tags,
        ))

    # Epoxy / Bisphenols / BADGE
    for cas, name, lim, note in [
        ("80-05-7", "双酚 A (BPA)", 0.6, "GB 4806.10-2025 & GB 9685：SML ≤ 0.6 mg/kg（婴幼儿食品接触涂层严禁使用 BPA）"),
        ("80-09-1", "双酚 S (BPS)", 0.05, "GB 9685：SML ≤ 0.05 mg/kg"),
        ("1675-54-3", "双酚 A 二缩水甘油醚 (BADGE)", 9.0, "GB 4806.10-2025：BADGE 及其水解产物加和 SML(T) ≤ 9 mg/kg；氯代衍生物加和 ≤ 1 mg/kg"),
        ("25068-38-6", "双酚 A 环氧树脂低聚物", 9.0, "GB 4806.10-2025：须满足 BADGE 系列特定迁移总量 ≤ 9 mg/kg 及氯代衍生物 ≤ 1 mg/kg"),
        ("106-89-8", "环氧氯丙烷", 1.0, "GB 9685：涂层中残留量 QM ≤ 1 mg/kg，迁移不得检出"),
    ]:
        rules.append(make_rule("GRP_GB4806_EPOXY_BP", cas, name, lim, "ppm", f"≤ {lim:g} mg/kg（SML/QM）", note, "LIMIT", "BLACKLIST", tags))

    # Isocyanate monomers (QM <= 1 mg/kg in final coating)
    for cas, name in [
        ("584-84-9", "2,4-甲苯二异氰酸酯 (2,4-TDI)"),
        ("91-08-7", "2,6-甲苯二异氰酸酯 (2,6-TDI)"),
        ("26471-62-5", "甲苯二异氰酸酯混合物 (TDI)"),
        ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯 (MDI)"),
        ("822-06-0", "1,6-己二异氰酸酯 (HDI)"),
        ("4098-71-9", "异佛尔酮二异氰酸酯 (IPDI)"),
        ("5124-30-1", "二环己基甲烷-4,4'-二异氰酸酯 (HMDI)"),
    ]:
        rules.append(make_rule(
            "GRP_GB4806_ISOCYANATE", cas, name, 1.0, "ppm",
            "≤ 1.0 mg/kg（干膜涂层中异氰酸酯根残留量 QM 上限）",
            "GB 4806.10-2025 & GB 9685：聚氨酯食品接触涂层最终产品中游离异氰酸酯单体残留 ≤ 1 mg/kg（以 NCO 计）",
            "LIMIT", "BLACKLIST", tags,
        ))

    # Monomers, phthalates, formaldehyde, biocides (GB 9685)
    for cas, name, lim, note in [
        ("50-00-0", "甲醛", 15.0, "GB 4806.10-2025 & GB 9685：甲醛及六亚甲基四胺特定迁移总量 SML(T) ≤ 15 mg/kg"),
        ("108-78-1", "三聚氰胺", 2.5, "GB 9685：氨基烤漆涂层三聚氰胺 SML ≤ 2.5 mg/kg（婴幼儿 ≤ 1.0 mg/kg）"),
        ("108-95-2", "苯酚", 3.0, "GB 9685：酚醛涂料苯酚特定迁移限值 SML ≤ 3 mg/kg"),
        ("79-10-7", "丙烯酸", 6.0, "GB 9685：丙烯酸类单体 SML(T) ≤ 6 mg/kg"),
        ("80-62-6", "甲基丙烯酸甲酯 (MMA)", 6.0, "GB 9685：甲基丙烯酸类单体 SML(T) ≤ 6 mg/kg"),
        ("141-32-2", "丙烯酸丁酯 (BA)", 6.0, "GB 9685：丙烯酸酯类单体 SML(T) ≤ 6 mg/kg"),
        ("107-13-1", "丙烯腈", 0.01, "GB 9685：丙烯腈迁移不得检出（DL = 0.01 mg/kg）"),
        ("75-01-4", "氯乙烯", 0.01, "GB 9685：氯乙烯单体残留 ≤ 1 mg/kg 且迁移不得检出（0.01 mg/kg）"),
        ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯 (DEHP)", 1.5, "GB 9685：仅限非脂肪食品接触重复使用材料，SML ≤ 1.5 mg/kg"),
        ("84-74-2", "邻苯二甲酸二丁酯 (DBP)", 0.3, "GB 9685：SML ≤ 0.3 mg/kg"),
        ("85-68-7", "邻苯二甲酸丁苄酯 (BBP)", 30.0, "GB 9685：SML ≤ 30 mg/kg"),
        ("28553-12-0", "邻苯二甲酸二异壬酯 (DINP)", 9.0, "GB 9685：DINP+DIDP SML(T) ≤ 9 mg/kg"),
        ("2682-20-4", "2-甲基-4-异噻唑啉-3-酮 (MIT)", 0.5, "GB 9685：水性食品接触涂层/纸涂料罐内防腐剂 MIT 特定迁移限值 ≤ 0.5 mg/kg"),
        ("2634-33-5", "1,2-苯并异噻唑啉-3-酮 (BIT)", 0.5, "GB 9685：水性食品接触涂层罐内防腐剂 BIT 特定迁移限值 ≤ 0.5 mg/kg"),
        ("111-46-6", "二甘醇 (DEG)", 30.0, "GB 9685：乙二醇与二甘醇 SML(T) ≤ 30 mg/kg"),
        ("107-21-1", "乙二醇", 30.0, "GB 9685：乙二醇与二甘醇 SML(T) ≤ 30 mg/kg"),
        ("100-41-4", "乙苯", 0.6, "食品接触涂层苯系物溶剂残余严控"),
        ("108-88-3", "甲苯", 1.2, "食品接触涂层甲苯特定迁移参考限值"),
    ]:
        rules.append(make_rule("GRP_GB4806_MONOMER_ADDITIVE", cas, name, lim, "ppm", f"≤ {lim:g} mg/kg（GB 4806.10-2025 / GB 9685）", note, "LIMIT", "BLACKLIST", tags))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "CN_GB4806_10_FCM",
            "name_zh": "中国食品安全国家标准 食品接触用涂料及涂层 (GB 4806.10-2025 & GB 9685)",
            "name_en": "China Food Safety Standard GB 4806.10-2025 (Food-Contact Coatings) & GB 9685",
            "country_region": "中国",
            "industry": "涂料与水性材料,胶粘剂与油墨",
            "version": "GB 4806.10-2025（2025年9月2日发布，2026年9月2日正式实施）+ GB 9685",
            "profile": {
                "authority": "国家卫生健康委员会 & 国家市场监督管理总局",
                "status": "强制性国家标准（2026年9月2日正式替代 GB 4806.10-2016）",
                "effective_date": "2026-09-02",
                "source_ref": "GB 4806.10-2025《食品安全国家标准 食品接触用涂料及涂层》；GB 9685-2016 及历次增补公告",
                "applicable_scenarios": "中国境内生产销售的金属罐内涂、炊具不粘涂层、食品包装纸与纸板水性阻隔涂层及印刷上光油。",
                "controlled_objects": "总迁移量、高锰酸钾消耗量、重金属（以 Pb 计 ≤ 1.0 mg/kg）、2025 新标新增芳香族伯胺 PAA（≤ 0.01 mg/kg 不得检出）、BPA/BADGE、异氰酸酯残留及 GB 9685 单体/防腐剂。",
                "core_requirements": "GB 4806.10-2025 首次将纸和纸板表面食品接触涂层纳入监管，并强制新增芳香族伯胺迁移总量不得检出（检出限 0.01 mg/kg）。",
                "exemption_rules": "间接接触食品的涂层按直接接触层对应标准执行；总迁移量仅适用于直接接触食品的涂层。",
                "calculation_method": "标准限值多为食品模拟液特定迁移量（SML，mg/kg）或干膜残留量（QM，mg/kg）；配方预筛时超标须通过迁移试验验证。",
            },
            "source_documents": [{
                "doc_id": "cn_gb4806_10_fcm_authoritative",
                "title": "中国食品接触用涂料及涂层强制国标 GB 4806.10-2025（2026-09-02 实施）与 GB 9685 权威源文件",
                "doc_type": "OFFICIAL_TEXT",
                "language": "zh-CN",
                "official_ref": "GB 4806.10-2025; GB 9685-2016",
                "source_url": "https://sppt.cfsa.net.cn:8086/db",
                "source_path": "schemas/sources/cn_gb4806_10_fcm.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准依据国家卫健委与市场监管总局于 **2025年9月2日发布、2026年9月2日正式实施的 GB 4806.10-2025** 编制，"
        "正式替代旧版 GB 4806.10-2016，核心升级包括：**将纸与纸板表面食品接触涂层纳入强制监管**、"
        "**新增芳香族伯胺（PAA）迁移总量不得检出（≤ 0.01 mg/kg）**，并整合 GB 9685 常见涂料单体与防腐剂 SML/QM 限值。"
    )
    write_pack_and_source("cn_gb4806_10_fcm.json", "cn_gb4806_10_fcm.md", pack, intro)


# ---------------------------------------------------------------------------
# 5. US_CPSIA_ASTM_F963 (CPSIA 16 CFR 1303/1307 & ASTM F963-23)
# ---------------------------------------------------------------------------
def build_us_cpsia_astm_f963():
    groups = [
        {"code": "GRP_CPSIA_TOTAL_LEAD", "name_zh": "CPSIA 表面涂层总铅强制上限（≤ 90 ppm；基材 ≤ 100 ppm）", "name_en": "CPSIA Total Lead Limit (90 ppm Coating)", "kind": "GROUP"},
        {"code": "GRP_ASTMF963_SOLUBLE_METALS", "name_zh": "美国玩具安全标准 F963-23 八大可溶性重金属迁移限值", "name_en": "ASTM F963-23 8 Soluble Heavy Metals", "kind": "GROUP"},
        {"code": "GRP_CPSIA_PHTHALATES_8", "name_zh": "16 CFR 1307 八项永久禁止邻苯二甲酸酯（≤ 1000 ppm）", "name_en": "16 CFR 1307 8 Permanent Banned Phthalates", "kind": "GROUP"},
    ]
    tags = ["sector:consumer_toy", "sector:coating_ink", "contact:food_or_mouth"]
    rules: list[dict] = []

    for cas, name in [
        ("7439-92-1", "铅 (Lead)"),
        ("1317-36-8", "氧化铅"),
        ("1314-41-6", "四氧化三铅"),
        ("7758-97-6", "铬酸铅"),
        ("301-04-2", "乙酸铅"),
        ("10099-74-8", "硝酸铅"),
    ]:
        rules.append(make_rule(
            "GRP_CPSIA_TOTAL_LEAD", cas, name, 90.0, "ppm",
            "≤ 90 ppm（16 CFR 1303 表面涂层总铅；可接触基材 ≤ 100 ppm）",
            "美国 CPSIA Section 101 & 16 CFR 1303：12 岁及以下儿童产品油漆与表面涂层总铅不得超过 90 ppm",
            "LIMIT", "BLACKLIST", tags,
        ))

    metal_specs = [
        (60.0, "锑 Sb", [("7440-36-0", "锑 (Antimony)"), ("1309-64-4", "三氧化二锑"), ("1345-04-6", "三硫化二锑")]),
        (25.0, "砷 As", [("7440-38-2", "砷 (Arsenic)"), ("1327-53-3", "三氧化二砷"), ("1303-28-2", "五氧化二砷")]),
        (1000.0, "钡 Ba", [("7440-39-3", "钡 (Barium)"), ("7727-43-7", "硫酸钡"), ("513-77-9", "碳酸钡")]),
        (75.0, "镉 Cd", [("7440-43-9", "镉 (Cadmium)"), ("1306-19-0", "氧化镉"), ("1306-23-6", "硫化镉"), ("10108-64-2", "氯化镉")]),
        (60.0, "铬 Cr", [("7440-47-3", "铬 (Chromium)"), ("18540-29-9", "六价铬"), ("1333-82-0", "三氧化铬"), ("1308-38-9", "三氧化二铬")]),
        (60.0, "汞 Hg", [("7439-97-6", "汞 (Mercury)"), ("7487-94-7", "氯化汞"), ("21908-53-2", "氧化汞")]),
        (500.0, "硒 Se", [("7782-49-2", "硒 (Selenium)"), ("7446-08-4", "二氧化硒")]),
    ]
    for lim, elem, cas_items in metal_specs:
        for cas, name in cas_items:
            rules.append(make_rule(
                "GRP_ASTMF963_SOLUBLE_METALS", cas, name, lim, "ppm",
                f"≤ {lim:g} ppm（F963-23 可溶性{elem}上限）",
                f"美国玩具安全标准 F963-23 (16 CFR 1250) 第4.3.5节：玩具表面涂层与可接触基材可溶性{elem} ≤ {lim:g} mg/kg",
                "LIMIT", "BLACKLIST", tags,
            ))

    for cas, name in PHTHALATES_8:
        rules.append(make_rule(
            "GRP_CPSIA_PHTHALATES_8", cas, name, 1000.0, "ppm",
            "≤ 1000 ppm (0.1% w/w，16 CFR 1307 永久禁令)",
            "美国 CPSIA & 16 CFR Part 1307：儿童玩具与儿童护理用品可塑部件及涂层中单项受限邻苯不得超过 0.1%",
            "LIMIT", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "US_CPSIA_ASTM_F963",
            "name_zh": "美国消费品安全改进法 (CPSIA) 与 ASTM F963-23 玩具安全标准",
            "name_en": "US CPSIA (16 CFR 1303/1307) & ASTM F963-23 (16 CFR 1250) Toy Safety Standard",
            "country_region": "北美洲",
            "industry": "消费品与玩具,涂料与水性材料,胶粘剂与油墨",
            "version": "ASTM F963-23（2024年4月强制）+ CPSIA 16 CFR 1303 / 1307 现行版",
            "profile": {
                "authority": "美国消费品安全委员会（CPSC）",
                "status": "联邦强制法律标准（出口美国儿童产品与玩具涂层签发 CPC 证书必检）",
                "effective_date": "2024-04-20（美国玩具安全标准 F963-23 联邦强制生效）",
                "source_ref": "CPSIA 第101与108节；16 CFR 1250 / 1303 / 1307；美国玩具安全标准 F963-23",
                "applicable_scenarios": "出口美国 12 岁及以下儿童玩具、儿童家具、文具及儿童护理用品的水性漆、油墨、塑料与涂层。",
                "controlled_objects": "涂层总铅（≤ 90 ppm）、基材总铅（≤ 100 ppm）、美国玩具安全标准 F963 八大可溶性重金属（Sb/As/Ba/Cd/Cr/Pb/Hg/Se）及 16 CFR 1307 八项永久禁用邻苯。",
                "core_requirements": "所有出口美国儿童产品须经 CPSC 认可第三方实验室检测合格并签发儿童产品证书（CPC）。",
                "exemption_rules": "纸张、未加工天然木材等特定豁免材质可免测部分可溶性重金属，但表面涂层与油墨绝不豁免总铅 90 ppm 要求。",
                "calculation_method": "总铅按干膜涂层总质量分数测定；八大重金属按 0.07 mol/L HCl 模拟胃液可溶性迁移值测定；邻苯按单项质量分数测定。",
            },
            "source_documents": [{
                "doc_id": "us_cpsia_astm_f963_authoritative",
                "title": "美国 CPSIA 与 ASTM F963-23（16 CFR 1250/1303/1307）玩具安全标准权威源文件",
                "doc_type": "OFFICIAL_TEXT",
                "language": "zh-CN / en",
                "official_ref": "16 CFR 1250 (ASTM F963-23); 16 CFR 1303; 16 CFR 1307",
                "source_url": "https://www.cpsc.gov/Business--Manufacturing/Business-Education/Toy-Safety",
                "source_path": "schemas/sources/us_cpsia_astm_f963.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准整合美国联邦强制性儿童产品法规 **CPSIA（16 CFR 1303/1307）** 与最新 **ASTM F963-23（16 CFR 1250）**，"
        "覆盖表面涂层总铅 ≤ 90 ppm、八大可溶性重金属（Sb 60 / As 25 / Ba 1000 / Cd 75 / Cr 60 / Pb 90 / Hg 60 / Se 500 ppm）"
        "以及 16 CFR 1307 八项永久禁用邻苯二甲酸酯（≤ 1000 ppm），与欧盟 `EN 71-3` 构成欧美玩具合规双标闭环。"
    )
    write_pack_and_source("us_cpsia_astm_f963.json", "us_cpsia_astm_f963.md", pack, intro)


# ---------------------------------------------------------------------------
# 6. OEKO_TEX_STANDARD_100 (2025/2026 Edition)
# ---------------------------------------------------------------------------
def build_oeko_tex_100():
    groups = [
        {"code": "GRP_OEKO_PFAS_TF", "name_zh": "PFAS 禁用与总氟上限（Total Fluorine ≤ 100 ppm；PFOS ≤ 0.025 ppm）", "name_en": "PFAS & Total Fluorine (2025-2026)", "kind": "GROUP"},
        {"code": "GRP_OEKO_BISPHENOLS", "name_zh": "双酚类严控（2025 BPA ≤ 10 ppm；2026 新增 BPS）", "name_en": "Bisphenols (BPA <= 10 ppm, BPS)", "kind": "GROUP"},
        {"code": "GRP_OEKO_FORMALDEHYDE", "name_zh": "游离与可释放甲醛（Class I 婴幼儿 ≤ 16 ppm / Class II 贴肤 ≤ 75 ppm）", "name_en": "Formaldehyde Limits", "kind": "GROUP"},
        {"code": "GRP_OEKO_METALS", "name_zh": "可萃取重金属（Cr(VI) / Cd / Pb / As / Co / Ni / Hg / Sb）", "name_en": "Extractable Heavy Metals", "kind": "GROUP"},
        {"code": "GRP_OEKO_ORGANOTIN", "name_zh": "有机锡化合物（TBT/TPhT ≤ 0.5 ppm；DBT/DOT ≤ 1.0 ppm）", "name_en": "Organotin Compounds", "kind": "GROUP"},
        {"code": "GRP_OEKO_PHTHALATE_APEO", "name_zh": "邻苯二甲酸酯（≤ 500–1000 ppm）与 APEO（≤ 10–100 ppm）", "name_en": "Phthalates & APEO", "kind": "GROUP"},
        {"code": "GRP_OEKO_PAHS_PHENOLS", "name_zh": "多环芳烃 PAHs、氯苯酚、苯酚与 2025–2026 新增 SVHC", "name_en": "PAHs, Chlorophenols & 2025-2026 SVHCs", "kind": "GROUP"},
        {"code": "GRP_OEKO_AZO_AMINES", "name_zh": "致癌芳香胺（禁用偶氮染料分解胺 ≤ 20 ppm）", "name_en": "Carcinogenic Arylamines (<= 20 ppm)", "kind": "GROUP"},
    ]
    tags = ["sector:textile_leather", "sector:coating_ink", "contact:skin_contact"]
    rules: list[dict] = []

    rules.append(make_rule(
        "GRP_OEKO_PFAS_TF", "METRIC:OEKOTEX_TOTAL_FLUORINE", "总氟含量 (Total Fluorine / PFAS 筛查)",
        100.0, "ppm", "≤ 100 mg/kg（Standard 100 / Leather / Eco Passport 通用上限）",
        "OEKO-TEX 2025–2026 现行标准：全面禁止故意添加 PFAS，总氟筛查限值 ≤ 100 mg/kg（非 PFAS 氟化物须提交证明）",
        "LIMIT", "BLACKLIST", tags,
    ))
    for cas, name in PFAS_CORE:
        lim = 0.025 if cas in {"1763-23-1", "335-67-1", "355-46-4", "307-24-4"} else 0.25
        rules.append(make_rule(
            "GRP_OEKO_PFAS_TF", cas, name, lim, "ppm",
            f"≤ {lim:g} mg/kg（OEKO-TEX 2025–2026 收严限值）",
            "OEKO-TEX Standard 100 (2025–2026)：PFOS/PFOA/PFHxS 严控至 0.025 mg/kg（25 ug/kg），其他 PFAS 及前体 ≤ 0.25 mg/kg",
            "LIMIT", "BLACKLIST", tags,
        ))

    # Bisphenols (2025 BPA slashed to 10 ppm; 2026 BPS added)
    rules.append(make_rule(
        "GRP_OEKO_BISPHENOLS", "80-05-7", "双酚 A (BPA)", 10.0, "ppm",
        "≤ 10 mg/kg（2025年4月由 100 mg/kg 大幅收严至 10 mg/kg）",
        "OEKO-TEX Standard 100 (2025–2026)：内分泌干扰物双酚 A 限值收严至 10 mg/kg",
        "LIMIT", "BLACKLIST", tags,
    ))
    rules.append(make_rule(
        "GRP_OEKO_BISPHENOLS", "80-09-1", "双酚 S (BPS)", 100.0, "ppm",
        "≤ 100 mg/kg（2026年6月正式纳入 Leather 与 Standard 100 管控）",
        "OEKO-TEX 2026年6月最新修订：堵住 BPA 替代品漏洞，正式管控双酚 S",
        "LIMIT", "BLACKLIST", tags,
    ))
    rules.append(make_rule(
        "GRP_OEKO_BISPHENOLS", "620-92-8", "双酚 F (BPF)", 1000.0, "ppm",
        "≤ 1000 mg/kg（观察与管控阈值）",
        "OEKO-TEX 双酚替代物重点监控项",
        "LIMIT", "BLACKLIST", tags,
    ))

    # Formaldehyde
    rules.append(make_rule(
        "GRP_OEKO_FORMALDEHYDE", "50-00-0", "甲醛 (Formaldehyde)", 16.0, "ppm",
        "≤ 16 mg/kg（Class I 婴幼儿；Class II 直接贴肤 ≤ 75 mg/kg；Class III/IV ≤ 300 mg/kg）",
        "OEKO-TEX Standard 100：游离与水解甲醛按四类产品分级严控",
        "LIMIT", "BLACKLIST", tags,
    ))

    # Extractable heavy metals (Class I strictest)
    for cas, name, lim, note in [
        ("18540-29-9", "六价铬 Cr(VI)", 0.5, "OEKO-TEX Standard 100：可萃取六价铬 ≤ 0.5 mg/kg（检出限级）"),
        ("7440-43-9", "镉 (Cadmium)", 0.1, "OEKO-TEX Standard 100：可萃取镉 ≤ 0.1 mg/kg（总镉 ≤ 40 mg/kg）"),
        ("7439-92-1", "铅 (Lead)", 0.2, "OEKO-TEX Standard 100：Class I 可萃取铅 ≤ 0.2 mg/kg（Class II-IV ≤ 1.0 mg/kg；总铅 ≤ 90 mg/kg）"),
        ("7440-38-2", "砷 (Arsenic)", 0.2, "OEKO-TEX Standard 100：Class I 可萃取砷 ≤ 0.2 mg/kg（其他 ≤ 1.0 mg/kg）"),
        ("7439-97-6", "汞 (Mercury)", 0.02, "OEKO-TEX Standard 100：可萃取汞 ≤ 0.02 mg/kg"),
        ("7440-48-4", "钴 (Cobalt)", 1.0, "OEKO-TEX Standard 100：Class I 可萃取钴 ≤ 1.0 mg/kg（其他 ≤ 4.0 mg/kg）"),
        ("7440-02-0", "镍 (Nickel)", 1.0, "OEKO-TEX Standard 100：Class I 可萃取镍 ≤ 1.0 mg/kg（其他 ≤ 4.0 mg/kg）"),
        ("7440-36-0", "锑 (Antimony)", 30.0, "OEKO-TEX Standard 100：可萃取锑 ≤ 30 mg/kg"),
        ("7440-47-3", "总铬 (Chromium)", 1.0, "OEKO-TEX Standard 100：Class I 可萃取铬 ≤ 1.0 mg/kg（其他 ≤ 2.0 mg/kg）"),
        ("7440-50-8", "铜 (Copper)", 25.0, "OEKO-TEX Standard 100：Class I 可萃取铜 ≤ 25 mg/kg（其他 ≤ 50 mg/kg）"),
    ]:
        rules.append(make_rule("GRP_OEKO_METALS", cas, name, lim, "ppm", f"≤ {lim:g} mg/kg（可萃取 Class I）", note, "LIMIT", "BLACKLIST", tags))

    # Organotins
    for cas, name in ORGANOTINS:
        lim = 0.5 if cas in {"56-35-9", "1461-22-9", "639-58-7"} else 1.0
        rules.append(make_rule(
            "GRP_OEKO_ORGANOTIN", cas, name, lim, "ppm",
            f"≤ {lim:g} mg/kg（OEKO-TEX Class I）",
            "OEKO-TEX Standard 100：水性聚氨酯与皮革涂层有机锡严控（TBT/TPhT ≤ 0.5 mg/kg，DBT/DOT ≤ 1.0 mg/kg）",
            "LIMIT", "BLACKLIST", tags,
        ))

    # Phthalates & APEO
    for cas, name in PHTHALATES_8:
        rules.append(make_rule(
            "GRP_OEKO_PHTHALATE_APEO", cas, name, 500.0, "ppm",
            "≤ 500 mg/kg（Class I；Class II-IV ≤ 1000 mg/kg）",
            "OEKO-TEX Standard 100：涂层、印花与塑料配件邻苯二甲酸酯总量严格限值",
            "LIMIT", "BLACKLIST", tags,
        ))
    for cas, name, lim in [
        ("25154-52-3", "壬基酚 (NP)", 10.0),
        ("84852-15-3", "支链 4-壬基酚", 10.0),
        ("140-66-9", "对特辛基酚 (OP)", 10.0),
        ("9016-45-9", "壬基酚聚氧乙烯醚 (NPEO)", 100.0),
        ("9002-93-1", "辛基酚聚氧乙烯醚 (OPEO)", 100.0),
    ]:
        rules.append(make_rule(
            "GRP_OEKO_PHTHALATE_APEO", cas, name, lim, "ppm",
            f"≤ {lim:g} mg/kg（OEKO-TEX 烷基酚/APEO 限值）",
            "OEKO-TEX Standard 100：NP+OP 总和 ≤ 10 mg/kg；NP+OP+NPEO+OPEO 总和 ≤ 100 mg/kg",
            "LIMIT", "BLACKLIST", tags,
        ))

    # PAHs, phenols, 2025-2026 SVHCs & siloxanes
    for cas, name in PAHS_15[:10]:
        rules.append(make_rule(
            "GRP_OEKO_PAHS_PHENOLS", cas, name, 0.5, "ppm",
            "≤ 0.5 mg/kg（Class I 单项；Class II-IV ≤ 1.0 mg/kg）",
            "OEKO-TEX Standard 100：24 项多环芳烃重点致癌项单项 ≤ 0.5 mg/kg（Class I）",
            "LIMIT", "BLACKLIST", tags,
        ))
    for cas, name, lim, note in [
        ("87-86-5", "五氯苯酚 (PCP)", 0.05, "OEKO-TEX Standard 100：Class I 氯苯酚 ≤ 0.05 mg/kg（其他 ≤ 0.5 mg/kg）"),
        ("108-95-2", "苯酚", 20.0, "OEKO-TEX Standard 100：Class I 苯酚 ≤ 20 mg/kg（其他 ≤ 50 mg/kg）"),
        ("84852-53-9", "十溴二苯乙烷 (DBDPE)", 1000.0, "OEKO-TEX 2025–2026 新增 SVHC 管控项 ≤ 1000 mg/kg"),
        ("141-62-8", "十甲基四硅氧烷 (L4)", 1000.0, "OEKO-TEX 2025–2026 新增硅氧烷 SVHC 管控项 ≤ 1000 mg/kg"),
        ("556-67-2", "八甲基环四硅氧烷 (D4)", 1000.0, "OEKO-TEX 环硅氧烷管控 ≤ 1000 mg/kg"),
        ("541-02-6", "十甲基环五硅氧烷 (D5)", 1000.0, "OEKO-TEX 环硅氧烷管控 ≤ 1000 mg/kg"),
        ("540-97-6", "十二甲基环六硅氧烷 (D6)", 1000.0, "OEKO-TEX 环硅氧烷管控 ≤ 1000 mg/kg"),
        ("872-50-4", "N-甲基吡咯烷酮 (NMP)", 500.0, "OEKO-TEX Standard 100：聚氨酯涂层溶剂残余 NMP ≤ 500 mg/kg"),
        ("68-12-2", "N,N-二甲基甲酰胺 (DMF)", 500.0, "OEKO-TEX Standard 100：聚氨酯皮革涂层 DMF 残余 ≤ 500 mg/kg"),
        ("127-19-5", "N,N-二甲基乙酰胺 (DMAC)", 500.0, "OEKO-TEX Standard 100：溶剂残余 DMAC ≤ 500 mg/kg"),
        ("624-49-7", "富马酸二甲酯 (DMFu)", 0.1, "OEKO-TEX Standard 100：防霉剂 ≤ 0.1 mg/kg"),
    ]:
        rules.append(make_rule("GRP_OEKO_PAHS_PHENOLS", cas, name, lim, "ppm", f"≤ {lim:g} mg/kg（OEKO-TEX 2025–2026）", note, "LIMIT", "BLACKLIST", tags))

    # Carcinogenic arylamines
    for cas, name in CARCINOGENIC_PAA[:22]:
        rules.append(make_rule(
            "GRP_OEKO_AZO_AMINES", cas, name, 20.0, "ppm",
            "≤ 20 mg/kg（禁用偶氮染料裂解芳香胺上限）",
            "OEKO-TEX Standard 100：严格禁止裂解产生致癌芳香胺的偶氮染料与颜料（≤ 20 mg/kg）",
            "LIMIT", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "OEKO_TEX_STANDARD_100",
            "name_zh": "OEKO-TEX Standard 100 生态纺织品与皮革涂层标准 (2025/2026)",
            "name_en": "OEKO-TEX STANDARD 100 & LEATHER STANDARD (2025/2026 Edition)",
            "country_region": "全球/企业标准",
            "industry": "纺织与皮革,涂料与水性材料,胶粘剂与油墨",
            "version": "2025/2026 现行版（含 2025-04 BPA 降至 10 ppm & 2026-06 新增 BPS 与 PFOS 收严）",
            "profile": {
                "authority": "国际环保纺织和皮革协会（OEKO-TEX Association）",
                "status": "现行全球权威生态认证标准（皮革水性聚氨酯 PUD / 纺织印花油墨高频必检）",
                "effective_date": "2026-06-01（年度最新修订生效）",
                "source_ref": "OEKO-TEX Standard 100、皮革生态标准及 Eco Passport (2025–2026 更新版)",
                "applicable_scenarios": "出口欧美纺织涂层、合成革/天然革水性聚氨酯（PUD）、印花浆料、水性油墨及婴幼儿/贴肤纺织品助剂。",
                "controlled_objects": "PFAS（总氟 ≤ 100 ppm，PFOS ≤ 0.025 ppm）、双酚 A（≤ 10 ppm）与双酚 S、游离甲醛、可萃取重金属、有机锡、邻苯、APEO、NMP/DMF/DMAC 溶剂残余、PAHs、致癌芳胺及 2025–2026 新增 SVHC。",
                "core_requirements": "按接触程度分 Class I（婴幼儿）至 Class IV（装饰材料），表内默认采用最严 Class I/贴肤基准；婴幼儿与黏膜接触类严禁使用生物活性抗菌剂。",
                "exemption_rules": "总氟超 100 mg/kg 若经证实完全来源于非 PFAS 氟化染料可申请证书备注豁免。",
                "calculation_method": "重金属按模拟人工汗液可萃取量测定，有机污染物按溶剂萃取定量（mg/kg）。",
            },
            "source_documents": [{
                "doc_id": "oeko_tex_100_authoritative",
                "title": "OEKO-TEX Standard 100（2025–2026 最新版：总氟 100 ppm / BPA 10 ppm / BPS）权威源文件",
                "doc_type": "TEST_STANDARD",
                "language": "zh-CN / en",
                "official_ref": "OEKO-TEX STANDARD 100 & LEATHER STANDARD (2025-04 & 2026-06 Updates)",
                "source_url": "https://www.oeko-tex.com/en/our-standards/oeko-tex-standard-100",
                "source_path": "schemas/sources/oeko_tex_standard_100.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准完整对齐 **OEKO-TEX Standard 100 / Leather Standard（2025–2026 最新版）**，重点更新："
        "2025年4月将 **双酚 A（BPA）限值由 100 mg/kg 大幅收严至 10 mg/kg**、2026年6月新增 **双酚 S（BPS）** 与 **PFOS 收严**、"
        "全面执行 **总氟 ≤ 100 mg/kg**、纳入 **DBDPE 与 L4 硅氧烷**，并覆盖水性聚氨酯与印花油墨重点关注的 DMF/DMAC/NMP 残余（≤ 500 ppm）、有机锡、APEO 与致癌芳胺。"
    )
    write_pack_and_source("oeko_tex_standard_100.json", "oeko_tex_standard_100.md", pack, intro)


# ---------------------------------------------------------------------------
# 7. CN_NEW_POLLUTANTS (中国重点管控新污染物清单 14大类 + 2025-2026)
# ---------------------------------------------------------------------------
def build_cn_new_pollutants():
    groups = [
        {"code": "GRP_CNNP_PFAS_POPS", "name_zh": "第 1–3 类：全氟类 POPs（PFOS / PFOA / PFHxS 及相关化合物）", "name_en": "PFOS, PFOA & PFHxS POPs", "kind": "GROUP"},
        {"code": "GRP_CNNP_HALOGEN_POPS", "name_zh": "第 4–9 类：短链氯化石蜡、十溴二苯醚、得克隆、六氯丁二烯、五氯苯酚与三氯杀螨醇", "name_en": "Halogenated POPs (SCCPs, DecaBDE, Dechlorane Plus)", "kind": "GROUP"},
        {"code": "GRP_CNNP_CHLOROMETHANES", "name_zh": "第 10–11 类：二氯甲烷与三氯甲烷", "name_en": "Dichloromethane & Chloroform", "kind": "GROUP"},
        {"code": "GRP_CNNP_EDC_NP_BPA", "name_zh": "第 12 类及 2025–2026 补充：壬基酚（NP）与地方增补双酚 A", "name_en": "Endocrine Disruptors (Nonylphenol & BPA)", "kind": "GROUP"},
        {"code": "GRP_CNNP_LEGACY_POPS", "name_zh": "第 14 类：已淘汰类持久性有机污染物（HBCDD / PCB / 六氯苯等）", "name_en": "Eliminated Legacy POPs", "kind": "GROUP"},
    ]
    tags = ["sector:coating_ink", "sector:adhesive", "sector:polymer"]
    rules: list[dict] = []

    for cas, name in PFAS_CORE[:14]:
        rules.append(make_rule(
            "GRP_CNNP_PFAS_POPS", cas, name, 0.0, "ppm",
            "禁止生产与加工使用（仅限国家清单列明特定豁免）",
            "中国《重点管控新污染物清单（2023年版）》第1–3类及《优先控制化学品名录（第三批）》：PFOS/PFOA/PFHxS 及扩展 PFAS 实施源头禁限与进出口严格管控",
            "BAN", "BLACKLIST", tags,
        ))

    for cas, name, lim, note in [
        ("85535-84-8", "短链氯化石蜡 (SCCPs)", 0.0, "第4类重点管控新污染物：禁止生产与加工使用，重点替代塑料/橡胶/涂料增塑阻燃用途"),
        ("1163-19-5", "十溴二苯醚 (DecaBDE)", 0.0, "第5类重点管控新污染物：除特定豁免外禁止生产、加工使用与进出口"),
        ("87-68-3", "六氯丁二烯 (HCBD)", 0.0, "第6类重点管控新污染物：全面禁止生产、加工使用与进出口"),
        ("87-86-5", "五氯苯酚 (PCP)", 0.0, "第7类重点管控新污染物：全面禁止生产、加工使用与进出口"),
        ("131-52-2", "五氯苯酚钠", 0.0, "第7类五氯苯酚盐类：全面禁止生产与使用"),
        ("115-32-2", "三氯杀螨醇", 0.0, "第8类重点管控新污染物：全面禁止生产与使用"),
        ("13560-89-9", "得克隆 (Dechlorane Plus)", 0.0, "第9类重点管控新污染物：禁止生产、加工使用与进出口（特定豁免除外）"),
        ("135821-03-3", "顺式得克隆 (syn-Dechlorane Plus)", 0.0, "第9类得克隆顺式异构体：禁止生产、加工使用与进出口"),
        ("135821-74-8", "反式得克隆 (anti-Dechlorane Plus)", 0.0, "第9类得克隆反式异构体：禁止生产、加工使用与进出口"),
    ]:
        rules.append(make_rule("GRP_CNNP_HALOGEN_POPS", cas, name, lim, "ppm", "禁止生产与使用 (0 ppm)", note, "BAN", "BLACKLIST", tags))

    for cas, name, lim, note in [
        ("75-09-2", "二氯甲烷", 1000.0, "第10类重点管控新污染物：列入强制排放与消费品/脱漆剂限制管控，推行无氯替代"),
        ("67-66-3", "三氯甲烷 (氯仿)", 1000.0, "第11类重点管控新污染物：实施强制污染排放监控与源头减排替代"),
    ]:
        rules.append(make_rule("GRP_CNNP_CHLOROMETHANES", cas, name, lim, "ppm", f"≤ {lim:g} ppm（重点管控源头减排）", note, "LIMIT", "BLACKLIST", tags))

    for cas, name, lim, note in [
        ("25154-52-3", "壬基酚 (NP)", 0.0, "第12类重点管控新污染物：禁止使用壬基酚作为助剂生产农药乳化剂，并严格限制用于化妆品与消费品"),
        ("84852-15-3", "支链 4-壬基酚", 0.0, "第12类壬基酚异构体：严禁违规添加"),
        ("104-40-5", "4-正壬基酚", 0.0, "第12类壬基酚异构体：严禁违规添加"),
        ("80-05-7", "双酚 A (BPA)", 1000.0, "2025–2026 山东/江苏等省《重点管控新污染物补充清单》及国家第三批优先控制化学品重点纳管内分泌干扰物"),
    ]:
        rules.append(make_rule(
            "GRP_CNNP_EDC_NP_BPA", cas, name, lim, "ppm",
            "禁止用于限制领域 (0 ppm)" if lim == 0.0 else "≤ 1000 ppm（2025–2026 重点管控）",
            note, "BAN" if lim == 0.0 else "LIMIT", "BLACKLIST", tags,
        ))

    for cas, name in [
        ("25637-99-4", "六溴环十二烷 (HBCDD)"),
        ("1336-36-3", "多氯联苯 (PCBs)"),
        ("118-74-1", "六氯苯 (HCB)"),
        ("58-89-9", "林丹"),
        ("115-29-7", "硫丹"),
        ("32534-81-9", "五溴二苯醚"),
        ("32536-52-0", "八溴二苯醚"),
        ("608-93-5", "五氯苯"),
        ("36355-01-8", "六溴联苯"),
        ("2385-85-5", "灭蚁灵"),
    ]:
        rules.append(make_rule(
            "GRP_CNNP_LEGACY_POPS", cas, name, 0.0, "ppm",
            "已淘汰 POPs 全面禁止 (0 ppm)",
            "第14类已淘汰持久性有机污染物：国内全面禁止生产、使用与进出口",
            "BAN", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "CN_NEW_POLLUTANTS",
            "name_zh": "中国《重点管控新污染物清单》及优先控制化学品动态汇编",
            "name_en": "China Key Controlled New Pollutants List (14 Categories + 2025-2026 Updates)",
            "country_region": "中国",
            "industry": "全行业通用,涂料与水性材料,高分子与塑胶",
            "version": "生态环境部 2023 版 14 大类 + 2025–2026 地方补充清单与第三批优先控制名录",
            "profile": {
                "authority": "中华人民共和国生态环境部等六部委",
                "status": "强制施行（国内化工/涂料/塑料生产、使用与进出口环保合规红线）",
                "effective_date": "2023-03-01（2025–2026 持续发布地方补充与第三批优先控制名录）",
                "source_ref": "生态环境部令第28号《重点管控新污染物清单（2023年版）》；2025–2026 地方补充清单及《优先控制化学品名录（第三批）》",
                "applicable_scenarios": "中国境内化工原料生产、水性涂料/树脂/胶粘剂配制、工业排污许可及海关化学品进出口合规核查。",
                "controlled_objects": "PFOS/PFOA/PFHxS 全氟类、SCCP、十溴二苯醚、得克隆、六氯丁二烯、五氯苯酚、二氯甲烷、三氯甲烷、壬基酚、已淘汰 POPs 及 2025–2026 增补双酚 A。",
                "core_requirements": "对 14 大类新污染物实施“一品一策”源头禁限、清洁生产替代与危废环境监管。",
                "exemption_rules": "仅极少数国家清单明确列明的特定工业豁免用途（如半导体光刻胶 PFOA）允许在期限内使用。",
                "calculation_method": "禁限类物质按不得故意添加/禁止生产使用判定；过程减排类按配方浓度与排放标准核查。",
            },
            "source_documents": [{
                "doc_id": "cn_new_pollutants_authoritative",
                "title": "中国《重点管控新污染物清单（14大类）》及 2025–2026 动态补充权威源文件",
                "doc_type": "OFFICIAL_TEXT",
                "language": "zh-CN",
                "official_ref": "生态环境部令第28号（2023年版）；2025–2026 优先控制化学品第三批",
                "source_url": "https://www.mee.gov.cn/",
                "source_path": "schemas/sources/cn_new_pollutants.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准基于生态环境部等六部门令第 28 号 **《重点管控新污染物清单（2023年版）》14 大类**，"
        "并同步吸纳 **2025–2026 年山东/江苏等化工大省地方补充清单（新增双酚 A）** 与 **《优先控制化学品名录（第三批）》** 扩展 PFAS 要求。"
    )
    write_pack_and_source("cn_new_pollutants.json", "cn_new_pollutants.md", pack, intro)


# ---------------------------------------------------------------------------
# 8. JP_CSCL_KR_KREACH (Japan CSCL Class I 2025/2026 & Korea K-REACH/CCA)
# ---------------------------------------------------------------------------
def build_jp_cscl_kr_kreach():
    groups = [
        {"code": "GRP_JP_CSCL_2025_NEW", "name_zh": "日本 CSCL 第一类（2025-02 新增 UV-328 与得克隆，2025-06 禁止含该物质产品进口）", "name_en": "Japan CSCL Class I (Feb/Jun 2025 Additions)", "kind": "GROUP"},
        {"code": "GRP_JP_CSCL_2026_PFAS", "name_zh": "日本 CSCL 第一类（2026-06 全面生效 PFHxS 相关物质 + PFOA/PFOS）", "name_en": "Japan CSCL Class I PFAS (incl. Jun 2026 PFHxS)", "kind": "GROUP"},
        {"code": "GRP_JP_CSCL_CLASSIC", "name_zh": "日本 CSCL 传统第一类特定化学物质（禁止制造、进口与使用）", "name_en": "Japan CSCL Classic Class I Substances", "kind": "GROUP"},
        {"code": "GRP_KR_KREACH_CCA", "name_zh": "韩国 K-REACH 与化学品管理法限制禁用物质（2025–2026 修订及 2026-07 MSDS 新规）", "name_en": "South Korea K-REACH & CCA Restricted/Prohibited", "kind": "GROUP"},
    ]
    tags = ["sector:coating_ink", "sector:adhesive", "sector:electronics", "sector:polymer"]
    rules: list[dict] = []

    # Japan 2025 additions
    for cas, name, note in [
        ("25973-55-1", "紫外线吸收剂 UV-328", "日本 CSCL 第一类特定化学物质（2025-02-18 生效，2025-06-18 起禁止含 UV-328 涂料、清漆、密封胶与塑料制品进口）"),
        ("13560-89-9", "得克隆 (Dechlorane Plus)", "日本 CSCL 第一类特定化学物质（2025-02-18 生效，2025-06-18 起禁止含得克隆电子件、阻燃树脂、胶粘剂与胶带进口）"),
        ("135821-03-3", "顺式得克隆", "日本 CSCL 第一类特定化学物质（2025-02-18 生效）"),
        ("135821-74-8", "反式得克隆", "日本 CSCL 第一类特定化学物质（2025-02-18 生效）"),
        ("72-43-5", "甲氧氯 (Methoxychlor)", "日本 CSCL 第一类特定化学物质（2025-02-18 生效）"),
    ]:
        rules.append(make_rule("GRP_JP_CSCL_2025_NEW", cas, name, 0.0, "ppm", "日本 CSCL 第一类禁止制造与进口 (0 ppm)", note, "BAN", "BLACKLIST", tags))

    # Japan 2026 PFHxS-related + PFOA/PFOS
    for cas, name in PFAS_CORE[:18]:
        rules.append(make_rule(
            "GRP_JP_CSCL_2026_PFAS", cas, name, 0.0, "ppm",
            "日本 CSCL 第一类禁止制造、使用与成品进口 (0 ppm)",
            "日本 CSCL 第一类（含 2026-06-17 正式生效的 117 项 PFHxS 相关物质及 PFOA/PFOS 全面禁令）",
            "BAN", "BLACKLIST", tags,
        ))

    # Japan classic Class I
    for cas, name in [
        ("1336-36-3", "多氯联苯 (PCBs)"),
        ("118-74-1", "六氯苯 (HCB)"),
        ("87-68-3", "六氯丁二烯 (HCBD)"),
        ("87-86-5", "五氯苯酚 (PCP)"),
        ("25637-99-4", "六溴环十二烷 (HBCDD)"),
        ("85535-84-8", "短链氯化石蜡 (SCCPs)"),
        ("1163-19-5", "十溴二苯醚 (DecaBDE)"),
        ("32534-81-9", "五溴二苯醚"),
        ("32536-52-0", "八溴二苯醚"),
        ("56-35-9", "双(三丁基锡)氧化物 (TBTO)"),
        ("3846-71-7", "酚类紫外吸收剂 UV-320"),
        ("608-93-5", "五氯苯"),
        ("115-32-2", "三氯杀螨醇"),
    ]:
        rules.append(make_rule(
            "GRP_JP_CSCL_CLASSIC", cas, name, 0.0, "ppm",
            "日本 CSCL 第一类全面禁止 (0 ppm)",
            "日本《化审法》（CSCL）第一类特定化学物质：严禁制造、进口、使用及指定含该物质制品进口",
            "BAN", "BLACKLIST", tags,
        ))

    # Korea K-REACH & CCA Restricted / Prohibited Substances (2025-2026)
    for cas, name, lim, note in [
        ("7439-92-1", "铅及其化合物（韩国涂料限值）", 90.0, "韩国 K-REACH 限制物质：建筑/儿童用涂料铅含量 ≤ 90 ppm（0.009%）；一般涂料亦严控"),
        ("7440-43-9", "镉及其化合物", 100.0, "韩国 K-REACH 限制物质：塑料/涂料/金属涂层严控（≤ 100 ppm）"),
        ("18540-29-9", "六价铬化合物", 1000.0, "韩国 K-REACH 限制物质：防腐与表面处理严控六价铬"),
        ("7439-97-6", "汞及其化合物", 0.0, "韩国 K-REACH 限制/禁用物质：禁止用于涂料、电池与消费品"),
        ("1461-22-9", "三丁基锡化合物 (TBT)", 0.0, "韩国 K-REACH 限制物质：禁止用于防污漆与木器防腐剂"),
        ("50-00-0", "甲醛", 1000.0, "韩国 K-REACH 限制物质：家具/人造板涂料与胶粘剂严控（≥ 0.1% 触发限用与 2026-07 新版韩文 MSDS 第15节强制披露）"),
        ("75-09-2", "二氯甲烷", 1000.0, "韩国 K-REACH 限制物质：严禁用于家用脱漆剂（≥ 0.1%）"),
        ("872-50-4", "N-甲基吡咯烷酮 (NMP)", 3000.0, "韩国化学品管理法慢性人体有害物质（2025-08 新分类）：涂料/树脂溶剂须满足 2026-07 MSDS 危害披露与管控"),
        ("68-12-2", "N,N-二甲基甲酰胺 (DMF)", 3000.0, "韩国化学品管理法慢性人体有害物质：聚氨酯涂料与合成革重点管控"),
        ("25154-52-3", "壬基酚 (NP)", 1000.0, "韩国 K-REACH 限制物质：清洗剂与工业/水性涂料助剂限制 ≥ 0.1%"),
        ("9016-45-9", "壬基酚聚氧乙烯醚 (NPEO)", 1000.0, "韩国 K-REACH 限制物质：纺织与涂料助剂限制 ≥ 0.1%"),
        ("117-81-7", "邻苯二甲酸二(2-乙基己基)酯 (DEHP)", 1000.0, "韩国 K-REACH 限制物质：儿童用品与消费品涂层 ≤ 1000 ppm"),
        ("84-74-2", "邻苯二甲酸二丁酯 (DBP)", 1000.0, "韩国 K-REACH 限制物质：≤ 1000 ppm"),
        ("85-68-7", "邻苯二甲酸丁苄酯 (BBP)", 1000.0, "韩国 K-REACH 限制物质：≤ 1000 ppm"),
        ("71-43-2", "苯", 1000.0, "韩国 K-REACH 限制物质：溶剂与涂料中苯含量限制 ≥ 0.1%"),
    ]:
        rules.append(make_rule(
            "GRP_KR_KREACH_CCA", cas, name, lim, "ppm",
            "韩国 K-REACH 禁用 (0 ppm)" if lim == 0.0 else f"≤ {lim:g} ppm（韩国 K-REACH / CCA）",
            note, "BAN" if lim == 0.0 else "LIMIT", "BLACKLIST", tags,
        ))

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "JP_CSCL_KR_KREACH",
            "name_zh": "日本化审法 (CSCL 第一类) 与韩国 K-REACH / CCA 限制禁用法规",
            "name_en": "Japan CSCL Class I Specified Chemical Substances (2025/2026) & Korea K-REACH/CCA",
            "country_region": "日韩/亚太",
            "industry": "涂料与水性材料,胶粘剂与油墨,电子电器,高分子与塑胶",
            "version": "日本 CSCL（含 2025-02 UV-328/得克隆 & 2026-06 PFHxS）+ 韩国 K-REACH/CCA（2025–2026 新分类）",
            "profile": {
                "authority": "日本经济产业省/环境省/厚劳省 & 韩国环境部（ME）",
                "status": "强制生效（出口日本与韩国涂料、树脂、电子件及化学品必检）",
                "effective_date": "2026-06-17（日本 117 项 PFHxS 全面禁令）；2026-07-01（韩国新版 MSDS 截止）",
                "source_ref": "日本化审法第一类内阁令（2024年12月与2026年4月）；韩国 K-REACH 与化学品管理法（2025年8月修订）",
                "applicable_scenarios": "出口日本与韩国的水性涂料、清漆、密封胶、阻燃树脂、电子元器件及工业化学品配方筛查。",
                "controlled_objects": "日本 CSCL 第一类（UV-328、得克隆、甲氧氯、117 项 PFHxS 相关物质、PFOA/PFOS 及传统 POPs）与韩国 K-REACH 及化学品管理法限制禁用物质（铅、镉、汞、六价铬、TBT、NMP/DMF、APEO、邻苯）。",
                "core_requirements": "日本 CSCL 第一类严禁制造、使用及指定含该物质制品进口；韩国自 2025年8月拆分急/慢性及生态有害分类并于 2026年7月1日强制新版韩文 MSDS 合规。",
                "exemption_rules": "仅限日本内阁令或韩国环境部特别批准的极少数科研/特定豁免用途。",
                "calculation_method": "日本 CSCL 第一类按不得故意添加/禁止进口判定；韩国 K-REACH 限制物质按质量百分比阈值判定。",
            },
            "source_documents": [{
                "doc_id": "jp_cscl_kr_kreach_authoritative",
                "title": "日本化审法 CSCL 第一类（2025–2026）与韩国 K-REACH / CCA 权威源文件",
                "doc_type": "OFFICIAL_TEXT",
                "language": "zh-CN / en",
                "official_ref": "Japan CSCL Class I (2025-02 / 2026-06); Korea K-REACH & CCA (2025-08 / 2026-07)",
                "source_url": "https://www.meti.go.jp/policy/chemical_management/english/cscl/",
                "source_path": "schemas/sources/jp_cscl_kr_kreach.md",
                "content_markdown": "placeholder",
            }],
        },
        "groups": groups,
        "rules": rules,
    }
    intro = (
        "本标准整合东亚两大核心出口市场最新强制化学品法规：\n"
        "1. **日本《化审法》（CSCL）第一类特定化学物质**：完整纳入 **2025年2月18日生效（6月18日禁止成品进口）的 UV-328、得克隆与甲氧氯**，"
        "以及 **2026年6月17日全面生效的 117 项 PFHxS 相关物质**、PFOA/PFOS 及传统 POPs。\n"
        "2. **韩国 K-REACH 与《化学品管理法》（CCA）**：同步 2025年8月有害物质三分法改革与 **2026年7月1日韩文 MSDS 强制更新节点**。"
    )
    write_pack_and_source("jp_cscl_kr_kreach.json", "jp_cscl_kr_kreach.md", pack, intro)


def main():
    zh_map = load_iecsc_zh_map()
    print(f"Loaded {len(zh_map)} IECSC names. Building 8 global 2025-2026 regulation packs...")
    build_gadsl(zh_map)
    build_sony_ss00259(zh_map)
    build_eu_ppwr_packaging()
    build_cn_gb4806_10_fcm()
    build_us_cpsia_astm_f963()
    build_oeko_tex_100()
    build_cn_new_pollutants()
    build_jp_cscl_kr_kreach()


if __name__ == "__main__":
    main()
