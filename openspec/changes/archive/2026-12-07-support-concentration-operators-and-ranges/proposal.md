# Change: 支持含量符号/区间输入与区间合规判定原语

## Why
实际化学品配方与 SDS 成分表中大量存在区间范围（如 `1-5`、`0.1~0.5`、`5±1`）及单边不等式比较符（如 `＞40`、`>40`、`>=10`、`≥10`、`<0.1`、`≤0.05`）。当前 L2 解析器仅接受单一纯数字，导致此类合法录入被报错拦截；同时需要沉淀通用的区间合规对比纯函数以支撑后续多法规超标判定。

## What Changes
- **L2 区间/比较符解析与判定原语 (`src-tauri/src/core/cas.rs`)**：
  - 支持单值、闭区间（`-`/`－`/`–`/`~`/`～`/`±`）与单边比较符（`>`/`＞`/`>=`/`≥`/`<`/`＜`/`<=`/`≤`，自动归一化全角符号与空白）并统一折算至 `ppm` 上下界模型 `NormalizedConcentration`；
  - 严格校对物理边界（区间左 ≤ 右、禁止负值或超过 `100% / 1,000,000 ppm`、`> 100%` 及 `< 0` 报错）；
  - 新增纯函数 `evaluate_concentration_limit`，输出 `PASS`（必然达标）、`FAIL`（必然超标）或 `POSSIBLE_EXCEEDANCE`（存在超标风险）。
- **IPC 类型与界面适配 (`src/services/cas.ts`, `src/components/CasCheckView.tsx`)**：
  - `ValidatedCasRow` 扩展可选 `concentration_bounds` 结构化上下界字段；
  - 含量输入框移除数字软键盘限制提示并更新输入示例占位文案，取消弹窗副文案保持兼容。

## Impact
- L2：`src-tauri/src/core/cas.rs`（Class D 纯数学区间与比较算法原语，零业务硬编码、零持久化）。
- L4：`src/services/cas.ts`、`src/components/CasCheckView.tsx`。
