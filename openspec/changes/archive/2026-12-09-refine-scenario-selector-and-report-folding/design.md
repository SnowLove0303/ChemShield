# Design: Scenario Dropdown Mapping & Report Section Folding

- **Layering**: Pure L4 UI refinement in `src/components/CasCheckView.tsx` (zero L2 `core/` or SQLite changes).
- **Scenario Mapping**: 6 granular `适用对象` choices map deterministically to existing orthogonal `ScenarioProfile` dimensions (`audience`, `contact`, `sector`, `closed_dimensions`).
- **Report Folding**: Track `allRegsExpanded` against visible `filteredRegSections`; clicking the toggle expands all or collapses all visible regulation sections; clicking `仅展开受控项` expands only sections with any controlled/flagged items (`summary.fail_count + risk_count + review_count + warn_count + qualitative_count + not_whitelisted_count > 0`) and collapses pure `未受控` sections.
