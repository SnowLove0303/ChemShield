#!/usr/bin/env python3
"""
Enrich schemas/catalogs/iecsc_cas_catalog.tsv and local cas_catalog.db
with high-frequency coatings, waterborne resin, solvent, and additive abbreviations.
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

# (cas_no, name_zh, name_en, extra_aliases)
ABBREV_ITEMS = [
    ("111-76-2", "2-丁氧基乙醇", "2-Butoxyethanol", "BCS;乙二醇丁醚;防白水"),
    ("34590-94-8", "二丙二醇甲醚", "Dipropylene glycol methyl ether", "DPM;二丙二醇单甲醚"),
    ("29911-28-2", "二丙二醇丁醚", "Dipropylene glycol n-butyl ether", "DPnB;二丙二醇单丁醚"),
    ("5131-66-8", "丙二醇丁醚", "Propylene glycol n-butyl ether", "PnB;丙二醇单丁醚"),
    ("108-65-6", "丙二醇甲醚醋酸酯", "Propylene glycol methyl ether acetate", "PMA;PGMEA"),
    ("25265-77-4", "2,2,4-三甲基-1,3-戊二醇单异丁酸酯", "2,2,4-Trimethyl-1,3-pentanediol monoisobutyrate", "Texanol;十二碳醇酯;成膜助剂"),
    ("4767-03-7", "2,2-二羟甲基丙酸", "2,2-Bis(hydroxymethyl)propionic acid", "DMPA;亲水扩链剂"),
    ("10097-02-6", "2,2-二羟甲基丁酸", "2,2-Bis(hydroxymethyl)butyric acid", "DMBA;亲水扩链剂"),
    ("4098-71-9", "异佛尔酮二异氰酸酯", "Isophorone diisocyanate", "IPDI"),
    ("822-06-0", "1,6-己二异氰酸酯", "Hexamethylene diisocyanate", "HDI"),
    ("584-84-9", "2,4-甲苯二异氰酸酯", "Toluene-2,4-diisocyanate", "TDI;2,4-TDI"),
    ("101-68-8", "4,4'-二苯基甲烷二异氰酸酯", "4,4'-Methylenediphenyl diisocyanate", "MDI;纯MDI"),
    ("5124-30-1", "二环己基甲烷-4,4'-二异氰酸酯", "4,4'-Methylenebis(cyclohexyl isocyanate)", "HMDI;H12MDI"),
    ("108-01-0", "2-(二甲氨基)乙醇", "2-(Dimethylamino)ethanol", "DMEA;二甲基乙醇胺;N,N-二甲基乙醇胺"),
    ("121-44-8", "三乙胺", "Triethylamine", "TEA;中和剂"),
    ("124-68-5", "2-氨基-2-甲基-1-丙醇", "2-Amino-2-methyl-1-propanol", "AMP-95;AMP95;多功能助剂"),
    ("919-30-2", "3-氨丙基三乙氧基硅烷", "3-Aminopropyltriethoxysilane", "KH-550;KH550;硅烷偶联剂"),
    ("2530-83-8", "3-缩水甘油醚氧基丙基三甲氧基硅烷", "3-Glycidoxypropyltrimethoxysilane", "KH-560;KH560;硅烷偶联剂"),
    ("2530-85-0", "3-甲基丙烯酰氧基丙基三甲氧基硅烷", "3-(Trimethoxysilyl)propyl methacrylate", "KH-570;KH570"),
    ("2768-02-7", "乙烯基三甲氧基硅烷", "Vinyltrimethoxysilane", "A-171;A171;硅烷偶联剂"),
    ("77-58-7", "二月桂酸二丁基锡", "Dibutyltin dilaurate", "DBTDL;T-12;有机锡催化剂"),
    ("2682-20-4", "2-甲基-4-异噻唑啉-3-酮", "2-Methyl-4-isothiazolin-3-one", "MIT;水性防腐剂"),
    ("2634-33-5", "1,2-苯并异噻唑啉-3-酮", "1,2-Benzisothiazolin-3-one", "BIT;罐内防腐剂"),
    ("55965-84-9", "5-氯-2-甲基-4-异噻唑啉-3-酮与2-甲基-4-异噻唑啉-3-酮混合物", "CMIT/MIT (3:1)", "CMIT/MIT;卡松;Kathon"),
    ("15625-89-5", "三羟甲基丙烷三丙烯酸酯", "Trimethylolpropane triacrylate", "TMPTA;UV单体"),
    ("868-77-9", "甲基丙烯酸-2-羟乙酯", "2-Hydroxyethyl methacrylate", "HEMA;羟乙酯"),
    ("80-62-6", "甲基丙烯酸甲酯", "Methyl methacrylate", "MMA"),
    ("141-32-2", "丙烯酸丁酯", "Butyl acrylate", "BA"),
    ("79-10-7", "丙烯酸", "Acrylic acid", "AA"),
    ("79-41-4", "甲基丙烯酸", "Methacrylic acid", "MAA"),
    ("100-42-5", "苯乙烯", "Styrene", "SM"),
    ("872-50-4", "1-甲基-2-吡咯烷酮", "N-Methyl-2-pyrrolidone", "NMP;N-甲基吡咯烷酮"),
    ("68-12-2", "N,N-二甲基甲酰胺", "N,N-Dimethylformamide", "DMF"),
    ("127-19-5", "N,N-二甲基乙酰胺", "N,N-Dimethylacetamide", "DMAC"),
    ("128-37-0", "2,6-二叔丁基-4-甲基苯酚", "Butylated hydroxytoluene", "BHT;抗氧剂264"),
    ("150-76-5", "对羟基苯甲醚", "4-Methoxyphenol", "MEHQ;阻聚剂"),
    ("111-46-6", "二甘醇", "Diethylene glycol", "DEG;二乙二醇"),
    ("112-27-6", "三甘醇", "Triethylene glycol", "TEG;三乙二醇"),
    ("111-40-0", "二乙烯三胺", "Diethylenetriamine", "DETA"),
    ("112-24-3", "三乙烯四胺", "Triethylenetetramine", "TETA"),
    ("107-15-3", "乙二胺", "Ethylenediamine", "EDA"),
    ("9009-54-5", "聚氨酯", "Polyurethane", "PUD;聚氨酯树脂;聚氨酯分散体"),
]


def merge_aliases(old: str, extra: str) -> str:
    parts = []
    seen = set()
    for token in re.split(r"[;；、,，]+", f"{old};{extra}"):
        t = token.strip()
        if t and t.lower() not in seen:
            seen.add(t.lower())
            parts.append(t)
    return ";".join(parts)


def main():
    abbrev_map = {cas: (zh, en, al) for cas, zh, en, al in ABBREV_ITEMS}
    lines = TSV_PATH.read_text(encoding="utf-8").splitlines()
    found = set()
    out_lines = []
    updated_count = 0

    for line in lines:
        if not line.strip():
            continue
        cols = line.split("\t")
        while len(cols) < 5:
            cols.append("")
        cas = cols[0].strip()
        if cas in abbrev_map:
            found.add(cas)
            zh, en, extra_al = abbrev_map[cas]
            if not cols[1].strip():
                cols[1] = zh
            if not cols[2].strip():
                cols[2] = en
            merged = merge_aliases(cols[3], extra_al)
            if merged != cols[3]:
                cols[3] = merged
                updated_count += 1
            if not cols[4].strip():
                cols[4] = "IECSC"
        out_lines.append("\t".join(cols[:5]))

    added_count = 0
    for cas, zh, en, al in ABBREV_ITEMS:
        if cas not in found:
            out_lines.append(f"{cas}\t{zh}\t{en}\t{al}\tIECSC")
            added_count += 1

    TSV_PATH.write_text("\n".join(out_lines) + "\n", encoding="utf-8", newline="\n")
    print(f"Updated {updated_count} aliases and added {added_count} entries in {TSV_PATH.name}")

    for db_path in LOCAL_DBS:
        if not db_path.is_file():
            continue
        conn = sqlite3.connect(db_path)
        cur = conn.cursor()
        for cas, zh, en, extra_al in ABBREV_ITEMS:
            row = cur.execute("SELECT aliases_zh FROM cas_catalog WHERE cas_no=?", (cas,)).fetchone()
            merged = merge_aliases(row[0] if row and row[0] else "", extra_al)
            cur.execute(
                """
                INSERT INTO cas_catalog (cas_no, name_zh, name_en, aliases_zh, source)
                VALUES (?, ?, ?, ?, 'IECSC')
                ON CONFLICT(cas_no) DO UPDATE SET
                  name_zh = COALESCE(cas_catalog.name_zh, excluded.name_zh),
                  name_en = COALESCE(cas_catalog.name_en, excluded.name_en),
                  aliases_zh = excluded.aliases_zh
                """,
                (cas, zh, en, merged),
            )
        conn.commit()
        conn.close()
        print(f"Synced abbreviations to {db_path}")


if __name__ == "__main__":
    main()
