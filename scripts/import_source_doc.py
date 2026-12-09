#!/usr/bin/env python3
"""Authoritative regulation source document builder and local file importer.

Supports:
1. `--sync-all`: Embed all `schemas/sources/<code_lower>.md` authoritative source documents
   into `schemas/regulations/<code_lower>.json` (`regulation.source_documents`) and update
   `schemas/manifest.json`.
2. `--import-file`: Extract text from a local `.md`, `.txt`, `.docx`, or `.pdf` authoritative
   regulation source file, save it under `schemas/sources/<code_lower>.md`, embed it into the
   corresponding regulation pack, and refresh `schemas/manifest.json`.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REG_DIR = ROOT / "schemas" / "regulations"
SRC_DIR = ROOT / "schemas" / "sources"

SOURCE_DOC_META: dict[str, dict[str, str]] = {
    "EU_ROHS": {
        "doc_id": "eu_rohs_2011_65_eu_authoritative",
        "title": "EU RoHS 指令 2011/65/EU 及 (EU) 2015/863 权威条款、限值与豁免细则",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Directive 2011/65/EU of the European Parliament and of the Council (consolidated with Commission Delegated Directive (EU) 2015/863)",
        "source_url": "https://eur-lex.europa.eu/eli/dir/2011/65/oj",
    },
    "CN_ROHS": {
        "doc_id": "cn_rohs_gbt_26572_authoritative",
        "title": "中国 RoHS（电器电子产品有害物质限制使用管理办法 + GB/T 26572-2011 及第1号修改单）权威条文与判定细则",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN",
        "official_ref": "工信部第32号令 / GB/T 26572-2011（含2024年第1号修改单）/ SJ/T 11364-2024",
        "source_url": "https://openstd.samr.gov.cn/",
    },
    "EU_REACH_SVHC": {
        "doc_id": "eu_reach_svhc_candidate_list_authoritative",
        "title": "EU REACH 法规 (EC) No 1907/2006 第33条/第7(2)条与 SVHC 候选清单（253项）权威合规源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Regulation (EC) No 1907/2006 (REACH) Articles 7(2), 33, 57, 59; ECHA Candidate List of SVHCs (Batch 1-36); Waste Framework Directive Art. 9(1)(i) SCIP",
        "source_url": "https://echa.europa.eu/candidate-list-table",
    },
    "EU_REACH_ANNEX_XVII": {
        "doc_id": "eu_reach_annex_xvii_authoritative",
        "title": "EU REACH 附录 XVII（Regulation (EC) No 1907/2006 Annex XVII）逐条限制条件、限值与豁免权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Regulation (EC) No 1907/2006 Annex XVII (Restrictions on the manufacture, placing on the market and use of certain dangerous substances, mixtures and articles)",
        "source_url": "https://echa.europa.eu/substances-restricted-under-reach",
    },
    "EU_POPS": {
        "doc_id": "eu_pops_2019_1021_authoritative",
        "title": "欧盟持久性有机污染物法规 (EU) 2019/1021（POPs）附录 I 禁令、UTC 限值与特定豁免权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Regulation (EU) 2019/1021 of the European Parliament and of the Council on persistent organic pollutants (consolidated Annex I)",
        "source_url": "https://eur-lex.europa.eu/eli/reg/2019/1021/oj",
    },
    "US_TSCA_PBT": {
        "doc_id": "us_tsca_6h_pbt_40cfr751_authoritative",
        "title": "美国 EPA TSCA Section 6(h) PBT 规则（40 CFR Part 751 Subpart E §§ 751.401–751.413）权威条款源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "40 CFR Part 751 Subpart E (Persistent, Bioaccumulative, and Toxic Chemicals under TSCA Section 6(h))",
        "source_url": "https://www.ecfr.gov/current/title-40/chapter-I/subchapter-R/part-751/subpart-E",
    },
    "US_CA_PROP65": {
        "doc_id": "us_ca_prop65_oehha_authoritative",
        "title": "美国加州第65号提案（Safe Drinking Water and Toxic Enforcement Act of 1986）安全港水平与警示标签权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "California Health & Safety Code §§ 25249.5–25249.14; 27 CCR Article 6 (Clear and Reasonable Warnings); OEHHA Safe Harbor Levels (NSRL/MADL)",
        "source_url": "https://oehha.ca.gov/proposition-65/proposition-65-list",
    },
    "AFPS_GS_PAK": {
        "doc_id": "afps_gs_2019_01_pak_authoritative",
        "title": "德国 AfPS GS 2019:01 PAK 多环芳烃（15项 PAH）产品分类、分级限值与检测判定权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / de / en",
        "official_ref": "AfPS GS 2019:01 PAK (Prüfung und Bewertung von Polyzyklischen Aromatischen Kohlenwasserstoffen (PAK) bei der Zuerkennung des GS-Zeichens)",
        "source_url": "https://www.baua.de/DE/Aufgaben/Geschaeftsfuehrung-von-Ausschuessen/AfPS/pdf/AfPS-GS-2019-01-PAK.html",
    },
    "CN_VOC_STANDARDS": {
        "doc_id": "cn_voc_gb_standards_authoritative",
        "title": "中国强制性涂料/胶粘剂/油墨/清洗剂 VOC 国家标准集群（GB 30981 / GB 38468 / GB 33372 / GB 38507 / GB 18581）权威条款源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN",
        "official_ref": "GB 30981-2020, GB 38468-2019, GB 33372-2020, GB 38507-2020, GB 18581-2020, GB 18582-2020",
        "source_url": "https://openstd.samr.gov.cn/",
    },
    "ZDHC_MRSL": {
        "doc_id": "zdhc_mrsl_v3_1_authoritative",
        "title": "ZDHC MRSL v3.1（纺织、皮革及高分子合成生产限用物质清单）章节限值与符合性验证权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "ZDHC Manufacturing Restricted Substances List (MRSL) Version 3.1 (Chapters 1A–1M)",
        "source_url": "https://mrsl.roadmaptozero.com/",
    },
    "BSBL": {
        "doc_id": "bsbl_chemical_restriction_authoritative",
        "title": "BSBL（行业受控物质基准清单）分组禁用条款、分级限值与适用范围权威源文件",
        "doc_type": "ENTERPRISE_SPEC",
        "language": "zh-CN",
        "official_ref": "BSBL 受控化学物质基准规范（含全面禁用项、分组限量项与豁免说明）",
        "source_url": "",
    },
    "HSF_001": {
        "doc_id": "inventec_hsf_001_authoritative",
        "title": "英业达 HSF-001 企业无有害物质规范（30类管控项、分级限值、无卤与禁止刻意添加细则）权威源文件",
        "doc_type": "ENTERPRISE_SPEC",
        "language": "zh-CN",
        "official_ref": "Inventec HSF-001 Hazardous Substance Free Specification (30 Restricted Substance Categories)",
        "source_url": "",
    },
    "EU_BPR_CLP_BIOCIDES": {
        "doc_id": "eu_bpr_clp_biocides_authoritative",
        "title": "欧盟 BPR (EU) No 528/2012 PT6 水性罐内防腐剂与 CLP (EC) No 1272/2008 致敏阈值权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Regulation (EU) No 528/2012 (BPR) PT6/PT7; Regulation (EC) No 1272/2008 (CLP) Annex VI incl. ATP 21",
        "source_url": "https://echa.europa.eu/information-on-chemicals/biocidal-active-substances",
    },
    "EU_VOC_2004_42": {
        "doc_id": "eu_voc_2004_42_ec_authoritative",
        "title": "欧盟装饰与修补涂料 VOC 指令 Directive 2004/42/EC 附录 II 权威限值源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Directive 2004/42/EC of the European Parliament and of the Council (Annex II Phase II)",
        "source_url": "https://eur-lex.europa.eu/eli/dir/2004/42/oj",
    },
    "US_VOC_EPA_SCAQMD": {
        "doc_id": "us_voc_epa_scaqmd_authoritative",
        "title": "美国 EPA 40 CFR Part 59 与加州 SCAQMD Rule 1113/1168 水性涂料与胶粘剂 VOC 权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "40 CFR Part 59 Subpart D; SCAQMD Rule 1113 (Architectural Coatings) & Rule 1168 (Adhesives & Sealants)",
        "source_url": "https://www.aqmd.gov/home/rules-compliance/rules/scaqmd-rule-book",
    },
    "CA_CEPA_PROHIBITION": {
        "doc_id": "ca_cepa_prohibition_authoritative",
        "title": "加拿大 CEPA 禁用特定有毒物质法规（SOR/2012-285 及 2025 修订案）权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "Canada CEPA 1999 — Prohibition of Certain Toxic Substances Regulations (SOR/2012-285 & 2025 Amendments)",
        "source_url": "https://laws-lois.justice.gc.ca/eng/regulations/SOR-2012-285/",
    },
    "ME_GCC_SASO_CHEMICALS": {
        "doc_id": "me_gcc_saso_chemicals_authoritative",
        "title": "中东 GCC / 沙特 SASO 涂料含铅 90 ppm 禁令、VOC 与 SASO RoHS 权威法规源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en / ar",
        "official_ref": "GSO 2530 / SASO 2629 (Lead in Paints ≤ 90 ppm); Saudi SASO RoHS Technical Regulation (2021); UAE ECAS",
        "source_url": "https://www.saso.gov.sa/",
    },
    "AF_PAINT_CHEMICALS": {
        "doc_id": "af_paint_chemicals_authoritative",
        "title": "非洲核心市场（东非 EAC EAS 847/848、南非 SANS、尼日利亚 SON）涂料含铅 90 ppm 与化学品法规权威源文件",
        "doc_type": "OFFICIAL_TEXT",
        "language": "zh-CN / en",
        "official_ref": "EAS 847 / EAS 848 (Kenya KEBS / EAC); South Africa Hazardous Substances Act (90 ppm Lead); Nigeria SON NIS 269 / SONCAP",
        "source_url": "https://www.unep.org/explore-topics/chemicals-waste/what-we-do/emerging-issues/global-alliance-eliminate-lead-paint",
    },
}


def extract_text_from_file(path: Path) -> str:
    suffix = path.suffix.lower()
    if suffix in (".md", ".txt", ".csv", ".tsv", ".json"):
        return path.read_text(encoding="utf-8")
    if suffix == ".docx":
        with zipfile.ZipFile(path, "r") as zf:
            xml_bytes = zf.read("word/document.xml")
        root = ET.fromstring(xml_bytes)
        ns = {"w": "http://schemas.openxmlformats.org/wordprocessingml/2006/main"}
        lines = []
        for p in root.findall(".//w:p", ns):
            texts = [t.text for t in p.findall(".//w:t", ns) if t.text]
            if texts:
                lines.append("".join(texts))
        return "\n\n".join(lines)
    if suffix == ".pdf":
        try:
            import pypdf  # type: ignore

            reader = pypdf.PdfReader(str(path))
            return "\n\n".join((page.extract_text() or "").strip() for page in reader.pages)
        except ImportError:
            try:
                import fitz  # type: ignore

                doc = fitz.open(str(path))
                return "\n\n".join(page.get_text("text").strip() for page in doc)
            except ImportError as exc:
                raise RuntimeError(
                    "PDF extraction requires `pypdf` or `pymupdf` (pip install pypdf)."
                ) from exc
    raise ValueError(f"Unsupported source document format: {suffix}")


def sync_source_doc_into_pack(code: str, md_path: Path, override_meta: dict[str, str] | None = None) -> None:
    pack_path = REG_DIR / f"{code.lower()}.json"
    if not pack_path.is_file():
        raise FileNotFoundError(f"Regulation pack not found: {pack_path}")

    content = md_path.read_text(encoding="utf-8").strip()
    if not content:
        raise ValueError(f"Source document is empty: {md_path}")

    meta = dict(SOURCE_DOC_META.get(code.upper(), {}))
    if override_meta:
        meta.update({k: v for k, v in override_meta.items() if v})

    doc_entry = {
        "doc_id": meta.get("doc_id") or f"{code.lower()}_source_doc",
        "title": meta.get("title") or f"{code} 权威法规源文件",
        "doc_type": meta.get("doc_type") or "OFFICIAL_TEXT",
        "language": meta.get("language") or "zh-CN",
        "official_ref": meta.get("official_ref") or None,
        "source_url": meta.get("source_url") or None,
        "source_path": md_path.relative_to(ROOT).as_posix(),
        "content_markdown": content,
    }

    pack = json.loads(pack_path.read_text(encoding="utf-8"))
    pack["regulation"]["source_documents"] = [doc_entry]
    with pack_path.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(pack, ensure_ascii=False, indent=2) + "\n")


def sync_all() -> int:
    SRC_DIR.mkdir(parents=True, exist_ok=True)
    synced = 0
    for md_path in sorted(SRC_DIR.glob("*.md")):
        code = md_path.stem.upper()
        pack_path = REG_DIR / f"{code.lower()}.json"
        if not pack_path.is_file():
            print(f"SKIP: no matching pack for {md_path.name}")
            continue
        sync_source_doc_into_pack(code, md_path)
        synced += 1
        print(f"Synced {md_path.relative_to(ROOT).as_posix()} -> {pack_path.relative_to(ROOT).as_posix()}")

    import generate_manifest

    manifest = generate_manifest.build_manifest(ROOT)
    manifest_path = ROOT / "schemas" / "manifest.json"
    with manifest_path.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    print(f"DONE: synced {synced} authoritative source documents into regulation packs and updated manifest.json.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Import or sync authoritative regulation source documents.")
    parser.add_argument("--sync-all", action="store_true", help="Sync all schemas/sources/*.md into regulation packs")
    parser.add_argument("--import-file", type=Path, help="Local .md/.txt/.docx/.pdf file to import")
    parser.add_argument("--code", type=str, help="Regulation code (e.g. HSF_001, EU_ROHS)")
    parser.add_argument("--title", type=str, default="", help="Optional custom document title")
    parser.add_argument("--official-ref", type=str, default="", help="Optional official reference citation")
    parser.add_argument(
        "--doc-type",
        type=str,
        default="",
        choices=["", "OFFICIAL_TEXT", "EXEMPTION_SCHEDULE", "GUIDANCE", "TEST_STANDARD", "ENTERPRISE_SPEC"],
    )
    args = parser.parse_args()

    if args.sync_all:
        return sync_all()

    if args.import_file:
        if not args.code:
            print("ERROR: --code is required when using --import-file")
            return 1
        code = args.code.strip().upper()
        text = extract_text_from_file(args.import_file)
        SRC_DIR.mkdir(parents=True, exist_ok=True)
        out_md = SRC_DIR / f"{code.lower()}.md"
        out_md.write_text(text.strip() + "\n", encoding="utf-8", newline="\n")
        sync_source_doc_into_pack(
            code,
            out_md,
            override_meta={
                "title": args.title,
                "official_ref": args.official_ref,
                "doc_type": args.doc_type,
            },
        )
        import generate_manifest

        manifest = generate_manifest.build_manifest(ROOT)
        manifest_path = ROOT / "schemas" / "manifest.json"
        with manifest_path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
