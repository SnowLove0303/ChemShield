# Change: Expand 4 WeChat-Derived Compliance Packs & 2 Incremental Pack Upgrades

## Why
Audit of the user's real-world customer compliance archive (55 files including Beixin Carpoly raw material standards, AkzoNobel TRAQ 2024 v11.0, Nippon Paint HSE V4.1, Huirui Self Declaration VRM-08A, and SGS SVHC 254 report) identified 4 high-frequency regulatory frameworks not yet covered in ChemShield's 31 bundled packs, plus 2 exact incremental substance gaps in existing packs (`IKEA_IOS_MAT` and `EU_REACH_SVHC`).

## What Changes
- **4 New L1 Regulation Packs & Authoritative Source Docs** (expanding 31 → 35 bundled regulations, zero L2 core or SQLite schema changes):
  1. `CN_HJ_ECOLABEL_COATINGS` — 中国环境标志（十环认证）涂料与胶粘剂标准（`HJ 2537-2014` 水性涂料、`HJ/T 414-2007` 木器涂料、`HJ 2541-2016` 胶粘剂）
  2. `CN_CONTROLLED_CHEMICALS_THREE_LISTS` — 中国危险与重点管制化学品三清单（易制毒化学品目录、易制爆危险化学品名录、中国严格限制的有毒化学品名录）
  3. `US_EU_FCM_COATINGS` — 欧美食品接触涂层与胶粘剂法规（美国 `FDA 21 CFR 175.300/175.105/176.170`、欧盟 `(EU) No 10/2011`、`(EU) 2024/3190` 双酚禁令与瑞士 `SR 817.023.21`）
  4. `TW_TCCSCA_CONTROLLED` — 中国台湾地区毒性及关注化学物质列管清单（TCCSCA 第 1–4 类毒化物与 2025–2026 PFAS 关注化学物质）
- **2 Incremental Upgrades to Existing L1 Packs**:
  1. `IKEA_IOS_MAT` — Add `IOS-MAT-0207` 2026-08 amendment items: `111-76-2` (2-butoxyethanol, prohibited) and `15625-89-5` (TMPTA, ≤ 10000 ppm / 1%).
  2. `EU_REACH_SVHC` — Add SGS 254th potential SVHC item `108-46-3` (间苯二酚 / Resorcinol, `< 1000 ppm` potential SVHC warning) with clear status note in both JSON and `schemas/sources/eu_reach_svhc.md`.
- **Manifest, Readability & Rust Integration Tests**:
  - Regenerate and verify `schemas/manifest.json` (35 regulations, 35 source docs, LF-normalized).
  - Verify `scripts/check_pack_readability.py` passes with 0 violations across all 35 packs.
  - Add Rust integration test verifying idempotent import and exact evaluation of all 4 new packs + 2 upgrades.

## Impact
- Affected specs: `regulation-pack-standard`
- Affected files: L1 data under `schemas/regulations/*.json`, `schemas/sources/*.md`, `schemas/manifest.json`, generator script `scripts/build_four_wechat_packs.py`, and integration test `src-tauri/tests/regulation_pack_tests.rs`.
- Zero L2 engine (`src-tauri/src/core/`) or SQLite DDL (`schema.sql`) mutations.
