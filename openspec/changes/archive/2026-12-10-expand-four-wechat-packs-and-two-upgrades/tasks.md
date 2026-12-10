## 1. L1 Regulation Packs & Source Docs
- [x] 1.1 Research authoritative 2025–2026 substance lists and limits for `CN_HJ_ECOLABEL_COATINGS`, `CN_CONTROLLED_CHEMICALS_THREE_LISTS`, `US_EU_FCM_COATINGS`, `TW_TCCSCA_CONTROLLED`, `IKEA_IOS_MAT` amendment, and `EU_REACH_SVHC` 254th item.
- [x] 1.2 Author `scripts/build_four_wechat_packs.py` and generate all 4 new JSON packs, 4 new Markdown source docs, and 2 incremental pack/source upgrades with CAS check-digit validation.
- [x] 1.3 Regenerate and verify `schemas/manifest.json` (35 regulations, 35 source docs, LF-normalized) and pass `scripts/check_pack_readability.py` (0 violations).

## 2. Verification & Deployment
- [x] 2.1 Add Rust integration test in `src-tauri/tests/regulation_pack_tests.rs` covering all 4 new packs and 2 upgrades; run `cargo clippy --all-targets -- -D warnings` and `cargo test` (44/44 passed).
- [x] 2.2 Archive OpenSpec change, run `openspec validate --all --strict`, commit & push to `origin main`.
- [x] 2.3 Import updated/new packs into both local SQLite databases (35 regulations verified) and relaunch `ChemShield.exe`.
