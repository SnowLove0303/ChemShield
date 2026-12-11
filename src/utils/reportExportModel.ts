import type { EvaluationHistoryDetail } from "../services/projects";
import type { CheckOutcome, ComplianceCheckItem, ComplianceReport } from "../services/report";
import {
  formatControlOrMode,
  formatDisplayLimit,
  formatOutcomeHeadline,
  isControlledOutcome,
  isIssueOutcome,
  OUTCOME_LABEL_MAP,
  OUTCOME_SEVERITY_RANK,
  shouldShowSeparateScope,
} from "./complianceDisplay";

export type ReportExportScope = "all" | "issues" | "controlled";

export interface ExportProjectMeta {
  projectName: string;
  customerName: string | null;
  modelCode: string;
  evaluatedAt: string;
  sanitized: boolean;
}

export interface ExportSubstanceRow {
  row_number: number;
  cas_no: string;
  substance_name_zh: string;
  aliases_zh: string | null;
  input_display: string;
  converted_ppm_display: string | null;
  worst_outcome: CheckOutcome;
  worst_outcome_label: string;
  controlled_reg_names: string[];
  fail_reg_names: string[];
  summary_note: string;
}

export interface ExportRegulationRuleRow {
  regulation_code: string;
  regulation_name_zh: string;
  country_region: string;
  industry: string;
  version: string;
  row_number: number;
  cas_no: string;
  substance_name_zh: string;
  input_display: string;
  converted_ppm_display: string | null;
  primary_group_name: string;
  rule_mode_label: string;
  limit_display: string;
  outcome: CheckOutcome;
  outcome_label: string;
  explanation: string;
}

export interface ExportGroupWarningRow {
  regulation_name_zh: string;
  label: string;
  cas_list: string[];
  combined_ppm_display: string;
  limit_display: string;
  outcome: CheckOutcome;
  outcome_label: string;
  message: string;
}

export interface ReportExportDocument {
  meta: ExportProjectMeta;
  scope: ReportExportScope;
  scope_label: string;
  summary: ComplianceReport["summary"];
  substances: ExportSubstanceRow[];
  findings: ExportRegulationRuleRow[];
  group_warnings: ExportGroupWarningRow[];
}

export function matchesExportScope(outcome: CheckOutcome, scope: ReportExportScope): boolean {
  if (scope === "all") return true;
  if (scope === "issues") return isIssueOutcome(outcome);
  return isControlledOutcome(outcome);
}

export function getScopeLabel(scope: ReportExportScope): string {
  switch (scope) {
    case "issues":
      return "仅超标与警示项";
    case "controlled":
      return "仅受控项";
    default:
      return "全量核查明细";
  }
}

function nowFormattedTimestamp(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
}

export function formatExportFilenameBase(doc: ReportExportDocument): string {
  const model = doc.meta.modelCode.trim() || doc.meta.projectName.trim() || "ChemShield";
  const safeModel = model.replace(/[\\/:*?"<>|]+/g, "_");
  const datePart = (doc.meta.evaluatedAt || nowFormattedTimestamp()).slice(0, 10).replace(/-/g, "");
  return `${safeModel}_合规核查报告_${datePart}`;
}

function summarizeSubstanceNote(
  failRegs: string[],
  controlledRegs: string[],
  worstOutcome: CheckOutcome,
): string {
  if (worstOutcome === "MISSING_CAS") {
    return "缺乏 CAS 号（商业机密或未披露），无法比对法规清单，须向供应商核实真实物质身份";
  }
  if (failRegs.length > 0) {
    return `超标法规：${failRegs.join("、")}`;
  }
  if (controlledRegs.length > 0) {
    return `受控法规：${controlledRegs.join("、")}`;
  }
  if (worstOutcome === "NOT_APPLICABLE") {
    return "命中条款在当前产品场景下不适用";
  }
  return "本次勾选法规均未受控";
}

function mergeDistinctStrings(values: string[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const v of values) {
    if (v && !seen.has(v)) {
      seen.add(v);
      out.push(v);
    }
  }
  return out;
}

export function buildExportDocumentFromLiveReport(
  report: ComplianceReport,
  options: {
    scope: ReportExportScope;
    projectName?: string;
    customerName?: string | null;
    modelCode?: string;
    evaluatedAt?: string;
  },
): ReportExportDocument {
  const scope = options.scope;
  const findings: ExportRegulationRuleRow[] = [];
  const itemsByRowId = new Map<
    string,
    Array<{ regName: string; item: ComplianceCheckItem }>
  >();

  for (const sec of report.sections) {
    for (const item of sec.items) {
      const list = itemsByRowId.get(item.row_id) ?? [];
      list.push({ regName: sec.regulation_name_zh, item });
      itemsByRowId.set(item.row_id, list);

      if (!matchesExportScope(item.outcome, scope)) {
        continue;
      }
      const headline = formatOutcomeHeadline(item);
      findings.push({
        regulation_code: sec.regulation_code,
        regulation_name_zh: sec.regulation_name_zh,
        country_region: sec.country_region,
        industry: sec.industry,
        version: sec.version,
        row_number: item.row_number,
        cas_no: item.cas_no,
        substance_name_zh: item.substance_name_zh || item.substance_name_en || item.primary_substance_name || "—",
        input_display: item.input_display || "定性核查",
        converted_ppm_display: item.converted_ppm_display,
        primary_group_name: item.primary_group_name || "—",
        rule_mode_label: formatControlOrMode(item.primary_rule_mode, item.primary_control_type) || "—",
        limit_display: formatDisplayLimit(item.limit_display || "—", item.primary_control_type),
        outcome: item.outcome,
        outcome_label: item.outcome_label || OUTCOME_LABEL_MAP[item.outcome],
        explanation: shouldShowSeparateScope(item)
          ? `${headline}（${item.scope_note}）`
          : headline,
      });
    }
  }

  const substances: ExportSubstanceRow[] = [];
  for (const inputRow of report.input_rows) {
    const entries = itemsByRowId.get(inputRow.row_id) ?? [];
    let worstOutcome: CheckOutcome = "NOT_LISTED";
    let worstLabel = OUTCOME_LABEL_MAP.NOT_LISTED;
    const controlledRegs: string[] = [];
    const failRegs: string[] = [];

    for (const { regName, item } of entries) {
      if (OUTCOME_SEVERITY_RANK[item.outcome] > OUTCOME_SEVERITY_RANK[worstOutcome]) {
        worstOutcome = item.outcome;
        worstLabel = item.outcome_label || OUTCOME_LABEL_MAP[item.outcome];
      }
      if (item.outcome === "FAIL") {
        failRegs.push(regName);
      }
      if (isControlledOutcome(item.outcome)) {
        controlledRegs.push(regName);
      }
    }

    if (!matchesExportScope(worstOutcome, scope)) {
      continue;
    }

    const cleanFail = mergeDistinctStrings(failRegs);
    const cleanCtrl = mergeDistinctStrings(controlledRegs);
    substances.push({
      row_number: inputRow.row_number,
      cas_no: inputRow.cas_no,
      substance_name_zh: inputRow.substance_name_zh || inputRow.substance_name_en || "—",
      aliases_zh: inputRow.substance_aliases_zh ?? null,
      input_display: inputRow.input_display || "定性核查",
      converted_ppm_display: inputRow.converted_ppm_display,
      worst_outcome: worstOutcome,
      worst_outcome_label: worstLabel,
      controlled_reg_names: cleanCtrl,
      fail_reg_names: cleanFail,
      summary_note: summarizeSubstanceNote(cleanFail, cleanCtrl, worstOutcome),
    });
  }

  const group_warnings: ExportGroupWarningRow[] = report.group_warnings.map((w) => ({
    regulation_name_zh: w.regulation_name_zh,
    label: w.label,
    cas_list: w.cas_list,
    combined_ppm_display: w.combined_ppm_display,
    limit_display: w.limit_display,
    outcome: w.outcome,
    outcome_label: OUTCOME_LABEL_MAP[w.outcome] ?? w.outcome,
    message: w.message,
  }));

  return {
    meta: {
      projectName: options.projectName?.trim() || "临时合规筛查",
      customerName: options.customerName ?? null,
      modelCode: options.modelCode?.trim() || "未命名配方",
      evaluatedAt: options.evaluatedAt || nowFormattedTimestamp(),
      sanitized: false,
    },
    scope,
    scope_label: getScopeLabel(scope),
    summary: report.summary,
    substances,
    findings,
    group_warnings,
  };
}

export function buildExportDocumentFromHistoryDetail(
  detail: EvaluationHistoryDetail,
  scope: ReportExportScope,
): ReportExportDocument {
  const { snapshot } = detail;
  const regMap = new Map(snapshot.regulations.map((r) => [r.regulation_code, r]));
  const findings: ExportRegulationRuleRow[] = [];
  const substances: ExportSubstanceRow[] = [];

  for (const item of snapshot.items) {
    const controlledRegs: string[] = [];
    const failRegs: string[] = [];

    for (const v of item.verdicts) {
      if (v.outcome === "FAIL") {
        failRegs.push(v.regulation_name_zh);
      }
      if (isControlledOutcome(v.outcome)) {
        controlledRegs.push(v.regulation_name_zh);
      }

      if (!matchesExportScope(v.outcome, scope)) {
        continue;
      }

      const regMeta = regMap.get(v.regulation_code);
      const explain = snapshot.sanitized
        ? v.scope_note || "脱敏快照（仅留存合规结论与限值依据）"
        : v.explanation || v.scope_note || OUTCOME_LABEL_MAP[v.outcome];

      findings.push({
        regulation_code: v.regulation_code,
        regulation_name_zh: v.regulation_name_zh,
        country_region: regMeta?.country_region ?? "—",
        industry: regMeta?.industry ?? "—",
        version: regMeta?.version ?? "—",
        row_number: item.row_number,
        cas_no: item.cas_no,
        substance_name_zh: item.substance_name_zh || item.substance_name_en || "—",
        input_display: snapshot.sanitized ? "脱敏留档" : item.input_display || "定性核查",
        converted_ppm_display: snapshot.sanitized ? null : item.converted_ppm_display ?? null,
        primary_group_name: v.primary_group_name || "—",
        rule_mode_label: formatControlOrMode(v.primary_rule_mode, null) || "—",
        limit_display: formatDisplayLimit(v.limit_display || "—", null),
        outcome: v.outcome,
        outcome_label: v.outcome_label || OUTCOME_LABEL_MAP[v.outcome],
        explanation: explain,
      });
    }

    if (matchesExportScope(item.worst_outcome, scope)) {
      const cleanFail = mergeDistinctStrings(failRegs);
      const cleanCtrl = mergeDistinctStrings(controlledRegs);
      substances.push({
        row_number: item.row_number,
        cas_no: item.cas_no,
        substance_name_zh: item.substance_name_zh || item.substance_name_en || "—",
        aliases_zh: item.substance_aliases_zh ?? null,
        input_display: snapshot.sanitized ? "脱敏留档" : item.input_display || "定性核查",
        converted_ppm_display: snapshot.sanitized ? null : item.converted_ppm_display ?? null,
        worst_outcome: item.worst_outcome,
        worst_outcome_label: item.worst_outcome_label || OUTCOME_LABEL_MAP[item.worst_outcome],
        controlled_reg_names: cleanCtrl,
        fail_reg_names: cleanFail,
        summary_note: summarizeSubstanceNote(cleanFail, cleanCtrl, item.worst_outcome),
      });
    }
  }

  const group_warnings: ExportGroupWarningRow[] = snapshot.group_warnings.map((gw) => ({
    regulation_name_zh: gw.regulation_name_zh,
    label: gw.label,
    cas_list: gw.cas_list,
    combined_ppm_display: snapshot.sanitized ? "脱敏留档" : gw.combined_ppm_display || "—",
    limit_display: gw.limit_display,
    outcome: gw.outcome,
    outcome_label: gw.outcome_label,
    message:
      gw.message ||
      `${gw.label}（CAS：${gw.cas_list.join("、")}，限值 ${gw.limit_display}，结论：${gw.outcome_label}）`,
  }));

  return {
    meta: {
      projectName: snapshot.project_name,
      customerName: snapshot.customer_name,
      modelCode: snapshot.model_code || detail.model_code,
      evaluatedAt: snapshot.evaluated_at || detail.evaluated_at,
      sanitized: snapshot.sanitized,
    },
    scope,
    scope_label: getScopeLabel(scope),
    summary: snapshot.summary,
    substances,
    findings,
    group_warnings,
  };
}
