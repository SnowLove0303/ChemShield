## Context
- 遵循 L0–L4 分层与依赖倒置：合规比对核心纯函数放在 `core::report`（L2），SQLite 批量读规则放在 `infra::db::repo`（L3），`lib.rs` 负责拼装后以 `generate_compliance_report` Tauri command 暴露给前端（L4）。

## Design Decisions
1. **单次生成，前端零算法双视图**：后端 `ComplianceReport` 返回 `summary`、`rows_summary`（有效录入行规范信息）、`sections`（每部法规及其逐条检查结果 `items`）与 `group_warnings`（同组/重复 CAS 合并参考提示）。前端可直接按 `sections` 渲染「按法规查看」，或按 `rows_summary` 重组表格渲染「按物质汇总」，无需在 JS 端复制任何超标判断或单位折算逻辑。
2. **多种规则模式统一映射**：
   - `BLACKLIST` / `GROUP_SUM`：无命中即 `NOT_LISTED`；命中按 `limit_value`（若有）与定量/定性分流。
   - `WHITELIST`：若某法规主要定义准用白名单且目标 CAS 未命中，输出 `NOT_WHITELISTED`（未纳入准用白名单）；命中则继续按可选上限校验。
   - `CONDITIONAL`：附带条件适用提示（展示 `scope` 条件原文），定量达标或未填含量时标记需复核适用条件。
3. **无损往返状态机**：`CasCheckView` 保留 `rows`、`selectedRegIds` 与弹窗筛选项，仅通过 `activeStage: "input" | "report"` 切换视图（或由报告页回调打开法规重选弹窗并即时重算），确保返回编辑与重新检测全程零数据丢失。
