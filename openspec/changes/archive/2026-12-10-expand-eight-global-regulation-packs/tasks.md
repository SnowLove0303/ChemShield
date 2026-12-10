# Tasks: Expand Regulation Library with 8 Global, Regional & Key-Account Packs

- [x] 1. Research 2025–2026 official specs for all 8 regulations and create OpenSpec.
- [x] 2. Implement `scripts/build_eight_global_packs.py` and generate all 8 L1 JSON packs + 8 authoritative Markdown source docs.
- [x] 3. Regenerate `schemas/manifest.json` (LF verified), run `scripts/check_pack_readability.py` (0 violations), and confirm `DOT_COUNT=0`.
- [x] 4. Add Rust integration test in `src-tauri/tests/regulation_pack_tests.rs` and verify `cargo clippy --all-targets -- -D warnings` + `cargo test` (43/43).
- [x] 5. Archive OpenSpec, validate strictly, push to `main`, sync all 8 packs into local `AppData` & `output` `compliance.db` (31 total), and rebuild & swap-install `output/ChemShield.exe`.
