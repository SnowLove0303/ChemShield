#!/usr/bin/env python3
"""Enrich L1 regulation packs with orthogonal control_type and applicable_tags metadata.

Preserves LF line endings and schema_version='1.0' compatibility.
"""
from __future__ import annotations

import glob
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGS_DIR = ROOT / "schemas" / "regulations"


def infer_reach_xvii_meta(rule: dict) -> tuple[str | None, list[str]]:
    mode = rule.get("rule_mode", "")
    lim = rule.get("limit_value")
    scope = (rule.get("scope") or "").strip()
    tags: list[str] = []

    if "须培训" in scope or "第74条" in scope:
        return "TRAINING_OR_PROCESS", ["audience:industrial", "sector:coating_ink", "sector:adhesive"]

    if "向普通居民零售禁用" in scope or "向公众销售" in scope:
        tags.append("audience:consumer")
    if "穿刺件" in scope or "接触皮肤" in scope or "皮肤/口腔" in scope:
        tags.append("contact:skin_contact")
    if "可入口" in scope or "口腔" in scope or "儿童" in scope or "玩具" in scope or "食品" in scope:
        tags.append("contact:food_or_mouth")
    if "纹身油墨" in scope or "飞碟" in scope or "黏土靶" in scope or "纤维素绝缘" in scope or "气雾剂" in scope:
        tags.append("sector:other_specialized")
    if "防污" in scope or "防腐" in scope or "水处理" in scope or "木材" in scope:
        tags.append("sector:wood_water")
    if "纺织" in scope or "服装" in scope or "鞋类" in scope or "皮革" in scope or "床单" in scope:
        tags.append("sector:textile_leather")
    if "塑料" in scope or "PVC" in scope or "橡胶" in scope:
        tags.append("sector:plastic_rubber")
    if "油漆" in scope or "涂料" in scope or "油墨" in scope:
        if "纹身油墨" not in scope:
            tags.append("sector:coating_ink")
    if "胶粘剂" in scope or "胶" in scope and "橡胶" not in scope:
        tags.append("sector:adhesive")

    # Deduplicate preserving order
    dedup_tags = list(dict.fromkeys(tags))

    if mode == "CONDITIONAL":
        ct = "SCENARIO_BAN" if lim is None or dedup_tags else "TIERED_LIMIT"
        return ct, dedup_tags
    if mode == "BLACKLIST" and lim is None:
        return ("SCENARIO_BAN" if dedup_tags else "BAN"), dedup_tags
    return None, dedup_tags


def enrich_pack(pack: dict) -> tuple[int, int]:
    code = pack["regulation"]["code"]
    ct_count = 0
    tag_count = 0

    for rule in pack["rules"]:
        mode = rule.get("rule_mode", "")
        lim = rule.get("limit_value")
        scope = (rule.get("scope") or "").strip()

        control_type: str | None = None
        tags: list[str] = []

        if code == "US_CA_PROP65":
            control_type = "EXPOSURE_LABEL"
        elif code == "HSF_001":
            control_type = "CUSTOMER_LIST"
        elif code == "EU_REACH_ANNEX_XVII":
            control_type, tags = infer_reach_xvii_meta(rule)
        elif code == "CN_VOC_STANDARDS":
            if mode == "CONDITIONAL":
                control_type = "TIERED_LIMIT"
            tags = ["sector:coating_ink", "sector:adhesive"]
        elif code == "AFPS_GS_PAK":
            if mode == "CONDITIONAL":
                control_type = "TIERED_LIMIT"
            if "长期接触皮肤" in scope or "接触皮肤" in scope:
                tags = ["audience:consumer", "contact:skin_contact"]
        elif code == "ZDHC_MRSL":
            if mode == "CONDITIONAL":
                control_type = "SCENARIO_BAN" if lim is None else "TIERED_LIMIT"
            tags = ["sector:textile_leather"]
        elif code == "BSBL":
            if mode == "CONDITIONAL":
                control_type = "SCENARIO_BAN" if lim is None else "TIERED_LIMIT"
        elif code == "US_TSCA_PBT":
            if mode == "CONDITIONAL":
                control_type = "SCENARIO_BAN" if lim is None else "TIERED_LIMIT"
        elif code == "EU_POPS":
            if mode == "CONDITIONAL":
                control_type = "SCENARIO_BAN"
            elif mode == "BLACKLIST" and lim is None:
                control_type = "BAN"

        if control_type:
            rule["control_type"] = control_type
            ct_count += 1
        else:
            rule.pop("control_type", None)

        if tags:
            rule["applicable_tags"] = tags
            tag_count += 1
        else:
            rule.pop("applicable_tags", None)

    return ct_count, tag_count


def main() -> None:
    total_ct = 0
    total_tags = 0
    for path_str in sorted(glob.glob(str(REGS_DIR / "*.json"))):
        p = Path(path_str)
        pack = json.loads(p.read_text(encoding="utf-8"))
        ct_n, tag_n = enrich_pack(pack)
        total_ct += ct_n
        total_tags += tag_n
        text = json.dumps(pack, ensure_ascii=False, indent=2) + "\n"
        p.write_bytes(text.encode("utf-8"))
        print(f"{pack['regulation']['code']}: control_type={ct_n}, applicable_tags={tag_n}")
    print(f"TOTAL enriched: control_type={total_ct}, applicable_tags={total_tags}")


if __name__ == "__main__":
    main()
