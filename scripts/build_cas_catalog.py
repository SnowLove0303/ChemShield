#!/usr/bin/env python3
"""
Build enriched L1 offline CAS catalog (`schemas/catalogs/iecsc_cas_catalog.tsv`)
and optionally pre-seed `output/cas_catalog.db`.

Sources:
1. MIT-licensed LeoLiu9412/iecsc JSON dump (`chemical-substance-table.json`)
   providing canonical IECSC `name_cn`, `name_en`, and 6,132 `synonym_cn` entries.
2. CC0 Wikidata SPARQL extract (`wdt:P231` CAS -> Chinese labels/altLabels)
   adding Simplified Chinese common names and standard abbreviations (`NMP`, etc.).
"""

from __future__ import annotations

import argparse
import json
import re
import sqlite3
import zipfile
from pathlib import Path

CAS_RE = re.compile(r"^\d{2,7}-\d{2}-\d$")
ACRONYM_RE = re.compile(r"^[A-Z]{2,6}$")
TRAD_LEVEL2 = set("醯為並與無製劑類鹼體單雙環鹽鄰對異雜氣氫矽鈉鈣鉀鎂鋁鋅鉻鎳鐵銅銀錫鉛鋇鋰")
TRAILING_NOISE_SUFFIXES = ("毒性", "条", "条目")


def normalize_cas(raw: str) -> str | None:
    s = raw.strip().translate(str.maketrans("０１２３４５６７８９－—–", "0123456789---"))
    if not CAS_RE.match(s):
        return None
    parts = s.split("-")
    digits = parts[0] + parts[1]
    check = sum(int(ch) * (idx + 1) for idx, ch in enumerate(reversed(digits))) % 10
    if check != int(parts[2]):
        return None
    return s


def is_simplified_clean(text: str) -> bool:
    s = text.strip()
    if not s or len(s) > 120:
        return False
    if CAS_RE.match(s):
        return False
    if any(sep in s for sep in ("\t", "\r", "\n", "；", "|")):
        return False
    for suffix in TRAILING_NOISE_SUFFIXES:
        if s.endswith(suffix):
            return False
    for ch in s:
        if ch in TRAD_LEVEL2:
            return False
        o = ord(ch)
        if 0x4E00 <= o <= 0x9FFF:
            try:
                ch.encode("gb2312")
            except UnicodeEncodeError:
                return False
    return True


def clean_field(text: str) -> str:
    return re.sub(r"[\t\r\n]+", " ", text).strip()


def build_tsv(
    iecsc_zip: Path,
    wikidata_json: Path | None,
    out_tsv: Path,
) -> dict[str, int]:
    with zipfile.ZipFile(iecsc_zip) as zf:
        raw_iecsc = json.loads(zf.read("chemical-substance-table.json"))

    wd_map: dict[str, dict] = {}
    if wikidata_json and wikidata_json.is_file():
        wd_map = json.loads(wikidata_json.read_text(encoding="utf-8"))

    catalog: dict[str, dict] = {}

    for item in raw_iecsc:
        rec = item.get("record") or {}
        cas = normalize_cas(rec.get("cas") or "")
        if not cas or cas in catalog:
            continue
        name_zh = clean_field(rec.get("name_cn") or "")
        name_en = clean_field(rec.get("name_en") or "")
        if not name_zh and not name_en:
            continue
        syns = [clean_field(s) for s in (rec.get("synonym_cn") or []) if clean_field(s)]
        catalog[cas] = {
            "name_zh": name_zh,
            "name_en": name_en,
            "aliases": syns,
            "source": "IECSC",
        }

    enriched_iecsc_aliases = 0
    added_wikidata_only = 0

    for cas_raw, wrec in wd_map.items():
        cas = normalize_cas(cas_raw)
        if not cas:
            continue
        lbl_candidates = [
            clean_field(s)
            for s in (wrec.get("zh_cn") or []) + (wrec.get("zh") or [])
            if is_simplified_clean(s)
        ]
        alt_cn_candidates = [
            clean_field(s)
            for s in (wrec.get("alt_cn") or [])
            if is_simplified_clean(s)
        ]
        abbr_candidates = [
            clean_field(s)
            for s in (wrec.get("alt_zh") or [])
            if ACRONYM_RE.match(s.strip())
        ]

        if cas in catalog:
            entry = catalog[cas]
            existing = set(entry["aliases"])
            main_zh = entry["name_zh"]
            before = len(entry["aliases"])
            for cand in lbl_candidates + alt_cn_candidates + abbr_candidates:
                if cand and cand != main_zh and cand not in existing and "；" not in cand and "|" not in cand:
                    entry["aliases"].append(cand)
                    existing.add(cand)
            if len(entry["aliases"]) > before:
                enriched_iecsc_aliases += 1
        elif lbl_candidates:
            main_zh = lbl_candidates[0]
            aliases = []
            seen = {main_zh}
            for cand in lbl_candidates[1:] + alt_cn_candidates + abbr_candidates:
                if cand and cand not in seen and "；" not in cand and "|" not in cand:
                    aliases.append(cand)
                    seen.add(cand)
            catalog[cas] = {
                "name_zh": main_zh,
                "name_en": "",
                "aliases": aliases,
                "source": "WIKIDATA",
            }
            added_wikidata_only += 1

    out_tsv.parent.mkdir(parents=True, exist_ok=True)
    with_aliases = 0
    with out_tsv.open("w", encoding="utf-8", newline="\n") as fh:
        for cas in sorted(catalog):
            entry = catalog[cas]
            main_zh = entry["name_zh"]
            deduped_aliases = []
            seen = {main_zh}
            for al in entry["aliases"]:
                clean_al = al.replace("；", ";").strip()
                if clean_al and clean_al not in seen:
                    deduped_aliases.append(clean_al)
                    seen.add(clean_al)
            if deduped_aliases:
                with_aliases += 1
            aliases_col = "；".join(deduped_aliases)
            fh.write(f"{cas}\t{main_zh}\t{entry['name_en']}\t{aliases_col}\t{entry['source']}\n")

    return {
        "total_rows": len(catalog),
        "with_aliases": with_aliases,
        "enriched_iecsc_aliases": enriched_iecsc_aliases,
        "added_wikidata_only": added_wikidata_only,
    }


def rebuild_sqlite_catalog(tsv_path: Path, db_path: Path) -> int:
    db_path.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(db_path)
    try:
        conn.execute(
            """
            CREATE TABLE IF NOT EXISTS cas_catalog (
                cas_no TEXT PRIMARY KEY NOT NULL,
                name_zh TEXT,
                name_en TEXT,
                aliases_zh TEXT,
                source TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'))
            )
            """
        )
        cols = {row[1] for row in conn.execute("PRAGMA table_info(cas_catalog)")}
        if "aliases_zh" not in cols:
            conn.execute("ALTER TABLE cas_catalog ADD COLUMN aliases_zh TEXT")

        rows = []
        with tsv_path.open("r", encoding="utf-8") as fh:
            for line in fh:
                parts = line.rstrip("\r\n").split("\t")
                if len(parts) < 3:
                    continue
                cas_no = parts[0].strip()
                name_zh = parts[1].strip() or None
                name_en = parts[2].strip() or None
                aliases_zh = parts[3].strip() if len(parts) > 3 and parts[3].strip() else None
                source = parts[4].strip() if len(parts) > 4 and parts[4].strip() else "IECSC"
                rows.append((cas_no, name_zh, name_en, aliases_zh, source))

        with conn:
            conn.executemany(
                """
                INSERT INTO cas_catalog (cas_no, name_zh, name_en, aliases_zh, source)
                VALUES (?, ?, ?, ?, ?)
                ON CONFLICT(cas_no) DO UPDATE SET
                  name_zh = CASE
                    WHEN cas_catalog.source = 'MANUAL' THEN cas_catalog.name_zh
                    ELSE COALESCE(excluded.name_zh, cas_catalog.name_zh)
                  END,
                  name_en = COALESCE(excluded.name_en, cas_catalog.name_en),
                  aliases_zh = COALESCE(excluded.aliases_zh, cas_catalog.aliases_zh),
                  source = CASE
                    WHEN cas_catalog.source = 'MANUAL' THEN cas_catalog.source
                    ELSE excluded.source
                  END
                """,
                rows,
            )
        return len(rows)
    finally:
        conn.close()


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--iecsc-zip", type=Path)
    parser.add_argument("--wikidata-json", type=Path)
    parser.add_argument("--tsv", "--out-tsv", dest="out_tsv", type=Path, default=Path("schemas/catalogs/iecsc_cas_catalog.tsv"))
    parser.add_argument("--db", "--out-db", dest="out_db", type=Path)
    args = parser.parse_args()

    if args.iecsc_zip:
        stats = build_tsv(args.iecsc_zip, args.wikidata_json, args.out_tsv)
        print("TSV stats:", stats)
    elif not args.out_db:
        parser.error("either --iecsc-zip or --db/--out-db must be supplied")
    if args.out_db:
        seeded = rebuild_sqlite_catalog(args.out_tsv, args.out_db)
        print(f"DB updated ({args.out_db}): {seeded} rows synced")


if __name__ == "__main__":
    main()
