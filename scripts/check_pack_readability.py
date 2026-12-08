#!/usr/bin/env python3
"""
L2 Static Readability Guard for L1 regulation JSON packs.
Fails if any profile field, group name_zh, or rule scope retains:
  1. Pipe concatenation (`|`) or machine middot separators (`·`)
  2. Internal CSV/PDF migration notes or row numbers (`继承`, `#92`, `原文件`, etc.)
  3. Untranslated English scenario/method words (`Textiles`, `Usage ban`, `Annex`, `Entry`, `ISO `, etc.)
  4. Opaque regulatory acronyms (`DNEL`, `ELOC`, `CCA`, `前体物`, `BLACKLIST`, etc.)
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

FORBIDDEN_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("machine_pipe", re.compile(r"\|")),
    ("machine_middot", re.compile(r"·")),
    (
        "migration_lineage",
        re.compile(
            r"继承|原文件|源表|内容延续|第16页|同上|脚注|补录|占位|伪造|家族代表|父级|"
            r"单一物质列于|类目基准|沿用所属族限值|本品档|总限档|#\d+"
        ),
    ),
    (
        "untranslated_english_or_enum",
        re.compile(
            r"\b(?:Textiles|Down-feather|Polymer|Metal\s+parts|Leather|Usage\s+ban|"
            r"Usage\s+restriction|Goal|Entry|Entries|Annex|Appendix|Article|Index|All|"
            r"Headspace|TEGEWA|CEN/TS|ISO|ASTM|DIN|EPA|GC-MS|GC-FID|GC-ECD|LC-MS|"
            r"LC-DAD|ICP-OES|ICP-MS|BLACKLIST|GROUP_SUM|CONDITIONAL|WHITELIST|"
            r"Hexane:DCM|bluesign®\s+APPROVED)\b|Art\.|METRIC:",
            re.IGNORECASE,
        ),
    ),
    (
        "opaque_jargon",
        re.compile(r"\b(?:DNEL|ELOC|CCA)\b|前体物|同等关注水平危害"),
    ),
    (
        "duplicate_or_spacing_glitch",
        re.compile(r"所有产品所有产品|工人\s+工人|零售禁用（零售|\s+[，；]|[，；]\s+"),
    ),
]


def scan_pack(path: Path) -> list[tuple[str, str, str]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    violations: list[tuple[str, str, str]] = []

    def check_text(loc: str, text: str | None) -> None:
        if not text:
            return
        for rule_name, pat in FORBIDDEN_PATTERNS:
            m = pat.search(text)
            if m:
                violations.append((loc, rule_name, f"{m.group(0)!r} in {text[:80]!r}"))

    profile = data.get("regulation", {}).get("profile") or {}
    for k, v in profile.items():
        if k == "source_ref":
            # source_ref may legitimately cite short official codes like EC 1907/2006; still forbid middots/pipes/jargon.
            check_text(f"profile.{k}", v)
        else:
            check_text(f"profile.{k}", v)

    for g in data.get("groups", []):
        check_text(f"group[{g['code']}]", g.get("name_zh"))

    seen_scopes: set[str] = set()
    for idx, r in enumerate(data.get("rules", [])):
        s = r.get("scope") or ""
        if s in seen_scopes:
            continue
        seen_scopes.add(s)
        check_text(f"rule[{idx}]({r['cas_no']})", s)

    return violations


def main() -> int:
    root = Path(__file__).resolve().parents[1]
    reg_dir = root / "schemas" / "regulations"
    all_violations: list[tuple[str, str, str, str]] = []
    files = sorted(reg_dir.glob("*.json"))
    for p in files:
        for loc, rule_name, detail in scan_pack(p):
            all_violations.append((p.name, loc, rule_name, detail))

    if all_violations:
        print(f"FAIL: {len(all_violations)} readability violation(s) found:")
        for fname, loc, rule_name, detail in all_violations[:40]:
            print(f"  - {fname} {loc} [{rule_name}]: {detail}")
        return 1

    print(f"PASS: Scanned {len(files)} regulation packs, 0 readability violations.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
