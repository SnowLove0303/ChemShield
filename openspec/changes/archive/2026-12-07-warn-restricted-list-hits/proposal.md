# Change: 受限清单全量警示与行内精简说明（未超限亦主动警告）

## Why
当前引擎对命中禁限/组限清单但浓度低于限值的 CAS（如 `7439-92-1` 铅填 `0.01 %` 对比 `≤ 1000 ppm`）仅返回绿色「达标」且隐藏行内解释，导致使用方在检测报告中难以第一时间察觉该配方已含有法规受限物质及对应适用口径。在真实化学品合规场景中，凡落入法规受限清单（非准用白名单）的 CAS 号，无论当前含量是否未达到上限，均须给出显式警告与精简说明。

## What Changes
- **L2 纯规则引擎新增 `CheckOutcome::RestrictedWarn` 与受限警示统计 (`src-tauri/src/core/report.rs`)**：
  - `CheckOutcome` 新增 `RestrictedWarn`（序列化 `"RESTRICTED_WARN"`，显示 `"受限警示"`），当 `rule_mode` 为 `BLACKLIST` / `GROUP_SUM` / `CONDITIONAL`（非 `WHITELIST`）且当前含量未超限时，不再静默判为 `Pass`（`达标`），而是稳定返回 `RestrictedWarn`（`CONDITIONAL` 仍为 `ReviewRequired` `限用条件`），并生成直明说明（例如 `已列入受限清单（100 ppm，限值 ≤ 1000 ppm），仍需管控`）；
  - `RegulationSectionSummary` 与 `ComplianceReportSummary` 新增 `warn_count`（`has_findings = true`）；当无 `Fail` / `Risk` 但存在 `RestrictedWarn` 时，总判定 `OverallVerdict::Risk` 显示 `"含受限物质（暂未超限）"`，避免给用户无风险绿灯错觉；
  - `WHITELIST` 白名单规则命中且合规时仍保持 `CheckOutcome::Pass`（`"达标"`）；未命中受限清单保持 `CheckOutcome::NotListed`（`"未受控"`）。
- **L4 报告警示可视化、筛选与行内精简说明 (`src/services/report.ts`, `src/components/ComplianceReportView.tsx`, `src/styles/tokens.css`)**：
  - 报告表格中所有命中受限清单或异常/风险项（`FAIL` / `RISK` / `REVIEW_REQUIRED` / `NOT_WHITELISTED` / `CONTROLLED_QUALITATIVE` / `RESTRICTED_WARN`）在结论短词下方直接展示 1 行精简警示说明（如 `列入受限清单（100 ppm / 限值 ≤ 1000 ppm），仍需管控`），`未受控` 与白名单 `达标` 行维持单行安静；
  - 琥珀色 `3px` 左侧边线 + 琥珀底色高亮 `RESTRICTED_WARN` 行，顶部统计与 `仅风险/超标` 筛选（更新标签为 `仅警示/超标`）全覆盖受限警示行。

## Impact
- L2：`src-tauri/src/core/report.rs`
- L4：`src/services/report.ts`、`src/components/ComplianceReportView.tsx`、`src/styles/tokens.css`
- Zero-Touch：`core::cas`、`infra::db`、`schemas/`、`compliance.db`、`cas_catalog.db` 保持零改动。
