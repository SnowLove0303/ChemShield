import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AssessmentMode } from "./cas";
import type {
  CheckOutcome,
  ComplianceReport,
  ComplianceReportSummary,
  OverallVerdict,
  RegulationSectionSummary,
} from "./report";

export interface ProjectRecord {
  id: string;
  name: string;
  customer_name: string | null;
}

export interface ProjectSummaryRecord {
  id: string;
  name: string;
  customer_name: string | null;
  model_count: number;
  evaluation_count: number;
  latest_evaluated_at: string | null;
}

export interface ProjectModelOverview {
  project_id: string;
  model_code: string;
  evaluation_count: number;
  latest_evaluation_id: string;
  latest_evaluated_at: string;
  latest_overall_verdict: OverallVerdict | null;
  latest_verdict_label: string;
  latest_fail_count: number;
  latest_warn_count: number;
  latest_review_count: number;
  latest_cas_count: number;
  latest_regulation_ids: string[];
}

export interface EvaluationHistoryItem {
  id: string;
  project_id: string;
  model_code: string;
  country_region: string | null;
  industry: string | null;
  evaluated_at: string;
  overall_verdict: OverallVerdict | null;
  verdict_label: string;
  regulation_count: number;
  cas_count: number;
  fail_count: number;
  warn_count: number;
  review_count: number;
  regulation_names: string[];
  regulation_ids: string[];
}

export interface ProjectRecordsDetail {
  project: ProjectRecord;
  models: ProjectModelOverview[];
  history: EvaluationHistoryItem[];
}

export interface SanitizedSnapshotRegulationSummary {
  regulation_id: string;
  regulation_code: string;
  regulation_name_zh: string;
  country_region: string;
  industry: string;
  version: string;
  summary: RegulationSectionSummary;
}

export interface SanitizedMatchedRuleVerdict {
  group_code: string | null;
  group_name_zh: string | null;
  substance_name: string | null;
  rule_mode: string;
  limit_display: string;
  scope: string | null;
  outcome: CheckOutcome;
  outcome_label: string;
}

export interface SanitizedItemVerdict {
  regulation_id: string;
  regulation_code: string;
  regulation_name_zh: string;
  primary_group_name: string | null;
  primary_rule_mode: string | null;
  limit_display: string;
  scope_note: string | null;
  outcome: CheckOutcome;
  outcome_label: string;
  matched_rules: SanitizedMatchedRuleVerdict[];
}

export interface SanitizedItemSummary {
  row_number: number;
  cas_no: string;
  substance_name_zh: string | null;
  substance_name_en: string | null;
  substance_aliases_zh: string | null;
  material_note: string | null;
  assessment_mode: AssessmentMode;
  worst_outcome: CheckOutcome;
  worst_outcome_label: string;
  verdicts: SanitizedItemVerdict[];
}

export interface SanitizedGroupWarning {
  regulation_id: string;
  regulation_code: string;
  regulation_name_zh: string;
  aggregation_key: string;
  label: string;
  cas_list: string[];
  limit_display: string;
  qualitative_row_count: number;
  outcome: CheckOutcome;
  outcome_label: string;
}

export interface SanitizedEvaluationSnapshot {
  snapshot_version: string;
  sanitized: boolean;
  project_id: string;
  project_name: string;
  customer_name: string | null;
  model_code: string;
  evaluated_at: string;
  summary: ComplianceReportSummary;
  regulations: SanitizedSnapshotRegulationSummary[];
  items: SanitizedItemSummary[];
  group_warnings: SanitizedGroupWarning[];
}

export interface EvaluationHistoryDetail {
  id: string;
  project_id: string;
  model_code: string;
  country_region: string | null;
  industry: string | null;
  evaluated_at: string;
  snapshot: SanitizedEvaluationSnapshot;
}

export interface RegulationDiffEntry {
  regulation_code: string;
  regulation_name_zh: string;
  change_kind: string;
  older_version: string | null;
  newer_version: string | null;
  older_fail_count: number;
  newer_fail_count: number;
  older_warn_count: number;
  newer_warn_count: number;
  older_review_count: number;
  newer_review_count: number;
}

export interface FindingDiffEntry {
  cas_no: string;
  substance_name_zh: string | null;
  regulation_code: string;
  regulation_name_zh: string;
  primary_group_name: string | null;
  limit_display: string;
  change_kind: string;
  older_outcome_label: string | null;
  newer_outcome_label: string | null;
}

export interface SnapshotDiffResult {
  older_id: string;
  newer_id: string;
  older_model_code: string;
  newer_model_code: string;
  older_evaluated_at: string;
  newer_evaluated_at: string;
  older_verdict: OverallVerdict;
  newer_verdict: OverallVerdict;
  older_verdict_label: string;
  newer_verdict_label: string;
  regulation_changes: RegulationDiffEntry[];
  finding_changes: FindingDiffEntry[];
}

export interface ProjectCheckLaunchContext {
  launchNonce: number;
  projectId: string;
  projectName: string;
  customerName: string | null;
  modelCode: string;
  preferredRegIds: string[];
}

function assertTauri(): void {
  if (!isTauri()) {
    throw new Error("请在桌面客户端内使用项目记录功能");
  }
}

export async function listProjectRecords(keyword?: string): Promise<ProjectSummaryRecord[]> {
  if (!isTauri()) return [];
  return invoke<ProjectSummaryRecord[]>("list_project_records", {
    keyword: keyword?.trim() || null,
  });
}

export async function createProjectRecord(
  name: string,
  customerName?: string | null,
): Promise<ProjectRecord> {
  assertTauri();
  return invoke<ProjectRecord>("create_project_record", {
    name,
    customerName: customerName?.trim() || null,
  });
}

export async function updateProjectRecord(
  projectId: string,
  name: string,
  customerName?: string | null,
): Promise<ProjectRecord> {
  assertTauri();
  return invoke<ProjectRecord>("update_project_record", {
    projectId,
    name,
    customerName: customerName?.trim() || null,
  });
}

export async function deleteProjectRecord(projectId: string): Promise<void> {
  assertTauri();
  return invoke<void>("delete_project_record", { projectId });
}

export async function getProjectDetailRecords(projectId: string): Promise<ProjectRecordsDetail> {
  assertTauri();
  return invoke<ProjectRecordsDetail>("get_project_detail_records", { projectId });
}

export async function archiveProjectEvaluation(
  projectId: string,
  modelCode: string,
  report: ComplianceReport,
): Promise<EvaluationHistoryItem> {
  assertTauri();
  return invoke<EvaluationHistoryItem>("archive_project_evaluation", {
    projectId,
    modelCode,
    report,
  });
}

export async function getProjectEvaluationDetail(
  evaluationId: string,
): Promise<EvaluationHistoryDetail> {
  assertTauri();
  return invoke<EvaluationHistoryDetail>("get_project_evaluation_detail", { evaluationId });
}

export async function deleteProjectEvaluation(evaluationId: string): Promise<void> {
  assertTauri();
  return invoke<void>("delete_project_evaluation", { evaluationId });
}

export async function compareProjectEvaluations(
  olderId: string,
  newerId: string,
): Promise<SnapshotDiffResult> {
  assertTauri();
  return invoke<SnapshotDiffResult>("compare_project_evaluations", { olderId, newerId });
}
