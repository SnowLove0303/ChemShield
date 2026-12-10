# Design: Four WeChat-Derived Regulation Packs & Two Incremental Upgrades

## Architectural Layering (L0–L4 Compliance)
- **L1 Data Only**: All 4 new regulations, 2 incremental pack upgrades, 4 new authoritative Markdown source docs, and 2 updated source docs reside strictly in `schemas/regulations/` and `schemas/sources/`.
- **L2 Core Engine Untouched**: Existing `core::report` evaluation rules (`prohibited`, `max_limit`, `conditional_review`), group-sum aggregation, and 5-table SQLite schema handle all new limits without a single engine branch change.

## Data Integrity & Readability Invariants
1. **Valid CAS Check Digits**: Every rule `cas_no` passes the standard CAS check-digit algorithm in the generator script before serialization.
2. **Natural Chinese Readability & Zero Middle-Dots**: All `scope`, `description`, and `basis` texts use coherent Chinese phrasing with zero `·` middle-dot separators and pass `scripts/check_pack_readability.py` with 0 violations.
3. **LF Line Endings & SHA-256 Parity**: `scripts/generate_manifest.py` enforces LF line endings on all `schemas/**` files so local hashes match GitHub Raw byte-for-byte.
4. **Clear Potential-SVHC Distinction**: `108-46-3` (间苯二酚) is placed in a dedicated `SVHC_POTENTIAL_254` group within `EU_REACH_SVHC` with explicit explanation that it is the SGS 254th potential SVHC warning item alongside ECHA's 253 official entries.
