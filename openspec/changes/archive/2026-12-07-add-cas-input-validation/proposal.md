# Change: Implement Structured CAS Input Validation Workbench and Multi-Regulation Target Selector (Phase 1)

## Why
用户已确认先落地「CAS 输入与核查报告」中的第一阶段——**CAS 输入与输入检测**。当前 `CAS输入与核查报告` 页签尚为空白舞台，用户需要一个严谨、通俗易用的结构化编辑表，在发起合规核查前对输入的多条 CAS 号与可选含量（`%` / `ppm` / `mg/kg`）进行实时格式与校验位体检、重复 CAS 提醒、定量/定性模式区分，并支持多选勾选目标比对法规，为下一步「基础核查报告」打通精确稳定的输入契约。

## What Changes
- **L2 纯 CAS 批量输入校验原语（`src-tauri/src/core/cas.rs`）**：
  - 复用唯一真源 `normalize_cas`，新增 `CasInputRow`、`ValidatedCasRow`、`CasBatchValidation`、`AssessmentMode`（`Qualitative` / `Quantitative`）、`ValidationSeverity`（`Empty` / `Valid` / `Warning` / `Error`）及 `validate_cas_batch`。
  - 支持标准 CAS 格式与末位校验位算术核验、全角数字/横杠自动规范化、跨行重复 CAS 检测提醒、以及选填非负浓度换算（`%` → `×10000 ppm`、`ppm` / `mg/kg` → `×1 ppm`），超 `100%`（`> 1,000,000 ppm`）数值给出错误拦截。
- **L4 Tauri IPC 暴露（`src-tauri/src/lib.rs`、`src/services/cas.ts`）**：
  - 新增 `validate_cas_inputs` Tauri 命令，直接调用 L2 `core::cas::validate_cas_batch`，确保前端校验与核查引擎零逻辑分叉。
- **L4 结构化 CAS 输入工作台 UI（`src/components/CasCheckView.tsx`、`src/App.tsx`、`src/styles/tokens.css`）**：
  - 顶部区域：多法规多选勾选栏（动态加载自 `list_regulations`，支持按国家/行业筛选与全选/清空，用于后续多法规联合核查）。
  - 主体区域：结构化可编辑 CAS 录入表格（`序号`、`CAS 号`、`含量(选填)`、`单位`、`备注(选填)`、`输入检测状态`、`操作`），支持增删行、回车连续录入、实时/失焦规范化与状态统计；提供下一步「生成核查报告」预留动作入口。
- **边界保持**：原始 CAS/浓度仅保存在内存状态中，不向 SQLite 落盘；`项目记录` 页签继续保持纯空白。

## Impact
- Affected specs: `cas-input-validation` (new)、`navigation-shell` (modified)
- Affected code: `src-tauri/src/core/cas.rs`、`src-tauri/src/lib.rs`、`src/services/cas.ts`、`src/components/CasCheckView.tsx`、`src/App.tsx`、`src/styles/tokens.css`
