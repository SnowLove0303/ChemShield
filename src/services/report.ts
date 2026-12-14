import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AssessmentMode, CasInputRow, CasSubjectKind } from "./cas";
import { requestWebApi } from "./httpClient";

export type CheckOutcome =
  | "FAIL"
  | "RISK"
  | "REVIEW_REQUIRED"
  | "MISSING_CAS"
  | "NOT_WHITELISTED"
  | "CONTROLLED_QUALITATIVE"
  | "RESTRICTED_WARN"
  | "PASS"
  | "NOT_APPLICABLE"
  | "NOT_LISTED";

export interface ScenarioProfile {
  dimensions: Record<string, string[]>;
  closed_dimensions: string[];
}

export type OverallVerdict =
  | "FAIL"
  | "RISK"
  | "RESTRICTED_ALERT"
  | "QUALITATIVE_ONLY"
  | "PASS";

export interface MatchedRuleSummary {
  rule_id: string;
  group_code: string | null;
  group_name_zh: string | null;
  substance_name: string | null;
  rule_mode: string;
  control_type?: string | null;
  limit_display: string;
  scope: string | null;
  outcome: CheckOutcome;
  explanation: string;
}

export interface ComplianceCheckItem {
  row_id: string;
  row_number: number;
  cas_no: string;
  subject_kind?: CasSubjectKind;
  substance_name_zh: string | null;
  substance_name_en: string | null;
  substance_aliases_zh?: string | null;
  substance_name_source: string | null;
  material_note: string | null;
  input_display: string;
  converted_ppm_display: string | null;
  assessment_mode: AssessmentMode;
  matched_rule_count: number;
  primary_substance_name: string | null;
  primary_group_name: string | null;
  primary_rule_mode: string | null;
  primary_control_type?: string | null;
  limit_display: string;
  scope_note: string | null;
  outcome: CheckOutcome;
  outcome_label: string;
  explanation: string;
  matched_rules: MatchedRuleSummary[];
}

export interface GroupAggregationWarning {
  regulation_id: string;
  regulation_name_zh: string;
  aggregation_key: string;
  label: string;
  row_numbers: number[];
  cas_list: string[];
  combined_ppm_display: string;
  limit_display: string;
  qualitative_row_count: number;
  outcome: CheckOutcome;
  message: string;
}

export interface RegulationSectionSummary {
  total_cas_count: number;
  fail_count: number;
  risk_count: number;
  review_count: number;
  missing_cas_count?: number;
  not_whitelisted_count: number;
  qualitative_count: number;
  warn_count?: number;
  pass_count: number;
  not_applicable_count?: number;
  not_listed_count: number;
  has_findings: boolean;
}

export interface RegulationReportSection {
  regulation_id: string;
  regulation_code: string;
  regulation_name_zh: string;
  regulation_name_en: string | null;
  country_region: string;
  industry: string;
  version: string;
  summary: RegulationSectionSummary;
  items: ComplianceCheckItem[];
}

export interface ReportInputRowSummary {
  row_id: string;
  row_number: number;
  cas_no: string;
  subject_kind?: CasSubjectKind;
  substance_name_zh: string | null;
  substance_name_en: string | null;
  substance_aliases_zh?: string | null;
  substance_name_source: string | null;
  material_note: string | null;
  input_display: string;
  converted_ppm_display: string | null;
  assessment_mode: AssessmentMode;
}

export interface ComplianceReportSummary {
  overall_verdict: OverallVerdict;
  verdict_label: string;
  regulation_count: number;
  cas_count: number;
  fail_count: number;
  risk_count: number;
  review_count: number;
  missing_cas_count?: number;
  not_whitelisted_count: number;
  qualitative_count: number;
  warn_count?: number;
  pass_count: number;
  not_applicable_count?: number;
  not_listed_count: number;
  group_warning_count: number;
}

export interface ComplianceReport {
  summary: ComplianceReportSummary;
  input_rows: ReportInputRowSummary[];
  sections: RegulationReportSection[];
  group_warnings: GroupAggregationWarning[];
}

export async function generateComplianceReport(
  rows: CasInputRow[],
  regulationIds: string[],
  scenarioProfile?: ScenarioProfile | null,
): Promise<ComplianceReport> {
  if (!isTauri()) {
    const res = await requestWebApi<{ ok: boolean; report: ComplianceReport }>(
      "/api/check",
      {
        method: "POST",
        body: JSON.stringify({
          rows,
          regulations: regulationIds,
          all_regulations: false,
          scenario_profile: scenarioProfile ?? null,
        }),
      },
    );
    return res.report;
  }

  return invoke<ComplianceReport>("generate_compliance_report", {
    rows,
    regulationIds,
    scenarioProfile: scenarioProfile ?? null,
  });
}
