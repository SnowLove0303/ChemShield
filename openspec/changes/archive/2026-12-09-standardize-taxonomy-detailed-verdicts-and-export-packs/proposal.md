# Change: Standardize Regulation Taxonomy, Expose Concrete Exposure/Release Limits, and Add Export Market Packs

## Why
1. **Fragmented Regulation Taxonomy**: Existing 12 packs use inconsistent `country_region` (`DE` split from `EU`, `GLOBAL` mixing international schemes with enterprise specs) and 20+ fragmented/synonymous `industry` tags (`玩具及消费品` vs `玩具与消费品` vs `消费品`, `纺织皮革` vs `纺织服装`, `涂料油墨` vs `工业涂装`), making filtering messy.
2. **Incomplete Non-Mass Limit & Verdict Detail**: Rules governed by exposure safe-harbor levels (e.g., Prop 65 `NSRL 310 ug/day; MADL 410 ug/day`), surface release rates (`≤ 0.5 ug/cm²/周`), or chamber emissions (`≤ 0.062 mg/m³`) currently omit concrete numeric thresholds in the limit column and verdict headline, showing generic labels like `按暴露量贴标`.
3. **Export Market Coverage Gaps for Chinese Waterborne Materials**: Core export markets for Chinese waterborne coatings, resins, adhesives, and inks — EU (BPR/CLP in-can preservatives & 2004/42/EC VOC), North America (EPA/SCAQMD VOC & Canada CEPA), Middle East (GCC/SASO 90 ppm lead paint & chemical restrictions), and Africa (EAC/South Africa/Nigeria 90 ppm lead paint & chemical regulations), plus China GB 18582/GB 24409 — are not yet covered.

## What Changes
1. **L1 Standardized Taxonomy Across All Packs**: Normalize all existing 12 packs + 6 new packs onto 6 canonical `country_region` markets (`中国`, `欧盟/欧洲`, `北美洲`, `中东`, `非洲`, `全球/企业标准`) and 7 orthogonal `industry` tags (`全行业通用`, `涂料与水性材料`, `胶粘剂与油墨`, `高分子与塑胶`, `纺织与皮革`, `电子电器`, `消费品与玩具`).
2. **L1 `limit_text` & Detailed Verdicts (Class D Zero-Hardcoding L2)**:
   - Add optional `limit_text: string` to `schemas/regulation-pack.schema.json` and `RuleMeta` (`rule_meta_json`, preserving exact 5 SQLite tables).
   - Populate concrete `limit_text` on all non-mass limit rules (all 152 Prop 65 NSRL/MADL entries, REACH Annex XVII release/emission/training rules, HSF-001 nickel release, VOC g/L entries).
   - Update L2 `format_rule_limit` and `build_conditional_explanation` in `src-tauri/src/core/report.rs` to surface `limit_text` verbatim and include concrete limit + scope detail in every verdict; update L4 `ComplianceReportView.tsx` & `RegulationDetailView.tsx` to display exact `limit_text` + detailed reasoning.
3. **6 New Export-Market Waterborne Regulation Packs + China GB Expansion + Authoritative Source Docs**:
   - Expand `CN_VOC_STANDARDS` with GB 18582-2020 (architectural wall coatings) & GB 24409-2020 (vehicle coatings).
   - Add 6 new L1 packs (each with authoritative source document under `schemas/sources/*.md`):
     1. `EU_BPR_CLP_BIOCIDES` (EU BPR PT6 in-can preservatives & CLP H317/EUH208 skin-sensitizer thresholds)
     2. `EU_VOC_2004_42` (EU Decorative & Refinishing Paints VOC Directive 2004/42/EC)
     3. `US_VOC_EPA_SCAQMD` (US EPA 40 CFR Part 59 & California SCAQMD Rule 1113/1168 waterborne coating/adhesive VOC)
     4. `CA_CEPA_PROHIBITION` (Canada CEPA Prohibition of Certain Toxic Substances Regulations)
     5. `ME_GCC_SASO_CHEMICALS` (Middle East GCC / Saudi SASO 90 ppm lead paint, SASO RoHS & GSO chemical restrictions)
     6. `AF_PAINT_CHEMICALS` (Africa core markets — EAC/Kenya KEBS, South Africa SANS, Nigeria SON — 90 ppm lead paint ban & restricted chemicals)
