# Proposal: Primary-Nav Name-to-CAS Lookup Module (Phase 1)

## Why
Users currently rely on ad-hoc web search engines to look up CAS numbers from Chinese chemical names, English names, or coatings industry abbreviations (e.g., `BCS`, `DPM`, `KH-550`, `NMP`, `DMPA`), which is slow, noisy, and disconnected from regulatory screening.

## What Changes
1. Add a new top-level primary navigation module `名称查 CAS` peer to `合规筛查` in `src/App.tsx`.
2. Enrich `schemas/catalogs/iecsc_cas_catalog.tsv` (and local `cas_catalog.db`) with high-frequency waterborne/coatings/resin abbreviations & aliases (`BCS`, `DPM`, `DPnB`, `PMA`, `PGMEA`, `Texanol`, `DMPA`, `IPDI`, `HDI`, `DMEA`, `TEA`, `AMP-95`, `KH-550`, `KH-560`, `DBTDL`, `MIT`, `BIT`, `CMIT`, `TMPTA`, `HEMA`, `MMA`, `BA`, `AA`, `NMP`, `DMF`, `DMAC`, `TEG`, `DEG`, `BHT`, `MEHQ`, `A-171`, etc.).
3. Add fast offline search (`search_cas_by_name` in `src-tauri/src/infra/db/catalog.rs` + Tauri commands `search_cas_catalog_by_name_cmd`, `batch_search_cas_by_names_cmd`, and online authoritative fallback `lookup_cas_online_by_name_cmd` querying PubChem + Wikidata with one-click cache-to-local-catalog).
4. Enrich each search result with `controlled_reg_count` (count of distinct regulations in `compliance.db` regulating that CAS) so users see compliance risk at lookup time.
5. Build `src/components/CasLookupView.tsx` supporting single instant search, batch name-to-CAS lookup (with multi-candidate dropdown selection), one-click copy CAS, online fallback lookup + cache, and one-click handoff (`加入检测`) into `合规筛查 -> CAS输入与核查报告`.
