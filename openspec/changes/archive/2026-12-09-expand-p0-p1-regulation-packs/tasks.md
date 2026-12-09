# Tasks: Expand Regulation Library with P0 & P1 Authoritative Packs

- [x] 1. Create OpenSpec change and inspect pack schema & source documents.
- [x] 2. Extract authoritative rules from `PPG RMIR`, `SIN List` (incl. 2025-2026 updates), `IKEA IOS-MAT` PDFs, `GB 30981.2-2025.pdf`, `Mattel/Hasbro DOC`, and `EN 71-3:2019+A2:2024`.
- [x] 3. Generate the 5 new L1 JSON packs, upgrade `CN_VOC_STANDARDS`, write 6 authoritative `schemas/sources/*.md` docs, update `schemas/manifest.json`, and rebuild `compliance.db`.
- [x] 4. Add Rust integration test, run full verification (`cargo test`, `cargo clippy`, `openspec validate --all --strict`, `DOT_COUNT=0`), archive OpenSpec, push to `main`, and replace-install local `output/ChemShield.exe`.
