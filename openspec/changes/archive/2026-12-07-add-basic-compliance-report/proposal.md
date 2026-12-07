# Change: 开发互动式基础合规核查报告引擎与展示工作台

## Why
用户完成 CAS 录入检测并选择目标法律法规点击「开始检测」后，当前仅停留在就绪提示条，尚未给出实际的受控物质匹配、限量展示、区间/符号三态超标判定、同组物质累计警示与双视角交互报告视图。

## What Changes
- **L2 纯函数合规核查引擎 (`src-tauri/src/core/report.rs`)**：
  - 按注入的法规规则集执行跨法规 × 跨 CAS 纯内存比对（零 SQLite 导入、零业务硬编码、零原始配方持久化）；
  - 统一处理定性查限值（未填含量 → 返回法规限值与所属组别/豁免）与定量单值/区间/比较符（调用 `evaluate_concentration_limit` → `PASS` / `FAIL` / `POSSIBLE_EXCEEDANCE`）；
  - 兼容全部 4 类规则模式（`BLACKLIST` / `GROUP_SUM` / `WHITELIST` / `CONDITIONAL`）；
  - 自动聚合计算同一法规下重复 CAS 与同组（`GROUP` / `ELEMENT`）合计含量区间并生成非阻断参考警示。
- **L3 仓储只读批查与 IPC 命令 (`src-tauri/src/infra/db/repo.rs`, `src-tauri/src/lib.rs`)**：
  - 提供按 `regulation_ids` 批量读取法规及规则的只读仓储查询，通过 Tauri `generate_compliance_report` 命令交付结果。
- **L4 基础核查报告交互视图 (`src/services/report.ts`, `src/components/ComplianceReportView.tsx`, `src/components/CasCheckView.tsx`, `src/styles/tokens.css`)**：
  - 点击「开始检测」进入基础核查报告视图（顶部总览条 + 问题项快捷过滤 + 「按法规查看 / 按物质汇总」双视角切换 + 同组叠加提醒条 + 法规折叠明细）；
  - 支持「← 返回修改 CAS」与「重选法规」，完整保留原录入行与既有法规勾选状态。

## Impact
- L2：`src-tauri/src/core/report.rs`、`src-tauri/src/core/mod.rs`（Class D 通用合规比对与组加和引擎）。
- L3/L4：`src-tauri/src/infra/db/repo.rs`、`src-tauri/src/lib.rs`、`src/services/report.ts`、`src/components/ComplianceReportView.tsx`、`src/components/CasCheckView.tsx`、`src/styles/tokens.css`。
