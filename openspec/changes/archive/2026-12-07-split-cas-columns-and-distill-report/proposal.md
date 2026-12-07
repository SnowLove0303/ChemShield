# Change: 拆分 CAS 录入状态列为三项结构化属性并精简核查报告冗余说明

## Why
当前主录表右侧「输入检测状态」单列同时拼接了「物质名称 + 通过状态 + 核查口径/折算数值」三类异质信息，随内容变长易挤压可读性；同时基础核查报告中每行反复输出英文副标题、来源/改名常驻标签以及重复左侧数字的冗长说明，降低用户快速扫读效率。

## What Changes
- **CAS 录入表属性拆列 (`cas.rs`, `cas.ts`, `CasCheckView.tsx`, `tokens.css`)**：
  - 在 L2 `ValidatedCasRow` 新增结构化只读展示字段 `status_label` 与 `assessment_summary`（保留原有 `messages` 兼容历史）；
  - 将原「输入检测状态」单列拆分为 **`中文名称`**、**`校验结果`**、**`核算口径`** 三个独立属性列，分别清晰呈报物质中文名、短状态圆点及定量折算/定性/错误原因。
- **检测报告去冗余提纯 (`ComplianceReportView.tsx`, `tokens.css`)**：
  - 「中文名称」列默认仅展示单行中文名（英文对照与来源移入悬浮提示，常驻「改名」改为悬停轻现，仅未收录条目保留 `联网查名称 / 补充中文名`）；
  - 「核查结论与说明」精简为 **`核查结论`**，砍掉 `未列入受控清单`、`合规`、`受控 · 仅查限值`、`明确超标` 下方复述邻列数值的冗余句子，仅在存在区间/条件风险或适用条件（`scope`）时保留一行必要提醒；
  - 精简 `录入含量` 同单位重复显示与 `法规限值` 常规黑名单重复标签。

## Impact
- L2：`src-tauri/src/core/cas.rs`（增加结构化短字段 `status_label` / `assessment_summary`）。
- L4：`src/services/cas.ts`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/styles/tokens.css`。
