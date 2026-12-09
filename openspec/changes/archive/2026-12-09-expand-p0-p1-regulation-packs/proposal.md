# Proposal: Expand Regulation Library with P0 & P1 Authoritative Packs

## Why
The user's enterprise compliance archive contains 5 high-value, structured CAS-checkable regulatory & customer standards not yet bundled in ChemShield, plus the newly effective Chinese mandatory standard `GB 30981.2-2025` (effective 2026-06-01, replacing 5 legacy Chinese coating standards).

## What Changes
1. Add 5 new L1 regulation packs + authoritative Markdown source docs (`schemas/sources/*.md`):
   - `PPG_RMIR_RSL`: PPG Global Declarable & Restricted Substances List (1,500+ CAS with numeric dry-film/wet thresholds and families).
   - `CHEMSEC_SIN_LIST`: ChemSec Substitute It Now (SIN) List (1,360+ CAS including 2025–2026 CMR/PMT/ATP23 additions & 416 PFAS tagging).
   - `IKEA_IOS_MAT`: IKEA Chemical Requirements for Coatings, Surface Treatments, Children & Food-Contact (`IOS-MAT-0207 v7`, `IOS-MAT-0195 v5`, `IOS-MAT-0054 v15`, `IOS-MAT-0126 v3`, `IOS-MAT-0221 v2`, `IOS-PRG-0027 v6`).
   - `MATTEL_HASBRO_BV`: Mattel (`QSOP 3600/3610/3621`) & Hasbro (`SRS-018/046/082`) Toy & Ink Restricted Substances (2026).
   - `EU_EN71_3`: EU Toy Safety `EN 71-3:2019+A2:2024` 19 Migratable Elements (Category III exact limits + representative element/compound CAS mappings).
2. Upgrade `CN_VOC_STANDARDS` with `GB 30981.2-2025` (mandatory industrial coatings hazardous substance limits effective 2026-06-01, including SVOC, auxiliary materials, benzene/glycol ethers/APEO/phthalates/soluble metals/antifouling biocides) and update `schemas/sources/CN_VOC_STANDARDS.md`.
3. Refresh `schemas/manifest.json`, re-import bundled `compliance.db`, add integration test coverage, and swap-install local `output/ChemShield.exe`.
