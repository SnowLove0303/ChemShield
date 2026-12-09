#!/usr/bin/env python3
"""
Backfill common waterborne coating, polymer, resin, and additive CAS numbers
missing from China's IECSC 2013 catalog into schemas/catalogs/iecsc_cas_catalog.tsv
and sync them into local cas_catalog.db instances without overwriting MANUAL entries.
"""

import re
import sqlite3
from pathlib import Path

REPO_ROOT = Path(r"F:\项目\通用级法律法规系统")
TSV_PATH = REPO_ROOT / "schemas" / "catalogs" / "iecsc_cas_catalog.tsv"
LOCAL_DBS = [
    Path(r"C:\Users\Administrator\AppData\Local\com.universal.compliance.shell\cas_catalog.db"),
    REPO_ROOT / "output" / "cas_catalog.db",
]

# (cas_no, name_zh, name_en, aliases_zh)
POLYMER_CANDIDATES = [
    ("9009-54-5", "聚氨酯", "Polyurethane", "聚氨酯树脂;聚氨酯分散体;PUD"),
    ("9003-01-4", "聚丙烯酸", "Polyacrylic acid", "PAA;丙烯酸均聚物"),
    ("9003-04-7", "聚丙烯酸钠", "Sodium polyacrylate", "丙烯酸钠均聚物;分散剂"),
    ("9003-20-7", "聚醋酸乙烯酯", "Polyvinyl acetate", "PVAc;白乳胶主树脂"),
    ("9002-88-4", "聚乙烯", "Polyethylene", "PE;聚乙烯蜡"),
    ("9002-89-5", "聚乙烯醇", "Polyvinyl alcohol", "PVA"),
    ("9002-84-0", "聚四氟乙烯", "Polytetrafluoroethylene", "PTFE;特氟龙微粉"),
    ("9003-07-0", "聚丙烯", "Polypropylene", "PP"),
    ("9003-53-6", "聚苯乙烯", "Polystyrene", "PS"),
    ("9003-22-9", "氯乙烯-醋酸乙烯酯共聚物", "Vinyl chloride-vinyl acetate copolymer", "氯醋树脂"),
    ("25038-59-9", "聚对苯二甲酸乙二醇酯", "Polyethylene terephthalate", "PET;聚酯"),
    ("25038-54-4", "聚酰胺-6", "Polyamide 6", "尼龙6;PA6"),
    ("9011-14-7", "聚甲基丙烯酸甲酯", "Polymethyl methacrylate", "PMMA;有机玻璃"),
    ("9003-11-6", "聚氧乙烯聚氧丙烯醚嵌段共聚物", "Poloxamer", "聚醚多元醇;润湿消泡剂"),
    ("25322-68-3", "聚乙二醇", "Polyethylene glycol", "PEG"),
    ("25322-69-4", "聚丙二醇", "Polypropylene glycol", "PPG"),
    ("9004-32-4", "羧甲基纤维素钠", "Sodium carboxymethyl cellulose", "CMC;增稠剂"),
    ("9004-62-0", "羟乙基纤维素", "Hydroxyethyl cellulose", "HEC;水性增稠剂"),
    ("9004-65-3", "羟丙基甲基纤维素", "Hydroxypropyl methylcellulose", "HPMC;纤维素醚"),
    ("63148-62-9", "聚二甲基硅氧烷", "Polydimethylsiloxane", "二甲基硅油;PDMS;消泡剂"),
    ("68037-59-2", "含氢聚二甲基硅氧烷", "Methylhydrosiloxane-dimethylsiloxane copolymer", "含氢硅油"),
    ("9003-05-8", "聚丙烯酰胺", "Polyacrylamide", "PAM"),
    ("25085-34-1", "苯乙烯-丙烯酸共聚物", "Styrene-acrylic acid copolymer", "苯丙乳液;苯丙树脂"),
    ("25767-47-9", "苯乙烯-丙烯酸丁酯共聚物", "Styrene-butyl acrylate copolymer", "苯丙乳液"),
    ("25852-37-3", "甲基丙烯酸甲酯-丙烯酸丁酯共聚物", "Methyl methacrylate-butyl acrylate copolymer", "纯丙乳液"),
    ("9010-98-4", "聚氯丁二烯", "Polychloroprene", "氯丁橡胶;CR"),
    ("9006-04-6", "天然橡胶", "Natural rubber", "NR;天然胶乳"),
    ("9003-55-8", "丁苯橡胶", "Styrene-butadiene rubber", "SBR;丁苯胶乳"),
    ("24937-78-8", "乙烯-醋酸乙烯酯共聚物", "Ethylene-vinyl acetate copolymer", "EVA乳液;VAE乳液"),
    ("25036-25-3", "双酚A型环氧树脂", "Bisphenol A epoxy resin", "固态环氧树脂"),
    ("25068-38-6", "双酚A二缩水甘油醚环氧树脂", "Bisphenol A diglycidyl ether resin", "液态环氧树脂;E-44;E-51"),
    ("9003-35-4", "酚醛树脂", "Phenol-formaldehyde resin", "PF树脂"),
    ("9003-08-1", "三聚氰胺甲醛树脂", "Melamine-formaldehyde resin", "氨基树脂;蜜胺树脂"),
    ("9011-05-6", "脲醛树脂", "Urea-formaldehyde resin", "UF树脂"),
    ("9003-36-5", "双酚F型环氧树脂", "Bisphenol F epoxy resin", "BPF环氧树脂"),
    ("9002-86-2", "聚氯乙烯", "Polyvinyl chloride", "PVC"),
    ("9003-13-8", "聚丙二醇单丁醚", "Polypropylene glycol monobutyl ether", "水性消泡剂/成膜助剂"),
    ("9003-29-6", "聚丁烯", "Polybutene", "聚异丁烯"),
    ("25085-02-3", "丙烯酰胺-丙烯酸钠共聚物", "Acrylamide-sodium acrylate copolymer", "水性增稠剂"),
    ("25133-97-5", "丙烯酸-丙烯酸乙酯-甲基丙烯酸甲酯共聚物", "Acrylates copolymer", "纯丙树脂"),
    ("25035-69-2", "丙烯酸-丙烯酸丁酯-甲基丙烯酸甲酯共聚物", "Butyl acrylate-methyl methacrylate-methacrylic acid copolymer", "纯丙乳液"),
    ("68441-17-8", "氧化聚乙烯蜡", "Oxidized polyethylene wax", "OPE蜡;水性蜡乳液"),
]


def is_valid_cas(cas: str) -> bool:
    m = re.fullmatch(r"([1-9]\d{1,6})-(\d{2})-(\d)", cas.strip())
    if not m:
        return False
    digits = m.group(1) + m.group(2)
    check = int(m.group(3))
    return (sum(int(c) * (i + 1) for i, c in enumerate(reversed(digits))) % 10) == check


def main():
    existing: set[str] = set()
    raw_lines = TSV_PATH.read_text(encoding="utf-8").splitlines()
    for line in raw_lines:
        if line.strip():
            existing.add(line.split("\t", 1)[0].strip())

    to_add = []
    for cas, zh, en, aliases in POLYMER_CANDIDATES:
        assert is_valid_cas(cas), f"Invalid CAS checksum: {cas}"
        if cas not in existing:
            to_add.append((cas, zh, en, aliases))
            existing.add(cas)

    if to_add:
        with TSV_PATH.open("a", encoding="utf-8", newline="\n") as f:
            if raw_lines and not TSV_PATH.read_text(encoding="utf-8").endswith("\n"):
                f.write("\n")
            for cas, zh, en, aliases in to_add:
                f.write(f"{cas}\t{zh}\t{en}\t{aliases}\tIECSC\n")
    print(f"Appended {len(to_add)} new polymer/coating CAS entries to {TSV_PATH.name} (total={len(existing)})")
    for cas, zh, _, _ in to_add[:10]:
        print(f"  + {cas} -> {zh}")

    # Sync directly into local cas_catalog.db instances without overwriting MANUAL
    for db_path in LOCAL_DBS:
        if not db_path.is_file():
            continue
        conn = sqlite3.connect(db_path)
        cur = conn.cursor()
        for cas, zh, en, aliases in POLYMER_CANDIDATES:
            cur.execute(
                """
                INSERT INTO cas_catalog (cas_no, name_zh, name_en, aliases_zh, source)
                VALUES (?, ?, ?, ?, 'IECSC')
                ON CONFLICT(cas_no) DO UPDATE SET
                  name_zh = COALESCE(cas_catalog.name_zh, excluded.name_zh),
                  name_en = COALESCE(cas_catalog.name_en, excluded.name_en),
                  aliases_zh = COALESCE(NULLIF(TRIM(cas_catalog.aliases_zh), ''), excluded.aliases_zh)
                """,
                (cas, zh, en, aliases),
            )
        conn.commit()
        cnt = cur.execute("SELECT COUNT(*) FROM cas_catalog WHERE cas_no='9009-54-5'").fetchone()[0]
        conn.close()
        print(f"Synced {db_path} (9009-54-5 present={cnt})")


if __name__ == "__main__":
    main()
