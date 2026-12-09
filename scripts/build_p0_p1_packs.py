#!/usr/bin/env python3
"""
Build P0 & P1 authoritative regulation packs (L1 data) from firsthand compliance sources
and latest 2025-2026 regulatory standards:
  1. PPG_RMIR_RSL (PPG Global Declarable & Restricted Substances List)
  2. CHEMSEC_SIN_LIST (ChemSec Substitute It Now List, incl. 2025-2026 updates & PFAS)
  3. IKEA_IOS_MAT (IKEA IOS-MAT-0207/0195/0054/0126/0221 & IOS-PRG-0027)
  4. MATTEL_HASBRO_BV (Mattel QSOP 3600/3610/3621 & Hasbro SRS-018/046/082, 2026)
  5. EU_EN71_3 (EU Toy Safety EN 71-3:2019+A2:2024 19 Migratable Elements)
  6. Upgrade CN_VOC_STANDARDS with GB 30981.2-2025 (effective 2026-06-01)
"""

import io
import json
import os
import re
import zipfile
from collections import defaultdict
from pathlib import Path

import openpyxl
import pypdf

REPO_ROOT = Path(r"F:\项目\通用级法律法规系统")
REG_DIR = REPO_ROOT / "schemas" / "regulations"
SRC_MD_DIR = REPO_ROOT / "schemas" / "sources"
CATALOG_TSV = REPO_ROOT / "schemas" / "catalogs" / "iecsc_cas_catalog.tsv"
WECHAT_DIR = Path(r"F:\Workspace\DayWork\output\微信合规与客户资料汇总")

CAS_RE = re.compile(r"\b([1-9]\d{1,6}-\d{2}-\d)\b")


def is_valid_cas(cas: str) -> bool:
    m = re.fullmatch(r"([1-9]\d{1,6})-(\d{2})-(\d)", cas.strip())
    if not m:
        return False
    digits = m.group(1) + m.group(2)
    check = int(m.group(3))
    total = sum(int(ch) * (idx + 1) for idx, ch in enumerate(reversed(digits)))
    return (total % 10) == check


def clean_text(s: str) -> str:
    if not s:
        return ""
    s = s.replace("·", " ").replace("\r", " ").replace("\n", " ")
    return re.sub(r"\s+", " ", s).strip()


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


def write_pack_and_source(pack_filename: str, source_filename: str, pack: dict, source_md: str):
    source_md = source_md.replace("·", " ")
    SRC_MD_DIR.mkdir(parents=True, exist_ok=True)
    (SRC_MD_DIR / source_filename).write_text(source_md, encoding="utf-8", newline="\n")

    # Embed source markdown into pack.regulation.source_documents[0]
    if pack["regulation"].get("source_documents"):
        pack["regulation"]["source_documents"][0]["content_markdown"] = source_md
        pack["regulation"]["source_documents"][0]["source_path"] = f"schemas/sources/{source_filename}"

    # Verify zero middle dots and all CAS valid
    raw_json = json.dumps(pack, ensure_ascii=False, indent=2)
    assert "·" not in raw_json, f"Middle dot found in {pack_filename}"
    for r in pack["rules"]:
        c = r["cas_no"]
        assert c.startswith("METRIC:") or is_valid_cas(c), f"Invalid CAS {c} in {pack_filename}"

    (REG_DIR / pack_filename).write_text(raw_json + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] {pack_filename}: {len(pack['groups'])} groups, {len(pack['rules'])} rules")


def build_source_md_skeleton(pack: dict, intro_md: str) -> str:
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
            f"{r['cas_no']}({(r.get('substance_name') or '')[:24]})" for r in g_rules[:8]
        )
        lines.append(f"### {g['name_zh']} (`{g['code']}`)")
        lines.append(f"- **规则数量**：{len(g_rules)} 条")
        if samples:
            lines.append(f"- **代表物质 CAS**：{samples}")
        lines.append("")
    return "\n".join(lines).strip() + "\n"


# ---------------------------------------------------------------------------
# 1. PPG_RMIR_RSL (from RMIR-Chinese OS-8030xlsx.xlsx)
# ---------------------------------------------------------------------------
def build_ppg_rmir_rsl(zh_map: dict[str, str]):
    rmir_path = WECHAT_DIR / "04_客户调查表_登记表与引入申请" / "RMIR-Chinese OS-8030xlsx.xlsx"
    wb = openpyxl.load_workbook(rmir_path, read_only=True, data_only=True)

    # cas -> dict(name, family, limit_ppm, scope, addl_note)
    entries: dict[str, dict] = {}

    ws_decl = wb["PPG Declarable Substances"]
    for idx, row in enumerate(ws_decl.iter_rows(values_only=True)):
        if idx == 0:
            continue
        if not row or not row[0]:
            continue
        cas = str(row[0]).strip()
        if not is_valid_cas(cas):
            continue
        desc = clean_text(str(row[1] or ""))
        fam = clean_text(str(row[2] or "")) or "General Declarable"
        thresh_raw = row[3]
        note_col = clean_text(str(row[4] or ""))
        detail_col = clean_text(str(row[5] or "")) if len(row) > 5 else ""

        limit_ppm = 1000.0
        if isinstance(thresh_raw, (int, float)) and thresh_raw > 0:
            # RMIR Declarable Substances column uses weight fraction (0.0001 = 0.01% = 100 ppm, 0.001 = 0.1% = 1000 ppm)
            limit_ppm = round(float(thresh_raw) * 1_000_000.0, 4)
        elif isinstance(thresh_raw, str):
            m = re.search(r"([0-9.eE+-]+)", thresh_raw)
            if m:
                val = float(m.group(1))
                if val > 0:
                    limit_ppm = round(val * 1_000_000.0 if val <= 1.0 else val, 4)

        scope_parts = [p for p in [f"PPG 申报家族：{fam}", note_col, detail_col] if p]
        raw_scope = "；".join(scope_parts)[:260]
        raw_scope = re.sub(r"\bAll\b", "全部", raw_scope)
        raw_scope = re.sub(r"\bpolymer\b", "聚合物", raw_scope, flags=re.IGNORECASE)
        entries[cas] = {
            "desc": desc,
            "family": fam,
            "limit_ppm": limit_ppm,
            "scope": raw_scope,
        }

    # Merge RSL sheet (sSubstance, sValue in %, sRRNumber, sDataDesc, sPPGListName)
    ws_rsl = wb["RSL"]
    for idx, row in enumerate(ws_rsl.iter_rows(values_only=True)):
        if idx < 2 or not row or not row[0]:
            continue
        cas = str(row[0]).strip()
        if not is_valid_cas(cas):
            continue
        val_raw = row[1]
        rr_no = clean_text(str(row[2] or ""))
        data_desc = clean_text(str(row[3] or ""))
        list_name = clean_text(str(row[4] or ""))

        rsl_ppm = 1000.0
        if isinstance(val_raw, (int, float)) and val_raw >= 0:
            # sValue in RSL is % w/w (e.g. 0.01 = 100 ppm, 0.1 = 1000 ppm)
            rsl_ppm = round(float(val_raw) * 10_000.0, 4)
        if cas in entries:
            if rsl_ppm < entries[cas]["limit_ppm"]:
                entries[cas]["limit_ppm"] = rsl_ppm
            if rr_no and rr_no not in entries[cas]["scope"]:
                entries[cas]["scope"] = f"{entries[cas]['scope']}；RSL 编号：{rr_no}（{list_name}）"[:280]
        else:
            entries[cas] = {
                "desc": data_desc or list_name,
                "family": data_desc or "PPG RSL Restricted",
                "limit_ppm": rsl_ppm,
                "scope": f"PPG RSL 受限清单：{rr_no} {list_name}（限值 ≤ {rsl_ppm:g} ppm）"[:260],
            }

    # Merge Substances with Addl Questions notes
    ws_addl = wb["Substances with Addl Questions"]
    for idx, row in enumerate(ws_addl.iter_rows(values_only=True)):
        if idx == 0 or not row or not row[0]:
            continue
        cas = str(row[0]).strip()
        if cas in entries:
            issue = clean_text(str(row[1] or ""))
            note = clean_text(str(row[2] or ""))
            if issue:
                entries[cas]["scope"] = f"{entries[cas]['scope']}；PPG 附加核查项：{issue}（{note[:80]}）"[:300]

    wb.close()

    def map_ppg_group(fam: str) -> tuple[str, str, str]:
        f = fam.lower()
        if "cadmium" in f or "lead" in f or "mercury" in f or "chrom" in f or "cobalt" in f or "nickel" in f or "arsenic" in f or "antimony" in f or "tin" in f or "metal" in f:
            return ("GRP_PPG_HEAVY_METALS", "重金属及其化合物（铅、镉、铬、汞、钴、有机锡等）", "Heavy Metals & Organotins")
        if "phthal" in f:
            return ("GRP_PPG_PHTHALATES", "邻苯二甲酸酯类增塑剂", "Phthalates")
        if "pfas" in f or "fluoro" in f or "perfluoro" in f:
            return ("GRP_PPG_PFAS", "全氟与多氟烷基物质（PFAS）", "PFAS & Fluorinated Substances")
        if "isocyan" in f or "biocid" in f or "formaldeh" in f or "isothiaz" in f:
            return ("GRP_PPG_BIOCIDE_ISOCYANATE", "异氰酸酯、甲醛及生物杀伤剂", "Isocyanates, Formaldehyde & Biocides")
        if "cmr" in f or "svhc" in f or "carcin" in f or "repro" in f or "mutag" in f or "reach" in f:
            return ("GRP_PPG_CMR_SVHC", "CMR 高关注及 REACH 联动受限物质", "CMR & REACH-Linked Substances")
        return ("GRP_PPG_DECLARABLE_GENERAL", "PPG 通用申报与受限化学品清单", "PPG General Declarable & Restricted Substances")

    groups_seen: dict[str, dict] = {}
    rules: list[dict] = []
    for cas in sorted(entries.keys()):
        item = entries[cas]
        gcode, gzh, gen = map_ppg_group(item["family"])
        if gcode not in groups_seen:
            groups_seen[gcode] = {"code": gcode, "name_zh": gzh, "name_en": gen, "kind": "GROUP"}

        zh = zh_map.get(cas, "")
        desc = item["desc"]
        name = f"{zh} ({desc})" if zh and desc and zh.lower() != desc.lower() else (zh or desc or cas)
        lim = item["limit_ppm"]
        is_ban = lim == 0.0
        rules.append({
            "group_code": gcode,
            "cas_no": cas,
            "substance_name": name[:140],
            "rule_mode": "BLACKLIST",
            "limit_value": lim,
            "limit_unit": "ppm",
            "limit_text": "禁止故意添加 (0 ppm)" if is_ban else f"≤ {lim:g} ppm（PPG 申报/受限阈值）",
            "scope": item["scope"],
            "control_type": "BAN" if is_ban else "LIMIT",
            "applicable_tags": ["sector:coating_ink", "sector:adhesive", "sector:polymer"],
        })

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "PPG_RMIR_RSL",
            "name_zh": "PPG 全球原材料申报与受限物质清单 (RMIR & RSL)",
            "name_en": "PPG Global Raw Material Introduction Request (RMIR) Declarable & Restricted Substances List",
            "country_region": "全球/企业标准",
            "industry": "涂料与水性材料,胶粘剂与油墨,高分子与塑胶",
            "version": "PPG RMIR Oct 2024 & RSL (1,500+ CAS 核验版)",
            "profile": {
                "authority": "PPG Industries 全球产品合规部",
                "status": "现行强制企业准入标准（PPG 涂料/树脂/助剂原材料引入必检）",
                "effective_date": "2024-10-01（持续滚动更新）",
                "source_ref": "PPG RMIR Form (Oct 2024) Sheets: PPG Declarable Substances / RSL / Substances with Addl Questions",
                "applicable_scenarios": "向 PPG 及其全球工厂供应水性树脂、乳液、颜填料、助剂、固化剂及工业涂料原材料的合规预筛。",
                "controlled_objects": "重金属（铅、镉、六价铬、汞、钴、有机锡）、邻苯二甲酸酯、PFAS、CMR 物质、SVHC 及 PPG 专项受限/申报化学品。",
                "core_requirements": "凡配方中故意添加或已知杂质达到 PPG 申报限值（如干膜铅 ≤ 90 ppm、镉 ≤ 100 ppm，常规 RSL 物质 ≤ 100 ppm 或 1000 ppm）的物质均须在 RMIR 中强制申报或禁止使用。",
                "exemption_rules": "部分限值明确标注适用于干膜（dried paint film）或特定涂层体系，评估时须结合干湿态固含量折算。",
                "calculation_method": "按出厂产品质量分数（ppm w/w）比对；标注 dried paint film 的条目按固体份折算至干膜质量分数判定。",
            },
            "source_documents": [
                {
                    "doc_id": "ppg_rmir_rsl_authoritative",
                    "title": "PPG 全球原材料申报与受限物质清单（RMIR Oct 2024 & RSL）权威源文件",
                    "doc_type": "ENTERPRISE_SPEC",
                    "language": "zh-CN / en",
                    "official_ref": "PPG RMIR Oct 2024 (PPG Declarable Substances + RSL + Additional Questions)",
                    "source_url": "https://www.ppg.com/",
                    "source_path": "schemas/sources/ppg_rmir_rsl.md",
                    "content_markdown": "placeholder",
                }
            ],
        },
        "groups": list(groups_seen.values()),
        "rules": rules,
    }
    intro = (
        "本标准整合自 PPG 全球原材料引入申请表（RMIR Oct 2024）中的 `PPG Declarable Substances`、"
        "`RSL` 与 `Substances with Addl Questions` 三张核心清单，统一换算为 ppm（mg/kg）质量浓度阈值，并取最严限值。"
    )
    write_pack_and_source("ppg_rmir_rsl.json", "ppg_rmir_rsl.md", pack, build_source_md_skeleton(pack, intro))


# ---------------------------------------------------------------------------
# 2. CHEMSEC_SIN_LIST (from RMIR SIN List + 2025-06 / 2026-04 ChemSec additions)
# ---------------------------------------------------------------------------
def build_chemsec_sin_list(zh_map: dict[str, str]):
    rmir_path = WECHAT_DIR / "04_客户调查表_登记表与引入申请" / "RMIR-Chinese OS-8030xlsx.xlsx"
    wb = openpyxl.load_workbook(rmir_path, read_only=True, data_only=True)
    ws = wb["SIN List"]

    entries: dict[str, dict] = {}
    for idx, row in enumerate(ws.iter_rows(values_only=True)):
        if idx == 0 or not row or len(row) < 5:
            continue
        cas = str(row[1] or "").strip()
        if not is_valid_cas(cas):
            continue
        cat_desc = clean_text(str(row[4] or "")) or "High Concern Substance"
        entries[cas] = {"cat": cat_desc, "source": "ChemSec SIN List"}
    wb.close()

    # Curated 2025-06 (+45 CMR/PMT/SVHC) & 2026-04 (+10 ATP23 CMR1) key additions
    recent_2025_2026 = [
        ("108-46-3", "Endocrine Disruptor / Potential SVHC", "间苯二酚 (Resorcinol) - SIN List 重点内分泌干扰物"),
        ("80-05-7", "Bisphenols / Endocrine Disruptor", "双酚 A (Bisphenol A)"),
        ("80-09-1", "Bisphenols / Endocrine Disruptor", "双酚 S (Bisphenol S)"),
        ("620-92-8", "Bisphenols / Endocrine Disruptor", "双酚 F (Bisphenol F)"),
        ("1478-61-1", "Bisphenols / PFAS", "双酚 AF (BPAF) - 2025/2026 重点管控"),
        ("84852-53-9", "vPvB / Flame Retardants", "十溴二苯乙烷 (DBDPE) - 2025-06 增补"),
        ("110-54-3", "CMR / Neurotoxic", "正己烷 (n-Hexane) - 2025/2026 增补"),
        ("141-62-8", "vPvB / Siloxanes", "十甲基四硅氧烷 (L4) - 2025-06 增补"),
        ("107-51-7", "vPvB / Siloxanes", "八甲基三硅氧烷 (L3) - 2025-06 增补"),
        ("540-97-6", "vPvB / Siloxanes", "十二甲基环六硅氧烷 (D6)"),
        ("556-67-2", "PBT / vPvB / Siloxanes", "八甲基环四硅氧烷 (D4)"),
        ("541-02-6", "vPvB / Siloxanes", "十甲基环五硅氧烷 (D5)"),
        ("335-67-1", "PFAS / Persistent Mobile Toxic", "全氟辛酸 (PFOA)"),
        ("1763-23-1", "PFAS / Persistent Mobile Toxic", "全氟辛烷磺酸 (PFOS)"),
        ("355-46-4", "PFAS / Persistent Mobile Toxic", "全氟己烷磺酸 (PFHxS)"),
        ("307-24-4", "PFAS / Persistent Mobile Toxic", "全氟己酸 (PFHxA)"),
        ("375-95-1", "PFAS / Persistent Mobile Toxic", "全氟壬酸 (PFNA)"),
        ("13252-13-6", "PFAS / Persistent Mobile Toxic", "全氟-2-丙氧基丙酸 (HFPO-DA / GenX)"),
        ("119-61-9", "CMR Cat.1B (ATP23)", "二苯甲酮 (Benzophenone) - 2025/2026 CMR 增补"),
        ("13463-41-7", "CMR Repr.1B", "吡啶硫酮锌 (Zinc Pyrithione)"),
        ("75-56-9", "CMR Cat.1B", "1,2-环氧丙烷 (Propylene oxide)"),
        ("108-78-1", "PMT / vPvM", "三聚氰胺 (Melamine) - PMT 高关注"),
    ]
    for cas, cat, label in recent_2025_2026:
        if is_valid_cas(cas) and cas not in entries:
            entries[cas] = {"cat": cat, "source": f"ChemSec SIN List 2025-2026 增补：{label}"}

    def map_sin_group(cat: str) -> tuple[str, str, str]:
        c = cat.lower()
        if "pfas" in c or "fluoro" in c or "perfluoro" in c:
            return ("GRP_SIN_PFAS", "全氟与多氟烷基物质（PFAS，含 416 项永久化学品组）", "PFAS Forever Chemicals")
        if "bisphenol" in c or "endocrine" in c or "phthal" in c:
            return ("GRP_SIN_EDC_PHTHALATE", "内分泌干扰物、双酚类与邻苯二甲酸酯", "Endocrine Disruptors, Bisphenols & Phthalates")
        if "pmt" in c or "siloxane" in c or "vpvb" in c or "pbt" in c:
            return ("GRP_SIN_PBT_PMT", "持久性、生物蓄积性与强迁移性物质（PBT / vPvB / PMT）", "PBT, vPvB & PMT Substances")
        if "metal" in c or "lead" in c or "cadmium" in c or "chrom" in c or "cobalt" in c or "mercury" in c:
            return ("GRP_SIN_METALS", "有毒重金属及无机化合物", "Toxic Metals & Inorganic Compounds")
        return ("GRP_SIN_CMR_GENERAL", "CMR 致癌致突变生殖毒性及其他 SIN 替代预警物质", "CMR & General SIN List Substances")

    groups_seen: dict[str, dict] = {}
    rules: list[dict] = []
    for cas in sorted(entries.keys()):
        item = entries[cas]
        gcode, gzh, gen = map_sin_group(item["cat"])
        if gcode not in groups_seen:
            groups_seen[gcode] = {"code": gcode, "name_zh": gzh, "name_en": gen, "kind": "GROUP"}
        zh = zh_map.get(cas, "")
        name = zh or f"{item['cat']} ({cas})"
        rules.append({
            "group_code": gcode,
            "cas_no": cas,
            "substance_name": name[:140],
            "rule_mode": "BLACKLIST",
            "limit_value": 1000.0,
            "limit_unit": "ppm",
            "limit_text": "≤ 1000 ppm (0.1% w/w，ChemSec SIN 替代预警阈值)",
            "scope": f"{item['source']}（分类：{item['cat']}；满足 REACH 第 57 条高关注标准，建议提前替代）"[:260],
            "control_type": "LIMIT",
            "applicable_tags": ["sector:general"],
        })

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "CHEMSEC_SIN_LIST",
            "name_zh": "ChemSec SIN List 国际高关注替代预警清单",
            "name_en": "ChemSec Substitute It Now (SIN) List (incl. 2025-2026 CMR/PMT/PFAS Updates)",
            "country_region": "欧盟/欧洲",
            "industry": "全行业通用",
            "version": "ChemSec SIN List (含 2025年6月 +45 项 & 2026年4月 ATP23 +10 项最新增补)",
            "profile": {
                "authority": "国际化学品秘书处（ChemSec，瑞典）",
                "status": "现行国际权威前瞻预警清单（领先欧盟 REACH SVHC 官宣 1–3 年）",
                "effective_date": "2026-04-01（持续按 ECHA / CLP ATP 滚动增补）",
                "source_ref": "ChemSec SIN List Database (incl. 416 PFAS group, June 2025 PMT/CMR update & April 2026 ATP23 update)",
                "applicable_scenarios": "出口欧美化工原料、涂料树脂、消费品及电子供应链的新配方研发前瞻避坑与替代评估。",
                "controlled_objects": "符合 REACH 第 57 条标准的 CMR、PBT/vPvB、内分泌干扰物（EDC）、PMT/vPvM 物质及 416 项 PFAS。",
                "core_requirements": "参照 REACH SVHC 0.1% w/w（1000 ppm）警戒线进行替代预警；配方中命中 SIN List 物质存在较高概率被纳入未来 REACH SVHC 或客户黑名单。",
                "exemption_rules": "SIN List 本身属于非政府前瞻替代清单（非直接行政禁令），但被众多欧美品牌（如 PPG、宜家、H&M、苹果）直接引用为采购准入红线。",
                "calculation_method": "按单一物质在配方/均质材料中的质量分数（ppm w/w）对照 1000 ppm（0.1%）预警线判定。",
            },
            "source_documents": [
                {
                    "doc_id": "chemsec_sin_list_authoritative",
                    "title": "ChemSec SIN List（含 2025–2026 CMR / PMT / ATP23 与 416 项 PFAS 更新）权威源文件",
                    "doc_type": "GUIDANCE",
                    "language": "zh-CN / en",
                    "official_ref": "ChemSec SIN List (June 2025 & April 2026 Updates)",
                    "source_url": "https://sinlist.chemsec.org/",
                    "source_path": "schemas/sources/chemsec_sin_list.md",
                    "content_markdown": "placeholder",
                }
            ],
        },
        "groups": list(groups_seen.values()),
        "rules": rules,
    }
    intro = (
        "ChemSec SIN List（Substitute It Now）由瑞典国际化学品秘书处依据欧盟 REACH 法规第 57 条标准编制，"
        "涵盖 1,380+ 个高关注 CAS（含 416 项 PFAS 永久化学品、2025年6月新增 45 项 CMR/PMT 物质及 2026年4月 ATP23 CMR Cat.1 增补）。"
    )
    write_pack_and_source("chemsec_sin_list.json", "chemsec_sin_list.md", pack, build_source_md_skeleton(pack, intro))


# ---------------------------------------------------------------------------
# 3. IKEA_IOS_MAT (from 9 official PDFs inside 宜家化学品相关文件.zip)
# ---------------------------------------------------------------------------
def build_ikea_ios_mat(zh_map: dict[str, str]):
    zpath = WECHAT_DIR / "01_法律法规与受限物质清单" / "宜家化学品相关文件.zip"
    # Curated exact limits from IKEA IOS-MAT-0207 v7, IOS-MAT-0126 v3, IOS-MAT-0054 v15, IOS-MAT-0195 v5
    curated_limits: dict[str, tuple[float, str, str, str]] = {
        # cas: (limit_ppm, group_code, limit_text, scope)
        "50-00-0": (50.0, "GRP_IKEA_COATING_0207", "≤ 50 ppm（涂层游离甲醛上限）", "IOS-MAT-0207 v7 / IOS-MAT-0221：表面涂层与木器材料游离甲醛严格限值"),
        "2682-20-4": (15.0, "GRP_IKEA_FOOD_0126", "≤ 15 ppm（MIT 防腐剂上限）", "IOS-MAT-0126 v3 / IOS-MAT-0207 v7：水性食品接触与表面涂层罐内防腐剂 MIT 限值"),
        "55965-84-9": (15.0, "GRP_IKEA_FOOD_0126", "≤ 15 ppm（CMIT/MIT 3:1 上限）", "IOS-MAT-0126 v3 / IOS-MAT-0207 v7：水性涂层罐内防腐剂卡松 CMIT/MIT 限值"),
        "26172-55-4": (15.0, "GRP_IKEA_FOOD_0126", "≤ 15 ppm（CMIT 上限）", "IOS-MAT-0126 v3：食品接触有机涂层氯甲基异噻唑啉酮限值"),
        "52-51-7": (500.0, "GRP_IKEA_FOOD_0126", "≤ 500 ppm（布罗波尔上限）", "IOS-MAT-0126 v3：食品接触有机涂层罐内防腐剂 Bronopol 限值"),
        "80-05-7": (0.0, "GRP_IKEA_FOOD_0126", "禁止故意添加 (0 ppm)", "IOS-MAT-0126 v3 / IOS-MAT-0054 v15：食品接触有机涂层与儿童产品禁用双酚 A (BPA)"),
        "7439-92-1": (40.0, "GRP_IKEA_COATING_0207", "≤ 40 ppm（涂层总铅）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：宜家表面涂层与儿童产品总铅严格限值（常规 90 ppm，儿童/表面涂层严控 40 ppm）"),
        "7440-43-9": (40.0, "GRP_IKEA_COATING_0207", "≤ 40 ppm（涂层总镉）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：表面涂层与儿童产品总镉限值"),
        "7439-97-6": (10.0, "GRP_IKEA_COATING_0207", "≤ 10 ppm（总汞）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：表面涂层与儿童产品禁用汞及汞化合物"),
        "18540-29-9": (0.053, "GRP_IKEA_CHILDREN_0054", "≤ 0.053 ppm（儿童可迁移 Cr(VI)）", "IOS-MAT-0054 v15 / IOS-MAT-0195 v5：儿童与婴童产品六价铬迁移限值"),
        "117-81-7": (500.0, "GRP_IKEA_CHILDREN_0054", "≤ 500 ppm（DEHP 邻苯）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：宜家涂层与儿童产品邻苯二甲酸酯受限"),
        "84-74-2": (500.0, "GRP_IKEA_CHILDREN_0054", "≤ 500 ppm（DBP 邻苯）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：宜家涂层与儿童产品邻苯二甲酸酯受限"),
        "85-68-7": (500.0, "GRP_IKEA_CHILDREN_0054", "≤ 500 ppm（BBP 邻苯）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：宜家涂层与儿童产品邻苯二甲酸酯受限"),
        "84-69-5": (500.0, "GRP_IKEA_CHILDREN_0054", "≤ 500 ppm（DIBP 邻苯）", "IOS-MAT-0207 v7 / IOS-MAT-0054 v15：宜家涂层与儿童产品邻苯二甲酸酯受限"),
        "71-43-2": (5.0, "GRP_IKEA_COATING_0207", "≤ 5 ppm（苯残余）", "IOS-MAT-0207 v7：表面涂层溶剂苯残余严格限值"),
        "108-88-3": (1000.0, "GRP_IKEA_COATING_0207", "≤ 1000 ppm（甲苯）", "IOS-MAT-0207 v7：水性与低 VOC 表面涂层甲苯限值"),
        "100-42-5": (500.0, "GRP_IKEA_CHILDREN_0054", "≤ 500 ppm（苯乙烯残余单体）", "IOS-MAT-0054 v15 / IOS-MAT-0195 v5 / IOS-MAT-0207 v7：儿童产品与涂层苯乙烯残余单体限值"),
        "87-86-5": (5.0, "GRP_IKEA_WOOD_0221", "≤ 5 ppm（五氯苯酚 PCP）", "IOS-MAT-0221 v2：木器与天然材料禁用五氯苯酚（PCP）"),
        "148-79-8": (0.0, "GRP_IKEA_WOOD_0221", "禁止添加 (0 ppm)", "IOS-MAT-0221 v2：木器材料防霉剂噻菌灵管控"),
    }

    pdf_group_map = [
        ("IOS-MAT-0207", "GRP_IKEA_COATING_0207", "IOS-MAT-0207 涂料、涂层与表面处理要求", "Coatings, Coverings & Surface Treatments (IOS-MAT-0207 v7)"),
        ("IOS-MAT-0126", "GRP_IKEA_FOOD_0126", "IOS-MAT-0126 食品接触材料有机涂层要求", "Organic Coatings in Food-Contact Materials (IOS-MAT-0126 v3)"),
        ("IOS-MAT-0054", "GRP_IKEA_CHILDREN_0054", "IOS-MAT-0054 / 0195 儿童与婴童产品附加化学要求", "Children & Childcare Products (IOS-MAT-0054 v15 / 0195 v5)"),
        ("IOS-MAT-0195", "GRP_IKEA_CHILDREN_0054", "IOS-MAT-0054 / 0195 儿童与婴童产品附加化学要求", "Children & Childcare Products (IOS-MAT-0054 v15 / 0195 v5)"),
        ("IOS-MAT-0221", "GRP_IKEA_WOOD_0221", "IOS-MAT-0221 木器与天然材料化学要求", "Wood & Natural Materials (IOS-MAT-0221 v2)"),
        ("IOS-PRG-0027", "GRP_IKEA_EE_0027", "IOS-PRG-0027 电子电气产品化学要求", "Electrical & Electronic Products (IOS-PRG-0027 v6)"),
    ]

    extracted: dict[str, dict] = {}
    with zipfile.ZipFile(zpath) as z:
        for info in z.infolist():
            try:
                fname = info.filename.encode("cp437").decode("gbk")
            except Exception:
                fname = info.filename
            if not fname.lower().endswith(".pdf") or fname.upper().startswith("GB"):
                continue
            matched_grp = None
            for prefix, gcode, gzh, gen in pdf_group_map:
                if prefix in fname.upper():
                    matched_grp = (prefix, gcode, gzh, gen)
                    break
            if not matched_grp:
                continue
            prefix, gcode, _, _ = matched_grp
            reader = pypdf.PdfReader(io.BytesIO(z.read(info.filename)))
            txt = "\n".join((p.extract_text() or "") for p in reader.pages)
            for m in CAS_RE.finditer(txt):
                cas = m.group(1)
                if not is_valid_cas(cas):
                    continue
                if cas not in extracted:
                    # Extract short context around CAS to capture chemical name if not in IECSC
                    start = max(0, m.start() - 60)
                    ctx = clean_text(txt[start : m.end() + 40])
                    extracted[cas] = {
                        "group_code": gcode,
                        "specs": {prefix},
                        "ctx": ctx,
                    }
                else:
                    extracted[cas]["specs"].add(prefix)
                    # Prefer coating spec if listed in IOS-MAT-0207
                    if prefix == "IOS-MAT-0207":
                        extracted[cas]["group_code"] = "GRP_IKEA_COATING_0207"

    for cas, (lim, gcode, ltxt, scope) in curated_limits.items():
        if cas not in extracted:
            extracted[cas] = {"group_code": gcode, "specs": {"IOS-MAT-0207"}, "ctx": ""}
        extracted[cas]["curated"] = (lim, gcode, ltxt, scope)

    groups_def = [
        {"code": "GRP_IKEA_COATING_0207", "name_zh": "IOS-MAT-0207 涂料、涂层与表面处理要求", "name_en": "Coatings & Surface Treatments (IOS-MAT-0207 v7)", "kind": "GROUP"},
        {"code": "GRP_IKEA_CHILDREN_0054", "name_zh": "IOS-MAT-0054 / 0195 儿童与婴童产品附加化学要求", "name_en": "Children & Childcare Products (IOS-MAT-0054 v15 / 0195 v5)", "kind": "GROUP"},
        {"code": "GRP_IKEA_FOOD_0126", "name_zh": "IOS-MAT-0126 食品接触材料有机涂层要求", "name_en": "Food-Contact Organic Coatings (IOS-MAT-0126 v3)", "kind": "GROUP"},
        {"code": "GRP_IKEA_WOOD_0221", "name_zh": "IOS-MAT-0221 木器与天然材料化学要求", "name_en": "Wood & Natural Materials (IOS-MAT-0221 v2)", "kind": "GROUP"},
        {"code": "GRP_IKEA_EE_0027", "name_zh": "IOS-PRG-0027 电子电气产品化学要求", "name_en": "Electrical & Electronic Products (IOS-PRG-0027 v6)", "kind": "GROUP"},
    ]

    rules: list[dict] = []
    for cas in sorted(extracted.keys()):
        item = extracted[cas]
        zh = zh_map.get(cas, "")
        specs_str = " / ".join(sorted(item["specs"]))
        if "curated" in item:
            lim, gcode, ltxt, scope = item["curated"]
            ctrl = "BAN" if lim == 0.0 else "LIMIT"
        else:
            gcode = item["group_code"]
            lim = 1000.0
            ltxt = "≤ 1000 ppm（宜家标准通用受限/禁用参考线，详见对应 IOS-MAT 条款）"
            scope = f"列入宜家官方标准 {specs_str} 受限物质清单；须核对对应基材与涂层条款"
            ctrl = "LIMIT"
        rules.append({
            "group_code": gcode,
            "cas_no": cas,
            "substance_name": (zh or f"宜家受控物质 ({cas})")[:140],
            "rule_mode": "BLACKLIST",
            "limit_value": lim,
            "limit_unit": "ppm",
            "limit_text": ltxt,
            "scope": scope[:260],
            "control_type": ctrl,
            "applicable_tags": ["sector:coating_ink", "sector:consumer_toy"],
        })

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "IKEA_IOS_MAT",
            "name_zh": "宜家 IKEA 涂料、表面处理及儿童/食品接触化学品标准集",
            "name_en": "IKEA IOS-MAT Chemical Requirements (IOS-MAT-0207 v7 / 0054 v15 / 0195 v5 / 0126 v3 / 0221 v2 / PRG-0027 v6)",
            "country_region": "全球/企业标准",
            "industry": "涂料与水性材料,消费品与玩具",
            "version": "IOS-MAT-0207 AA-2291517-7 (2024-05) & 配套 8 份最新宜家规范",
            "profile": {
                "authority": "Inter IKEA Systems B.V. / IKEA of Sweden AB",
                "status": "现行强制供应链准入标准（宜家木器/家具/儿童/食品接触涂层必检）",
                "effective_date": "2024-09-02（最新修订版 AA-2291517-7 / AA-2019928-3）",
                "source_ref": "IKEA IOS-MAT-0207 v7, IOS-MAT-0054 v15, IOS-MAT-0195 v5, IOS-MAT-0126 v3, IOS-MAT-0221 v2, IOS-MAT-0241/0242, IOS-PRG-0027 v6",
                "applicable_scenarios": "出口及供应宜家体系的水性木器漆、表面涂层、儿童/婴童家具涂层、食品接触有机涂层及电子件涂料。",
                "controlled_objects": "游离甲醛、重金属（铅、镉、汞、六价铬）、双酚 A、异噻唑啉酮防腐剂（MIT/CMIT/Bronopol）、邻苯二甲酸酯、多环芳烃、苯系物、五氯苯酚及阻燃剂。",
                "core_requirements": "禁止故意添加双酚 A（食品接触/儿童）及高毒重金属；涂层游离甲醛 ≤ 50 ppm、总铅 ≤ 40 ppm、MIT/CMIT ≤ 15 ppm；清单其余受控物质按对应 IOS-MAT 章节限值执行。",
                "exemption_rules": "食品接触涂层仅适用 IOS-MAT-0126 / 0241 / 0242，儿童产品叠加适用 IOS-MAT-0054 / 0195。",
                "calculation_method": "按干膜/均质材料质量分数（ppm w/w）核算，罐内防腐剂按湿态涂料质量分数核算。",
            },
            "source_documents": [
                {
                    "doc_id": "ikea_ios_mat_authoritative",
                    "title": "宜家 IKEA IOS-MAT 涂料与化学品合规标准集（9 份官方 PDF 汇总）权威源文件",
                    "doc_type": "ENTERPRISE_SPEC",
                    "language": "zh-CN / en",
                    "official_ref": "IOS-MAT-0207 v7; IOS-MAT-0054 v15; IOS-MAT-0195 v5; IOS-MAT-0126 v3; IOS-MAT-0221 v2; IOS-PRG-0027 v6",
                    "source_url": "https://www.ikea.com/",
                    "source_path": "schemas/sources/ikea_ios_mat.md",
                    "content_markdown": "placeholder",
                }
            ],
        },
        "groups": groups_def,
        "rules": rules,
    }
    intro = (
        "本标准直接提取自宜家官方 9 份最新规范 PDF 汇编（`IOS-MAT-0207 v7` 涂料与表面处理、`IOS-MAT-0195 v5` 婴童、"
        "`IOS-MAT-0054 v15` 儿童、`IOS-MAT-0126 v3` 食品接触有机涂层、`IOS-MAT-0221 v2` 木器与天然材料、`IOS-PRG-0027 v6` 电子电气）。"
    )
    write_pack_and_source("ikea_ios_mat.json", "ikea_ios_mat.md", pack, build_source_md_skeleton(pack, intro))


# ---------------------------------------------------------------------------
# 4. MATTEL_HASBRO_BV (from BV-QESR-YMQM-022-A 美泰孩之宝保证书20260814.doc)
# ---------------------------------------------------------------------------
def build_mattel_hasbro_bv(zh_map: dict[str, str]):
    groups_def = [
        {"code": "GRP_MH_HEAVY_METALS", "name_zh": "重金属总量与可溶性限值（QSOP 3600 / RMS 2901 / SRS-018 / SRS-082）", "name_en": "Heavy Metals Total & Soluble Limits", "kind": "GROUP"},
        {"code": "GRP_MH_PHTHALATES_50", "name_zh": "核心邻苯二甲酸酯（SRS-046 限值 ≤ 50 ppm）", "name_en": "Core Phthalates (<= 50 ppm)", "kind": "GROUP"},
        {"code": "GRP_MH_PHTHALATES_100", "name_zh": "扩展邻苯二甲酸酯（SRS-046 限值 ≤ 100 ppm）", "name_en": "Extended Phthalates (<= 100 ppm)", "kind": "GROUP"},
        {"code": "GRP_MH_PHTHALATES_500", "name_zh": "其他受限邻苯二甲酸酯（SRS-046 限值 ≤ 500 ppm）", "name_en": "Other Phthalates (<= 500 ppm)", "kind": "GROUP"},
        {"code": "GRP_MH_QSOP3621_T1", "name_zh": "QSOP 3621 表1 限量控制化学物质", "name_en": "QSOP 3621 Rev.33 Table 1 Restricted Chemicals", "kind": "GROUP"},
        {"code": "GRP_MH_QSOP3621_T2_BAN", "name_zh": "QSOP 3621 表2 严禁含有化学物质（23 项）", "name_en": "QSOP 3621 Rev.33 Table 2 Banned Chemicals", "kind": "GROUP"},
        {"code": "GRP_MH_QSOP3621_T3_FR_BAN", "name_zh": "QSOP 3621 表3 严禁含有阻燃剂与有机锡（9 项）", "name_en": "QSOP 3621 Rev.33 Table 3 Banned Flame Retardants & Organotins", "kind": "GROUP"},
    ]

    raw_rules: list[tuple[str, str, str, float, str, str, str]] = [
        # (group, cas, name, limit_ppm, limit_text, scope, control_type)
        # Table 1 & 2: Heavy Metals (strictest Action/Required limits)
        ("GRP_MH_HEAVY_METALS", "7439-92-1", "铅 (Lead)", 10.0, "≤ 10 ppm（SRS-018 Action 警戒线；Required ≤ 20 ppm；QSOP 3600 总铅 ≤ 40 ppm）", "SRS-018 Rev.I 超过 Action(10 ppm)即判不合格；RMS 2901 总铅 ≤ 20 ppm", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-43-9", "镉 (Cadmium)", 12.0, "≤ 12 ppm（可溶性镉 Action 12 ppm；总镉 RMS 2901 ≤ 17 ppm / SRS-018 Action ≤ 28 ppm）", "RMS 2901 总镉 17–56 ppm 须测可溶性，> 56 ppm 直接判失败", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7439-97-6", "汞 (Mercury)", 5.0, "≤ 5 ppm（SRS-018 总汞与可溶性汞限值；QSOP 3600 ≤ 10 ppm）", "美泰/孩之宝玩具及油墨涂层严格限汞", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "18540-29-9", "六价铬 (Chromium VI)", 0.053, "≤ 0.053 ppm（可溶性 Cr(VI) 限值）", "QSOP 3600 / SRS-018 六价铬极严迁移上限", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-47-3", "总铬 (Chromium)", 42.0, "≤ 42 ppm（SRS-018 可溶性铬 Action；Required ≤ 60 ppm）", "QSOP 3600 / SRS-018 可溶性铬及三价铬（Action 322 ppm）控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-36-0", "锑 (Antimony)", 25.0, "≤ 25 ppm（RMS 2901 可溶性锑；SRS-018 Action 42 ppm / Required 60 ppm）", "阻燃协效剂或聚酯催化剂残留锑管控", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-38-2", "砷 (Arsenic)", 15.0, "≤ 15 ppm（RMS 2901 可溶性砷；SRS-018 Action 18 ppm / Required 25 ppm）", "玩具与油墨涂层重金属砷管控", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-39-3", "钡 (Barium)", 700.0, "≤ 700 ppm（SRS-018 Action；RMS 2901 ≤ 750 ppm / Required ≤ 1000 ppm）", "硫酸钡填料及含钡色粉迁移控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-42-8", "硼 (Boron)", 10500.0, "≤ 10500 ppm（SRS-018 Action；Required ≤ 15000 ppm）", "缓冲剂与含硼助剂控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-48-4", "钴 (Cobalt)", 84.0, "≤ 84 ppm（RMS 2901 可溶性钴；SRS-018 Action 91 ppm / Required 130 ppm）", "醇酸催干剂及含钴颜料严格控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-50-8", "铜 (Copper)", 5390.0, "≤ 5390 ppm（SRS-018 Action；Required ≤ 7700 ppm）", "含铜颜料与助剂控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7439-96-5", "锰 (Manganese)", 10500.0, "≤ 10500 ppm（SRS-018 Action；Required ≤ 15000 ppm）", "含锰催干剂与颜料控制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-02-0", "镍 (Nickel)", 651.0, "≤ 651 ppm（SRS-018 可溶性镍 Action；Required ≤ 930 ppm；总镍 ≤ 7500 ppm）", "可溶性镍及总镍双重限制", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7782-49-2", "硒 (Selenium)", 322.0, "≤ 322 ppm（SRS-018 Action；Required ≤ 460 ppm）", "玩具涂层可溶性硒限值", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-24-6", "锶 (Strontium)", 39200.0, "≤ 39200 ppm（SRS-018 Action；Required ≤ 56000 ppm）", "玩具涂层可溶性锶限值", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-31-5", "锡 (Tin)", 2.5, "≤ 2.5 ppm（可溶性锡筛查线；> 2.5 ppm 须 GC-MS 测有机锡 ≤ 8 ppm）", "QSOP 3600 / RMS 2901：可溶性锡 ≤ 2.5 ppm 免测有机锡；有机锡 Action ≤ 8 ppm / Required ≤ 12 ppm", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7440-66-6", "锌 (Zinc)", 32200.0, "≤ 32200 ppm（SRS-018 Action；Required ≤ 46000 ppm）", "玩具涂层可溶性锌限值", "LIMIT"),
        ("GRP_MH_HEAVY_METALS", "7429-90-5", "铝 (Aluminium)", 19641.0, "≤ 19641 ppm（SRS-018 Action；Required ≤ 28130 ppm）", "含铝填料与助剂可溶性铝限值", "LIMIT"),
        # Phthalates <= 50 ppm (SRS-046 Rev.AD / QSOP 3610 Rev.7)
        ("GRP_MH_PHTHALATES_50", "84-69-5", "邻苯二甲酸二异丁酯 (DIBP)", 50.0, "≤ 50 ppm（SRS-046；四项加和 ≤ 50 ppm）", "SRS-046 Rev.AD：DIBP/DBP/BBP/DEHP 单项及加和 ≤ 50 ppm（美泰 ≤ 1000 ppm）", "LIMIT"),
        ("GRP_MH_PHTHALATES_50", "84-74-2", "邻苯二甲酸二丁酯 (DBP)", 50.0, "≤ 50 ppm（SRS-046；四项加和 ≤ 50 ppm）", "SRS-046 Rev.AD：DIBP/DBP/BBP/DEHP 单项及加和 ≤ 50 ppm", "LIMIT"),
        ("GRP_MH_PHTHALATES_50", "85-68-7", "邻苯二甲酸丁苄酯 (BBP)", 50.0, "≤ 50 ppm（SRS-046；四项加和 ≤ 50 ppm）", "SRS-046 Rev.AD：DIBP/DBP/BBP/DEHP 单项及加和 ≤ 50 ppm", "LIMIT"),
        ("GRP_MH_PHTHALATES_50", "117-81-7", "邻苯二甲酸二(2-乙基己基)酯 (DEHP)", 50.0, "≤ 50 ppm（SRS-046；四项加和 ≤ 50 ppm）", "SRS-046 Rev.AD：DIBP/DBP/BBP/DEHP 单项及加和 ≤ 50 ppm", "LIMIT"),
        # Phthalates <= 100 ppm
        ("GRP_MH_PHTHALATES_100", "117-84-0", "邻苯二甲酸二正辛酯 (DNOP)", 100.0, "≤ 100 ppm（SRS-046；DINP+DIDP+DNOP 加和 ≤ 100 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "26761-40-0", "邻苯二甲酸二异癸酯 (DIDP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "68515-49-1", "邻苯二甲酸二异癸酯异构体 (DIDP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "28553-12-0", "邻苯二甲酸二异壬酯 (DINP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "68515-48-0", "邻苯二甲酸二异壬酯异构体 (DINP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "84-66-2", "邻苯二甲酸二乙酯 (DEP)", 100.0, "≤ 100 ppm（SRS-046；QSOP 3621 ≤ 1000 ppm）", "SRS-046 Rev.AD & QSOP 3621 表1", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "84-75-3", "邻苯二甲酸二正己酯 (DNHP)", 100.0, "≤ 100 ppm（SRS-046 加和组；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD (DIHP+DMEP+DIPP+DPP+DNHP ≤ 100 ppm)", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "131-18-0", "邻苯二甲酸二戊酯 (DPENP / DPP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "84-61-7", "邻苯二甲酸二环己酯 (DCHP)", 100.0, "≤ 100 ppm（SRS-046；美泰 ≤ 1000 ppm）", "SRS-046 Rev.AD / QSOP 3610 Rev.7", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "117-82-8", "邻苯二甲酸二甲氧基乙酯 (DMEP)", 100.0, "≤ 100 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "605-50-5", "邻苯二甲酸二异戊酯 (DIPP)", 100.0, "≤ 100 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "41451-28-9", "邻苯二甲酸二异庚酯 (DIHP)", 100.0, "≤ 100 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "71888-89-6", "支链邻苯二甲酸二异庚酯 (DIHP)", 100.0, "≤ 100 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_100", "26040-51-7", "四溴邻苯二甲酸二(2-乙基己基)酯 (TBPH)", 100.0, "≤ 100 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        # Phthalates <= 500 ppm
        ("GRP_MH_PHTHALATES_500", "68515-50-4", "支链与直链邻苯二甲酸二己酯", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "68515-42-4", "邻苯二甲酸二(C7-11支链与直链烷基)酯 (DHNUP)", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "84777-06-0", "支链与直链邻苯二甲酸二戊酯", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "68648-93-1", "邻苯二甲酸混合癸/己/辛二酯", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "68515-51-5", "邻苯二甲酸二(C6-10烷基)酯", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "776297-69-9", "邻苯二甲酸正戊基异戊基酯 (NPIPP)", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        ("GRP_MH_PHTHALATES_500", "71850-09-4", "邻苯二甲酸二异己酯 (DIHxP)", 500.0, "≤ 500 ppm（SRS-046）", "SRS-046 Rev.AD", "LIMIT"),
        # QSOP 3621 Rev.33 Table 1
        ("GRP_MH_QSOP3621_T1", "71-43-2", "苯 (Benzene)", 5.0, "≤ 5 ppm (0.0005% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "3380-34-5", "三氯生 (Triclosan)", 5.0, "≤ 5 ppm (0.0005% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "624-49-7", "富马酸二甲酯 (DMFu)", 0.1, "≤ 0.1 ppm (0.1 mg/kg)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "1336-36-3", "多氯联苯 (PCB)", 50.0, "≤ 50 ppm (0.005% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "85535-84-8", "短链氯化石蜡 C10-13 (SCCP)", 50.0, "≤ 50 ppm (0.005% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "75-12-7", "甲酰胺 (Formamide)", 200.0, "≤ 200 ppm (0.02% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        ("GRP_MH_QSOP3621_T1", "131-11-3", "邻苯二甲酸二甲酯 (DMP)", 1000.0, "≤ 1000 ppm (0.1% w/w)", "QSOP 3621 Rev.33 表1 限量控制化学物质", "LIMIT"),
        # QSOP 3621 Rev.33 Table 2 (23 banned substances)
        ("GRP_MH_QSOP3621_T2_BAN", "842-07-9", "溶剂黄 14 (C.I. Yellow 14)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "1309-64-4", "三氧化二锑 (Antimony Trioxide)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "6459-94-5", "酸性红 114 (C.I. Red 114)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "95-80-7", "2,4-二氨基甲苯 (2,4-Diaminotoluene)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "25154-52-3", "壬基酚 (Nonylphenol)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "7646-79-9", "氯化钴 (Cobalt Chloride)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "10141-05-6", "硝酸钴 (Cobalt Nitrate)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "119-90-4", "3,3'-二甲氧基联苯胺 (3,3'-Dimethoxybenzidine)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "120-47-8", "对羟基苯甲酸乙酯 (Ethyl Paraben)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "94-26-8", "对羟基苯甲酸丁酯 (Butyl Paraben)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "94-13-3", "对羟基苯甲酸丙酯 (Propyl Paraben)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "99-76-3", "对羟基苯甲酸甲酯 (Methyl Paraben)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "71839-88-8", "钴络合偶氮染料钠盐", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "12224-98-5", "颜料红 81 (Pigment Red 81)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "136-52-7", "异辛酸钴 (Cobalt isocaprylate / 2-ethylhexanoate)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "70851-34-2", "酸性黄 220 钴络合染料 (Acid Yellow 220)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "71566-55-7", "钴络合氧杂蒽染料", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "12225-26-2", "活性黑 8 (C.I. Reactive Black 8)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "10026-22-9", "六水合硝酸钴 (Cobalt II Nitrate Hexahydrate)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "1345-16-0", "钴蓝 (Cobalt Blue)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "1306-23-6", "硫化镉 (Cadmium sulfide)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "1326-03-0", "颜料紫 1 (C.I. Pigment Violet 1)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        ("GRP_MH_QSOP3621_T2_BAN", "13586-82-8", "2-乙基己酸钴盐 (Cobalt 2-ethylhexanoate)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表2 严禁含有化学物质", "BAN"),
        # QSOP 3621 Rev.33 Table 3 (9 banned flame retardants & organotins)
        ("GRP_MH_QSOP3621_T3_FR_BAN", "79-94-7", "四溴双酚 A (TBBPA)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "115-86-6", "磷酸三苯酯 (TPP)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "78-51-3", "磷酸三(2-丁氧基乙基)酯 (TBEP)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "78-42-2", "磷酸三(2-乙基己基)酯 (TEHP)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "84852-53-9", "十溴二苯乙烷 (DBDPE)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "126-73-8", "磷酸三丁酯 (TBP)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "77-58-7", "二月桂酸二丁基锡 (DBTDL)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有有机锡催化剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "870-08-6", "二辛基氧化锡 (DOTO)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有有机锡催化剂", "BAN"),
        ("GRP_MH_QSOP3621_T3_FR_BAN", "71342-77-3", "四溴双酚 A 碳酸酯低聚物 (BC58)", 0.0, "不得含有 (0 ppm)", "QSOP 3621 Rev.33 表3 严禁含有阻燃剂", "BAN"),
    ]

    rules = [
        {
            "group_code": g,
            "cas_no": cas,
            "substance_name": name,
            "rule_mode": "BLACKLIST",
            "limit_value": lim,
            "limit_unit": "ppm",
            "limit_text": ltxt,
            "scope": scope,
            "control_type": ctrl,
            "applicable_tags": ["sector:consumer_toy", "sector:coating_ink"],
        }
        for (g, cas, name, lim, ltxt, scope, ctrl) in raw_rules
        if is_valid_cas(cas)
    ]

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "MATTEL_HASBRO_BV",
            "name_zh": "美泰 / 孩之宝玩具与油墨涂层受限物质标准 (QSOP & SRS)",
            "name_en": "Mattel (QSOP 3600/3610/3621 & RMS 2901) and Hasbro (SRS-018/046/082) Restricted Substances Standard (2026)",
            "country_region": "全球/企业标准",
            "industry": "消费品与玩具,胶粘剂与油墨,涂料与水性材料",
            "version": "QSOP 3600 Rev.17 / QSOP 3610 Rev.7 / QSOP 3621 Rev.33 / SRS-018 Rev.I / SRS-046 Rev.AD (2026)",
            "profile": {
                "authority": "Mattel (美泰) & Hasbro (孩之宝) / Bureau Veritas 质量标准",
                "status": "现行强制供应链准入标准（玩具涂料、油墨、水性树脂必检）",
                "effective_date": "2026-08-14",
                "source_ref": "BV-QESR-YMQM-022-A (QSOP 3600 Rev.17, RMS 2901 Rev.7, QSOP 3610 Rev.7, QSOP 3621 Rev.33, SRS-018 Rev.I, SRS-046 Rev.AD, SRS-082 Rev.D)",
                "applicable_scenarios": "供应美泰、孩之宝及玩具油墨/涂料供应链（如洋紫荆油墨等）的水性树脂、分散体、颜料与助剂。",
                "controlled_objects": "18 项重金属总量/可溶性限值、22 项邻苯二甲酸酯、QSOP 3621 限量与禁用物质、9 项禁用阻燃剂与有机锡（含 DBTDL），并叠加 MOAH/MOSH 矿物油及 PFAS ≤ 50 ppm 要求。",
                "core_requirements": "SRS-018 超过 Action 线即判不合格（总铅 ≤ 10 ppm、总汞 ≤ 5 ppm、可溶性镉 ≤ 12 ppm、Cr(VI) ≤ 0.053 ppm）；核心四项邻苯单项及加和 ≤ 50 ppm；QSOP 3621 表2/表3 共 32 项物质完全禁用；印刷包装油墨 MOAH(1-7环)/MOSH(C16-35) ≤ 0.1%，未成年人产品 PFAS < 50 ppm。",
                "exemption_rules": "QSOP 3600 规定可溶性锡 ≤ 2.5 ppm 时免测气质联用有机锡；含铝材料经审批可放宽至 28,130 ppm。",
                "calculation_method": "取美泰与孩之宝并行标准中的最严 Action / Required 限值（ppm w/w）进行保守合规筛查。",
            },
            "source_documents": [
                {
                    "doc_id": "mattel_hasbro_bv_authoritative",
                    "title": "美泰 / 孩之宝玩具与油墨涂层受限物质标准（BV-QESR-YMQM-022-A 2026版）权威源文件",
                    "doc_type": "ENTERPRISE_SPEC",
                    "language": "zh-CN / en",
                    "official_ref": "QSOP 3600 Rev.17; RMS 2901 Rev.7; QSOP 3610 Rev.7; QSOP 3621 Rev.33; SRS-018 Rev.I; SRS-046 Rev.AD; SRS-082 Rev.D",
                    "source_url": "https://corporate.mattel.com/",
                    "source_path": "schemas/sources/mattel_hasbro_bv.md",
                    "content_markdown": "placeholder",
                }
            ],
        },
        "groups": groups_def,
        "rules": rules,
    }
    intro = (
        "本标准完整收录 `BV-QESR-YMQM-022-A`（2026-08-14 版）美泰/孩之宝供应链保证书全部 7 张正式限值表，"
        "涵盖重金属总量与可溶性限值（QSOP 3600/RMS 2901/SRS-018/SRS-082）、增塑剂邻苯 22 项（SRS-046/QSOP 3610）、"
        "QSOP 3621 Rev.33 表1–表3 限量与禁用清单，并附印刷包装油墨 MOAH/MOSH（≤ 0.1%）及 PFAS（未成年人产品 < 50 ppm）强制条款。"
    )
    write_pack_and_source("mattel_hasbro_bv.json", "mattel_hasbro_bv.md", pack, build_source_md_skeleton(pack, intro))


# ---------------------------------------------------------------------------
# 5. EU_EN71_3 (EN 71-3:2019+A2:2024 19 Migratable Elements)
# ---------------------------------------------------------------------------
def build_eu_en71_3():
    groups_def = [
        {"code": "GRP_EN71_3_HIGH_RISK", "name_zh": "极高风险可迁移重金属与有机锡（Cr(VI) / Cd / Pb / As / Hg / 有机锡）", "name_en": "High-Risk Migratable Elements & Organic Tin", "kind": "GROUP"},
        {"code": "GRP_EN71_3_MEDIUM_RISK", "name_zh": "中等限值可迁移重金属（Co / Sb / Cr(III) / Se / Ni）", "name_en": "Medium-Limit Migratable Elements", "kind": "GROUP"},
        {"code": "GRP_EN71_3_GENERAL_ELEMENTS", "name_zh": "常规可迁移元素（Cu / B / Mn / Ba / Al / Zn / Sr / Sn）", "name_en": "General Migratable Elements", "kind": "GROUP"},
    ]

    # Element + representative coating/pigment/drier/catalyst compound CAS mappings (Category III scraped-off limits, mg/kg)
    en71_data = [
        # High-risk
        ("GRP_EN71_3_HIGH_RISK", 0.053, "六价铬 Cr(VI)", [
            ("18540-29-9", "六价铬 (Chromium VI)"),
            ("1333-82-0", "三氧化铬 (Chromium trioxide)"),
            ("7758-97-6", "铬酸铅 (Lead chromate)"),
            ("7778-50-9", "重铬酸钾 (Potassium dichromate)"),
            ("10588-01-9", "重铬酸钠 (Sodium dichromate)"),
        ], "Cat. III 涂层刮落 ≤ 0.053 mg/kg（Cat. I ≤ 0.02 / Cat. II ≤ 0.005）"),
        ("GRP_EN71_3_HIGH_RISK", 12.0, "有机锡 Organic Tin", [
            ("77-58-7", "二月桂酸二丁基锡 (DBTDL)"),
            ("870-08-6", "二辛基氧化锡 (DOTO)"),
            ("818-08-6", "二丁基氧化锡 (DBTO)"),
            ("3648-18-8", "二月桂酸二辛基锡 (DOTL)"),
            ("56-35-9", "双(三丁基锡)氧化物 (TBTO)"),
            ("1461-22-9", "三丁基氯化锡 (TBTCl)"),
            ("683-18-1", "二丁基二氯化锡 (DBTC)"),
        ], "Cat. III 涂层刮落 ≤ 12 mg/kg（Cat. I ≤ 0.9 / Cat. II ≤ 0.2）"),
        ("GRP_EN71_3_HIGH_RISK", 17.0, "镉 Cd", [
            ("7440-43-9", "镉 (Cadmium)"),
            ("1306-19-0", "氧化镉 (Cadmium oxide)"),
            ("1306-23-6", "硫化镉 (Cadmium sulfide)"),
            ("10108-64-2", "氯化镉 (Cadmium chloride)"),
        ], "Cat. III 涂层刮落 ≤ 17 mg/kg（Cat. I ≤ 1.3 / Cat. II ≤ 0.3）"),
        ("GRP_EN71_3_HIGH_RISK", 23.0, "铅 Pb", [
            ("7439-92-1", "铅 (Lead)"),
            ("1317-36-8", "氧化铅 (Lead monoxide)"),
            ("1314-41-6", "四氧化三铅 (Lead tetroxide)"),
            ("301-04-2", "乙酸铅 (Lead acetate)"),
            ("10099-74-8", "硝酸铅 (Lead nitrate)"),
        ], "Cat. III 涂层刮落 ≤ 23 mg/kg（Cat. I ≤ 2.0 / Cat. II ≤ 0.5）"),
        ("GRP_EN71_3_HIGH_RISK", 47.0, "砷 As", [
            ("7440-38-2", "砷 (Arsenic)"),
            ("1327-53-3", "三氧化二砷 (Arsenic trioxide)"),
            ("1303-28-2", "五氧化二砷 (Arsenic pentoxide)"),
        ], "Cat. III 涂层刮落 ≤ 47 mg/kg（Cat. I ≤ 3.8 / Cat. II ≤ 0.9）"),
        ("GRP_EN71_3_HIGH_RISK", 94.0, "汞 Hg", [
            ("7439-97-6", "汞 (Mercury)"),
            ("7487-94-7", "氯化汞 (Mercuric chloride)"),
            ("21908-53-2", "氧化汞 (Mercuric oxide)"),
        ], "Cat. III 涂层刮落 ≤ 94 mg/kg（Cat. I ≤ 7.5 / Cat. II ≤ 1.9）"),
        # Medium-risk
        ("GRP_EN71_3_MEDIUM_RISK", 130.0, "钴 Co", [
            ("7440-48-4", "钴 (Cobalt)"),
            ("136-52-7", "异辛酸钴催干剂 (Cobalt 2-ethylhexanoate)"),
            ("7646-79-9", "氯化钴 (Cobalt chloride)"),
            ("10141-05-6", "硝酸钴 (Cobalt nitrate)"),
            ("1345-16-0", "钴蓝颜料 (Cobalt blue)"),
        ], "Cat. III 涂层刮落 ≤ 130 mg/kg（Cat. I ≤ 10.5 / Cat. II ≤ 2.6）"),
        ("GRP_EN71_3_MEDIUM_RISK", 460.0, "三价铬 Cr(III)", [
            ("7440-47-3", "铬 / 三价铬 (Chromium III)"),
            ("1308-38-9", "三氧化二铬绿颜料 (Chromium III oxide)"),
            ("10101-53-8", "硫酸铬 (Chromium III sulfate)"),
        ], "Cat. III 涂层刮落 ≤ 460 mg/kg（Cat. I ≤ 37.5 / Cat. II ≤ 9.4）"),
        ("GRP_EN71_3_MEDIUM_RISK", 460.0, "硒 Se", [
            ("7782-49-2", "硒 (Selenium)"),
            ("7446-08-4", "二氧化硒 (Selenium dioxide)"),
        ], "Cat. III 涂层刮落 ≤ 460 mg/kg（Cat. I ≤ 37.5 / Cat. II ≤ 9.4）"),
        ("GRP_EN71_3_MEDIUM_RISK", 560.0, "锑 Sb", [
            ("7440-36-0", "锑 (Antimony)"),
            ("1309-64-4", "三氧化二锑 (Antimony trioxide)"),
            ("1345-04-6", "三硫化二锑 (Antimony trisulfide)"),
        ], "Cat. III 涂层刮落 ≤ 560 mg/kg（Cat. I ≤ 45 / Cat. II ≤ 11.3）"),
        ("GRP_EN71_3_MEDIUM_RISK", 930.0, "镍 Ni", [
            ("7440-02-0", "镍 (Nickel)"),
            ("1313-99-1", "氧化镍 (Nickel monoxide)"),
            ("7786-81-4", "硫酸镍 (Nickel sulfate)"),
        ], "Cat. III 涂层刮落 ≤ 930 mg/kg（Cat. I ≤ 75 / Cat. II ≤ 18.8）"),
        # General elements
        ("GRP_EN71_3_GENERAL_ELEMENTS", 7700.0, "铜 Cu", [
            ("7440-50-8", "铜 (Copper)"),
            ("1317-38-0", "氧化铜 (Copper oxide)"),
            ("147-14-8", "酞菁蓝颜料 (Copper phthalocyanine)"),
        ], "Cat. III 涂层刮落 ≤ 7700 mg/kg（Cat. I ≤ 622.5 / Cat. II ≤ 156）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 15000.0, "硼 B", [
            ("7440-42-8", "硼 (Boron)"),
            ("10043-35-3", "硼酸 (Boric acid)"),
            ("1330-43-4", "四硼酸二钠 (Disodium tetraborate)"),
        ], "Cat. III 涂层刮落 ≤ 15000 mg/kg（Cat. I ≤ 1200 / Cat. II ≤ 300）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 15000.0, "锰 Mn", [
            ("7439-96-5", "锰 (Manganese)"),
            ("1313-13-9", "二氧化锰 (Manganese dioxide)"),
            ("15956-58-8", "异辛酸锰催干剂 (Manganese 2-ethylhexanoate)"),
        ], "Cat. III 涂层刮落 ≤ 15000 mg/kg（Cat. I ≤ 1200 / Cat. II ≤ 300）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 18750.0, "钡 Ba", [
            ("7440-39-3", "钡 (Barium)"),
            ("7727-43-7", "硫酸钡填料 (Barium sulfate)"),
            ("513-77-9", "碳酸钡 (Barium carbonate)"),
        ], "Cat. III 涂层刮落 ≤ 18750 mg/kg（Cat. I ≤ 1500 / Cat. II ≤ 375）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 28130.0, "铝 Al", [
            ("7429-90-5", "铝 (Aluminium)"),
            ("1344-28-1", "氧化铝 (Aluminium oxide)"),
            ("21645-51-2", "氢氧化铝 (Aluminium hydroxide)"),
        ], "Cat. III 涂层刮落 ≤ 28130 mg/kg（Cat. I ≤ 2250 / Cat. II ≤ 560；欧盟 (EU) 2019/1922 修订限值）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 46000.0, "锌 Zn", [
            ("7440-66-6", "锌 (Zinc)"),
            ("1314-13-2", "氧化锌 (Zinc oxide)"),
            ("7779-90-0", "磷酸锌防锈颜料 (Zinc phosphate)"),
        ], "Cat. III 涂层刮落 ≤ 46000 mg/kg（Cat. I ≤ 3750 / Cat. II ≤ 938）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 56000.0, "锶 Sr", [
            ("7440-24-6", "锶 (Strontium)"),
            ("1633-05-2", "碳酸锶 (Strontium carbonate)"),
        ], "Cat. III 涂层刮落 ≤ 56000 mg/kg（Cat. I ≤ 4500 / Cat. II ≤ 1125）"),
        ("GRP_EN71_3_GENERAL_ELEMENTS", 180000.0, "无机锡 Sn", [
            ("7440-31-5", "锡 (Tin)"),
            ("18282-10-5", "二氧化锡 (Tin dioxide)"),
        ], "Cat. III 涂层刮落 ≤ 180000 mg/kg（Cat. I ≤ 15000 / Cat. II ≤ 3750；有机锡另严控 ≤ 12 mg/kg）"),
    ]

    rules = []
    for gcode, lim, elem_label, cas_items, scope_note in en71_data:
        for cas, name in cas_items:
            if not is_valid_cas(cas):
                continue
            rules.append({
                "group_code": gcode,
                "cas_no": cas,
                "substance_name": name,
                "rule_mode": "BLACKLIST",
                "limit_value": lim,
                "limit_unit": "ppm",
                "limit_text": f"≤ {lim:g} mg/kg（EN 71-3 Cat. III 刮落涂层迁移限值）",
                "scope": f"EN 71-3:2019+A2:2024（{elem_label}）：{scope_note}",
                "control_type": "LIMIT",
                "applicable_tags": ["sector:consumer_toy", "sector:coating_ink"],
            })

    pack = {
        "schema_version": "1.0",
        "regulation": {
            "code": "EU_EN71_3",
            "name_zh": "欧盟玩具安全标准 EN 71-3 十九大可迁移元素 (2019+A2:2024)",
            "name_en": "EU Toy Safety Standard EN 71-3:2019+A2:2024 Migration of Certain Elements (19 Elements)",
            "country_region": "欧盟/欧洲",
            "industry": "消费品与玩具,涂料与水性材料,胶粘剂与油墨",
            "version": "EN 71-3:2019+A2:2024（2025年6月全面取代旧版，现行有效）",
            "profile": {
                "authority": "欧洲标准化委员会（CEN）& 欧盟玩具安全指令 2009/48/EC",
                "status": "强制生效（出口欧盟玩具、文具及儿童家具涂层必检）",
                "effective_date": "2025-06-30（A2:2024 全面取代旧国标）",
                "source_ref": "EN 71-3:2019+A2:2024；欧盟玩具安全指令 2009/48/EC 附录 II 第三部分",
                "applicable_scenarios": "出口欧盟玩具涂层、儿童家具水性漆、油墨、塑料、皮革与纺织品可接触表面（重点按第 III 类刮落涂层限值核查）。",
                "controlled_objects": "铝、锑、砷、钡、硼、镉、三价铬、六价铬、钴、铜、铅、锰、汞、镍、硒、锶、锡、有机锡、锌共 19 项可迁移元素及对应涂料常见盐类/催干剂/颜料。",
                "core_requirements": "按材料形态分三类执行可迁移限值（mg/kg）：Cat. I 干燥易碎粉末、Cat. II 液体/粘性材料、Cat. III 刮落涂层/固体材料；其中涂层重点严控六价铬 ≤ 0.053、有机锡 ≤ 12、镉 ≤ 17、铅 ≤ 23、砷 ≤ 47 mg/kg。",
                "exemption_rules": "A2:2024 最新修订取消了含蜡/油脂样品的脱蜡前处理步骤，禁止将不同材质混样复合测试（除无法物理分离的细微印刷外），并按欧盟技术规范 17973 细化水晶泥分类。",
                "calculation_method": "模拟胃酸（0.07 mol/L HCl，37℃ 振荡）溶出可迁移元素含量（mg/kg）；配方预筛时以元素/化合物总含量作保守上限比对，超限时须送检实测迁移值。",
            },
            "source_documents": [
                {
                    "doc_id": "eu_en71_3_authoritative",
                    "title": "欧盟玩具安全标准 EN 71-3:2019+A2:2024 十九大可迁移元素权威源文件",
                    "doc_type": "TEST_STANDARD",
                    "language": "zh-CN / en",
                    "official_ref": "EN 71-3:2019+A2:2024; Directive 2009/48/EC",
                    "source_url": "https://single-market-economy.ec.europa.eu/sectors/toys/toy-safety_en",
                    "source_path": "schemas/sources/eu_en71_3.md",
                    "content_markdown": "placeholder",
                }
            ],
        },
        "groups": groups_def,
        "rules": rules,
    }
    intro = (
        "本标准依据欧盟最新协调标准 **EN 71-3:2019+A2:2024**（2025年6月全面替代旧版）构建，"
        "覆盖全部 19 项可迁移元素（Cat. III 刮落涂层精确限值，并附 Cat. I/II 对照及涂料常见化合物 CAS 映射）。\n\n"
        "### A2:2024 核心修订要点\n"
        "1. 正式取消脱蜡（Dewaxing）前处理步骤，提升含蜡/油性涂层测试重现性。\n"
        "2. 明确限制不同材质混合的复合测试（Composite Testing），仅允许无法物理分离的细微图案豁免。\n"
        "3. 细化总铬推算 Cr(III)/Cr(VI) 与总锡推算有机锡的筛查判定逻辑。"
    )
    write_pack_and_source("eu_en71_3.json", "eu_en71_3.md", pack, build_source_md_skeleton(pack, intro))


# ---------------------------------------------------------------------------
# 6. Upgrade CN_VOC_STANDARDS with GB 30981.2-2025 (effective 2026-06-01)
# ---------------------------------------------------------------------------
def upgrade_cn_voc_standards():
    pack_path = REG_DIR / "cn_voc_standards.json"
    pack = json.loads(pack_path.read_text(encoding="utf-8"))
    existing_keys = {(r.get("group_code"), r["cas_no"]) for r in pack["rules"]}

    # Add dedicated GB 30981.2-2025 industrial coating group if not present
    gb2025_gcode = "GRP_CNVOC_GB30981_2_2025"
    if not any(g["code"] == gb2025_gcode for g in pack["groups"]):
        pack["groups"].append({
            "code": gb2025_gcode,
            "name_zh": "GB 30981.2-2025 工业涂料新增与强化管控项（2026-06-01 实施）",
            "name_en": "GB 30981.2-2025 Industrial Coatings Mandatory Limits (Effective 2026-06-01)",
            "kind": "GROUP",
        })

    additions = [
        {
            "group_code": gb2025_gcode,
            "cas_no": "METRIC:CN_GB30981_2_SVOC",
            "substance_name": "工业水性木器涂料 SVOC（半挥发性有机化合物）含量",
            "rule_mode": "CONDITIONAL",
            "limit_value": 100.0,
            "limit_unit": "g/L",
            "limit_text": "≤ 100 g/L（水性木器色漆；清漆 ≤ 150 g/L）",
            "scope": "GB 30981.2-2025 首次引入工业水性木器涂料 SVOC 强制限量（色漆 ≤ 100 g/L，清漆 ≤ 150 g/L）；同步整合替代原 GB 18581/24409/24613/30981/38469 五大旧标",
            "control_type": "TIERED_LIMIT",
            "applicable_tags": ["sector:coating_ink"],
        },
        {
            "group_code": gb2025_gcode,
            "cas_no": "67-56-1",
            "substance_name": "甲醇 (Methanol)",
            "rule_mode": "BLACKLIST",
            "limit_value": 3000.0,
            "limit_unit": "ppm",
            "limit_text": "≤ 3000 ppm (0.3% w/w)",
            "scope": "GB 30981.2-2025 工业涂料及配套稀释剂/辅助材料甲醇含量强制限量（≤ 0.3%）",
            "control_type": "LIMIT",
            "applicable_tags": ["sector:coating_ink"],
        },
        {
            "group_code": gb2025_gcode,
            "cas_no": "28159-98-0",
            "substance_name": "西布曲尼 / 环丁烃 (Cybutryne / Irgarol 1051)",
            "rule_mode": "BLACKLIST",
            "limit_value": 0.0,
            "limit_unit": "ppm",
            "limit_text": "禁用 (0 ppm，船舶防污漆严禁添加)",
            "scope": "GB 30981.2-2025 船舶防污涂料新增强制禁用生物杀伤剂西布曲尼（对接国际海事组织 AFS 公约）",
            "control_type": "BAN",
            "applicable_tags": ["sector:coating_ink"],
        },
        {
            "group_code": gb2025_gcode,
            "cas_no": "7440-36-0",
            "substance_name": "可溶性锑 (Soluble Antimony)",
            "rule_mode": "BLACKLIST",
            "limit_value": 60.0,
            "limit_unit": "ppm",
            "limit_text": "≤ 60 mg/kg（工业木器/玩具等密切接触涂料）",
            "scope": "GB 30981.2-2025（整合原 GB 24613 / GB 18581）可溶性重金属锑限量 ≤ 60 mg/kg",
            "control_type": "LIMIT",
            "applicable_tags": ["sector:coating_ink", "sector:consumer_toy"],
        },
        {
            "group_code": gb2025_gcode,
            "cas_no": "7440-39-3",
            "substance_name": "可溶性钡 (Soluble Barium)",
            "rule_mode": "BLACKLIST",
            "limit_value": 1000.0,
            "limit_unit": "ppm",
            "limit_text": "≤ 1000 mg/kg（工业木器/玩具等密切接触涂料）",
            "scope": "GB 30981.2-2025（整合原 GB 24613 / GB 18581）可溶性重金属钡限量 ≤ 1000 mg/kg",
            "control_type": "LIMIT",
            "applicable_tags": ["sector:coating_ink", "sector:consumer_toy"],
        },
        {
            "group_code": gb2025_gcode,
            "cas_no": "7782-49-2",
            "substance_name": "可溶性硒 (Soluble Selenium)",
            "rule_mode": "BLACKLIST",
            "limit_value": 500.0,
            "limit_unit": "ppm",
            "limit_text": "≤ 500 mg/kg（工业木器/玩具等密切接触涂料）",
            "scope": "GB 30981.2-2025（整合原 GB 24613 / GB 18581）可溶性重金属硒限量 ≤ 500 mg/kg",
            "control_type": "LIMIT",
            "applicable_tags": ["sector:coating_ink", "sector:consumer_toy"],
        },
    ]

    added = 0
    for r in additions:
        key = (r["group_code"], r["cas_no"])
        if key not in existing_keys:
            pack["rules"].append(r)
            existing_keys.add(key)
            added += 1

    # Enrich source markdown with official GB 30981.2-2025 details
    src_path = SRC_MD_DIR / "cn_voc_standards.md"
    old_md = src_path.read_text(encoding="utf-8") if src_path.is_file() else ""
    if "GB 30981.2-2025" not in old_md:
        gb2025_section = (
            "\n\n## 3. GB 30981.2-2025《涂料中有害物质限量 第2部分：工业涂料》核心升级（2026-06-01 实施）\n"
            "- **标准替代关系**：正式整合替代原 GB 18581-2020（木器）、GB 24409-2020（车辆）、GB 24613-2009（玩具）、"
            "GB 30981-2020（工业防护）及 GB 38469-2019（船舶）五项强制性国家标准。\n"
            "- **新增 SVOC 管控**：首次对工业水性木器涂料增设半挥发性有机化合物（SVOC）强制上限（色漆 ≤ 100 g/L，清漆 ≤ 150 g/L）。\n"
            "- **辅助材料全覆盖**：将配套腻子、稀释剂、固化剂、色浆与脱漆剂全部纳入强制限量范围。\n"
            "- **新增禁用与定量条款**：船舶防污漆严禁添加西布曲尼（28159-98-0）；明确甲醇（≤ 0.3%）、APEO、邻苯二甲酸酯、多环芳烃及可溶性重金属限量。\n"
        )
        new_md = (old_md + gb2025_section).replace("·", " ")
        src_path.write_text(new_md, encoding="utf-8", newline="\n")
        if pack["regulation"].get("source_documents"):
            pack["regulation"]["source_documents"][0]["content_markdown"] = new_md
            pack["regulation"]["source_documents"][0]["official_ref"] = (
                "GB 30981.1-2025, GB 30981.2-2025, GB 33372-2020, GB 38507-2020"
            )

    raw_json = json.dumps(pack, ensure_ascii=False, indent=2).replace("·", " ")
    pack_path.write_text(raw_json + "\n", encoding="utf-8", newline="\n")
    print(f"  [OK] cn_voc_standards.json upgraded (+{added} GB 30981.2-2025 rules, total={len(pack['rules'])})")


def main():
    zh_map = load_iecsc_zh_map()
    print(f"Loaded {len(zh_map)} IECSC Chinese names.")
    build_ppg_rmir_rsl(zh_map)
    build_chemsec_sin_list(zh_map)
    build_ikea_ios_mat(zh_map)
    build_mattel_hasbro_bv(zh_map)
    build_eu_en71_3()
    upgrade_cn_voc_standards()


if __name__ == "__main__":
    main()
