## Context
- L2 纯计算增强：仅在 `src-tauri/src/core/cas.rs` 扩展区间/不等式解析与区间合规比较纯函数，不引入任何业务法规名称或实例条件。

## Design Decisions
1. **统一区间数学表示 (`NormalizedConcentration`)**：
   - `kind`: `EXACT | RANGE | GREATER_THAN | GREATER_OR_EQUAL | LESS_THAN | LESS_OR_EQUAL`
   - `lower_ppm: f64`, `lower_inclusive: bool`, `upper_ppm: Option<f64>`, `upper_inclusive: bool`
   - `ValidatedCasRow` 保留 `normalized_ppm = bounds.upper_ppm`（单值与上界场景直接给出最严上限 `ppm`；无上限 `>`/`>=` 时为 `None`），并新增 `concentration_bounds: Option<NormalizedConcentration>`。
2. **输入归一化管线（无分支特判）**：
   - 将全角数字、小数点、全角比较符（`＞`/`＜`/`≥`/`≤`）、中文/全角连接符（`－`/`–`/`—`/`−`/`～`）统一折叠到标准化字符流，先识别前缀比较符，再依次解析 `±` 容差、区间分隔符与单一实数（避免将科学计数法 `1e-3` 误切为区间）。
3. **最严区间合规判定 (`evaluate_concentration_limit`)**：
   - 对比法规允许上限 `(limit_ppm, limit_inclusive)`：
     - `FAIL`：`lower_ppm > limit_ppm`，或边界相等但任一侧为开区间（如 `>40%` 对比 `40%`，或 `1%` 对比严格 `< 1%`）；
     - `PASS`：存在 `upper_ppm = Some(u)`，且 `u < limit_ppm` 或（`u == limit_ppm && (!upper_inclusive || limit_inclusive)`）；
     - `POSSIBLE_EXCEEDANCE`：其余部分重叠或上界未封顶场景（提示存在超标风险，按最严口径需核实精确含量）。
