# Change: Add Authoritative Regulation Source Vault & Decisive Verdicts

## Why
1. **Missing Authoritative Source Documents in Library**: SQLite currently stores only a brief 9-field summary (`regulations.profile_json`) per regulation. Full authoritative regulation source documents (clause-by-clause entries, exemption schedules, limit tables, calculation/test methods) are not stored in the library, limiting deep report citations and preventing a future Agent MCP server from reasoning accurately over concrete product scenarios using authoritative legal text.
2. **Remaining Vague Verdicts Across Multiple Packs**:
   - `HSF_001` (all 171 rules) still carries generic boilerplate (`原规范仅提供有害物质清单与分类，未设统一毫克每千克数值上限...`) without actionable per-category thresholds/ban criteria.
   - Across `EU_REACH_ANNEX_XVII` (862 null-limit `SCENARIO_BAN` rules), `AFPS_GS_PAK` (22), `BSBL` (19), `CN_VOC_STANDARDS` (18), `US_TSCA_PBT` (5), `ZDHC_MRSL` (30), and `US_CA_PROP65` (152), matched scenario bans and tiered limits still surface as `REVIEW_REQUIRED` / `条件限制` even when the user's selected scenario matches a prohibition, making it hard to tell at a glance which items are non-compliant.

## What Changes
1. **L1 Authoritative Source Document Corpus (`schemas/sources/*.md` & pack schema)**:
   - Extend `schemas/regulation-pack.schema.json` with optional `source_documents` metadata on `regulation` and store comprehensive authoritative clause-by-clause Markdown source documents for all 12 regulations under `schemas/sources/`.
   - Register `sources` in `schemas/manifest.json` so rule hot-sync delivers updated source documents alongside regulation packs, and provide a helper script to import additional local PDF/Word/Markdown source files.
2. **L1/L3 SQLite Storage & Query APIs (Exact 5 Tables Preserved)**:
   - Add nullable `regulations.source_docs_json TEXT` with idempotent migration (exact 5 SQLite tables preserved).
   - Keep raw source documents **hidden from desktop UI** to keep the app lightweight and clean, while exposing structured read/search APIs (`get_regulation_source_docs`, `search_regulation_source_docs`) across Rust domain service, `chemshield_api` CLI/HTTP, and Tauri IPC for report citations and future Agent MCP integration.
3. **L1 Rule Clarification Across All Packs & L2 Decisive Scenario-Ban Evaluation**:
   - Eliminate boilerplate vague text in `HSF_001` (replace with concrete per-group standard thresholds/bans: RoHS 100/1000 ppm, halogen-free 900/1500 ppm, banned POPs/asbestos/PCB/PCN/PCT/organochlorines as `BLACKLIST`, etc.) and clean any remaining vague `scope` wording across all 12 packs.
   - In L2 `src-tauri/src/core/report.rs` (Class D, zero business literals): when a `CONDITIONAL` rule has `limit_value == None`, non-empty `applicable_tags`, and the caller supplies an active `ScenarioProfile` that **explicitly matches** all tagged dimensions of the rule, evaluate `bounds > 0` as `CheckOutcome::Fail` (`匹配所选场景，该用途受禁，实测含 ...`) when `control_type` indicates a ban-type rule, via pure structural `ScenarioMatchStrength` without hardcoding regulation/domain names.
   - In L4 `RegulationDetailView.tsx` & `ComplianceReportView.tsx`: replace generic `条件限制` badge with concrete `control_type` labels (`特定用途禁用` / `按暴露量贴标` / `多品类分级` / `全面禁用` / `工艺/培训要求` / `企业管控清单`) so users immediately see non-compliant items vs obligation items.
