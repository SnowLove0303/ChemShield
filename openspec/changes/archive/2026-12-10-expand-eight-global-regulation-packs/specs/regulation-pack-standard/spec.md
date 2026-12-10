## ADDED Requirements

### Requirement: 31-Regulation Global, Regional and Key-Account Compliance Library
The bundled L1 regulation library SHALL include 31 authoritative regulation packs adding `GADSL`, `SONY_SS00259`, `EU_PPWR_PACKAGING`, `CN_GB4806_10_FCM`, `US_CPSIA_ASTM_F963`, `OEKO_TEX_STANDARD_100`, `CN_NEW_POLLUTANTS`, and `JP_CSCL_KR_KREACH`, each aligned to 2025–2026 official revisions with verified CAS check-digits, concrete numeric/ban limits, and an authoritative Markdown source document under `schemas/sources/`.

#### Scenario: Importing and evaluating all 8 newly added 2025–2026 packs
- **WHEN** `import_packs` loads the 8 new global/regional/key-account packs into SQLite
- **THEN** all 8 packs import idempotently with their authoritative source docs and accurately evaluate 2025–2026 thresholds (including EU PPWR 25 ppb PFAS, OEKO-TEX 10 ppm BPA, GB 4806.10-2025 PAA 0.01 ppm, ASTM F963-23 90 ppm lead, Sony SS-00259 24th Ed, and Japan CSCL UV-328/Dechlorane Plus bans).
