# Design: L1 Regulation Pack Expansion (P0 + P1)

- **Layering**: Pure L1 data expansion (`schemas/packs/*.json`, `schemas/sources/*.md`, `schemas/manifest.json`, bundled `compliance.db`). Zero changes to L2 `core/` Rust engine or SQLite `schema.sql` (exact 5 tables preserved).
- **Canonical Taxonomy**: All packs adhere strictly to the 6 canonical markets (`中国`, `欧盟/欧洲`, `北美洲`, `中东`, `非洲`, `全球/企业标准`) and 7 canonical industries (`涂料与水性材料`, `胶粘剂与油墨`, `消费品与玩具`, `电子电器`, `高分子与塑胶`, `纺织与皮革`, `全行业通用`).
- **Decisive Verdicts**: Every rule carries an explicit `control_type` (`numeric_limit`, `banned`, `conditional_limit`, `declarable_watch`) and concise, concrete `limit_text` / `condition_text` with zero `·` middle-dot separators.
