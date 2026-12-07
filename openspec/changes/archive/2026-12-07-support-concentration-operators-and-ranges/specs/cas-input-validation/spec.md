## MODIFIED Requirements

### Requirement: L2 纯函数 CAS 批量校验、重复检测与定性/定量分流
The L2 core module (`core::cas`) MUST provide `validate_cas_batch` accepting structured rows (`row_id`, `cas_no`, optional `content_raw`, `unit`, optional `material_note`) and returning normalized results covering standard CAS check-digit arithmetic, duplicate canonical CAS warnings across rows, non-negative finite concentration validation supporting exact numbers, closed ranges (`-`, `~`, `±`), and unary comparison operators (`>`, `>=`, `<`, `<=` with full-width/half-width normalization across `%`, `ppm`, `mg/kg` converted to `ppm` bounds within `[0, 1,000,000]`), plus a pure interval compliance comparator `evaluate_concentration_limit` returning `PASS`, `FAIL`, or `POSSIBLE_EXCEEDANCE`, and assessment mode classification (`QUALITATIVE` when concentration is omitted; `QUANTITATIVE` when valid scalar/range/operator concentration is provided), with zero persistence or business-regulation literals.

#### Scenario: 合法 CAS、校验位错号、重复 CAS 与定性/定量分流检验
- **WHEN** 向 `validate_cas_batch` 传入同时包含全角合法 CAS 含 `%` 浓度（如 `７４３９－９２－１` + `0.05%`）、末位校验位错误 CAS（如 `7439-92-2`）、重复 CAS 与无浓度定性行（如 `117-81-7`）的输入表
- **THEN** 合法行规范化为 `7439-92-1` 并折算为 `500 ppm`（`QUANTITATIVE`）；无浓度合法行判为 `QUALITATIVE`（后续仅返回限值要求）；错位行判为 `ERROR`；重复行标记 `is_duplicate = true`（`WARNING`）且全流程零持久化写入。

#### Scenario: 区间范围与比较符号含量输入校验及保守三态合规判定
- **WHEN** 向 `validate_cas_batch` 传入闭区间含量（如 `1-5`、`0.1~0.5`、`5±1`）、全角/半角单边不等式（如 `＞40`、`>=10`、`<0.1`、`≤0.05`）及非法写法（如 `5-1`、`>100`、`<0`），并调用 `evaluate_concentration_limit` 比对目标法规限值
- **THEN** 合法区间与不等式行均判定为 `VALID`（`QUANTITATIVE`）并输出准确的 `concentration_bounds`（`ppm` 上下界与开闭性）；`5-1`/`>100`/`<0` 拦截为 `ERROR`；比对限值时按最严数学区间逻辑稳定给出 `PASS`、`FAIL` 或 `POSSIBLE_EXCEEDANCE`。
