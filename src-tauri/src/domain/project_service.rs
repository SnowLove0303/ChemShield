use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::core::cas::AssessmentMode;
use crate::core::report::{
    CheckOutcome, ComplianceReport, ComplianceReportSummary, OverallVerdict,
    RegulationSectionSummary,
};
use crate::infra::db::{
    open_and_init,
    repo::{
        delete_evaluation_result, delete_project_cascade, get_evaluation_result_by_id,
        get_project_by_id, insert_evaluation_result, list_evaluation_results, list_project_models,
        list_project_summaries, upsert_project, EvaluationResultRecord, ProjectRecord,
        ProjectSummaryRecord,
    },
    DbError,
};

static ID_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedSnapshotRegulationSummary {
    pub regulation_id: String,
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    pub summary: RegulationSectionSummary,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedMatchedRuleVerdict {
    pub group_code: Option<String>,
    pub group_name_zh: Option<String>,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    pub limit_display: String,
    pub scope: Option<String>,
    pub outcome: CheckOutcome,
    pub outcome_label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedItemVerdict {
    pub regulation_id: String,
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub primary_group_name: Option<String>,
    pub primary_rule_mode: Option<String>,
    pub limit_display: String,
    pub scope_note: Option<String>,
    pub outcome: CheckOutcome,
    pub outcome_label: String,
    pub matched_rules: Vec<SanitizedMatchedRuleVerdict>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedItemSummary {
    pub row_number: usize,
    pub cas_no: String,
    pub substance_name_zh: Option<String>,
    pub substance_name_en: Option<String>,
    #[serde(default)]
    pub substance_aliases_zh: Option<String>,
    pub material_note: Option<String>,
    pub assessment_mode: AssessmentMode,
    pub worst_outcome: CheckOutcome,
    pub worst_outcome_label: String,
    pub verdicts: Vec<SanitizedItemVerdict>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedGroupWarning {
    pub regulation_id: String,
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub aggregation_key: String,
    pub label: String,
    pub cas_list: Vec<String>,
    pub limit_display: String,
    pub qualitative_row_count: usize,
    pub outcome: CheckOutcome,
    pub outcome_label: String,
}

/// Option-B evaluation snapshot persisted in `evaluation_results.result_json`.
/// Zero raw concentrations (`content_raw`, `unit`, `input_display`, `converted_ppm_display`) are stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedEvaluationSnapshot {
    pub snapshot_version: String,
    pub sanitized: bool,
    pub project_id: String,
    pub project_name: String,
    pub customer_name: Option<String>,
    pub model_code: String,
    pub evaluated_at: String,
    pub summary: ComplianceReportSummary,
    pub regulations: Vec<SanitizedSnapshotRegulationSummary>,
    pub items: Vec<SanitizedItemSummary>,
    pub group_warnings: Vec<SanitizedGroupWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectModelOverview {
    pub project_id: String,
    pub model_code: String,
    pub evaluation_count: usize,
    pub latest_evaluation_id: String,
    pub latest_evaluated_at: String,
    pub latest_overall_verdict: Option<OverallVerdict>,
    pub latest_verdict_label: String,
    pub latest_fail_count: usize,
    pub latest_warn_count: usize,
    pub latest_review_count: usize,
    pub latest_cas_count: usize,
    pub latest_regulation_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluationHistoryItem {
    pub id: String,
    pub project_id: String,
    pub model_code: String,
    pub country_region: Option<String>,
    pub industry: Option<String>,
    pub evaluated_at: String,
    pub overall_verdict: Option<OverallVerdict>,
    pub verdict_label: String,
    pub regulation_count: usize,
    pub cas_count: usize,
    pub fail_count: usize,
    pub warn_count: usize,
    pub review_count: usize,
    pub regulation_names: Vec<String>,
    pub regulation_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectRecordsDetail {
    pub project: ProjectRecord,
    pub models: Vec<ProjectModelOverview>,
    pub history: Vec<EvaluationHistoryItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluationHistoryDetail {
    pub id: String,
    pub project_id: String,
    pub model_code: String,
    pub country_region: Option<String>,
    pub industry: Option<String>,
    pub evaluated_at: String,
    pub snapshot: SanitizedEvaluationSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationDiffEntry {
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub change_kind: String,
    pub older_version: Option<String>,
    pub newer_version: Option<String>,
    pub older_fail_count: usize,
    pub newer_fail_count: usize,
    pub older_warn_count: usize,
    pub newer_warn_count: usize,
    pub older_review_count: usize,
    pub newer_review_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingDiffEntry {
    pub cas_no: String,
    pub substance_name_zh: Option<String>,
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub primary_group_name: Option<String>,
    pub limit_display: String,
    pub change_kind: String,
    pub older_outcome_label: Option<String>,
    pub newer_outcome_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotDiffResult {
    pub older_id: String,
    pub newer_id: String,
    pub older_model_code: String,
    pub newer_model_code: String,
    pub older_evaluated_at: String,
    pub newer_evaluated_at: String,
    pub older_verdict: OverallVerdict,
    pub newer_verdict: OverallVerdict,
    pub older_verdict_label: String,
    pub newer_verdict_label: String,
    pub regulation_changes: Vec<RegulationDiffEntry>,
    pub finding_changes: Vec<FindingDiffEntry>,
}

fn review_alert_total(summary: &RegulationSectionSummary) -> usize {
    summary.review_count + summary.risk_count + summary.not_whitelisted_count
}

fn index_worst_findings<'a>(
    items: &'a [SanitizedItemSummary],
) -> BTreeMap<(String, String), (&'a SanitizedItemSummary, &'a SanitizedItemVerdict)> {
    let mut map: BTreeMap<(String, String), (&'a SanitizedItemSummary, &'a SanitizedItemVerdict)> =
        BTreeMap::new();
    for item in items {
        for v in &item.verdicts {
            let key = (item.cas_no.clone(), v.regulation_code.clone());
            match map.get(&key) {
                Some((_, existing))
                    if outcome_severity(existing.outcome) >= outcome_severity(v.outcome) => {}
                _ => {
                    map.insert(key, (item, v));
                }
            }
        }
    }
    map
}

fn outcome_label_zh(outcome: CheckOutcome) -> &'static str {
    match outcome {
        CheckOutcome::Fail => "超标",
        CheckOutcome::Risk => "待核实",
        CheckOutcome::ReviewRequired => "限用条件",
        CheckOutcome::NotWhitelisted => "未在白名单",
        CheckOutcome::ControlledQualitative => "受控",
        CheckOutcome::RestrictedWarn => "受限警示",
        CheckOutcome::Pass => "达标",
        CheckOutcome::NotListed => "未受控",
    }
}

fn outcome_severity(outcome: CheckOutcome) -> u8 {
    match outcome {
        CheckOutcome::Fail => 7,
        CheckOutcome::Risk => 6,
        CheckOutcome::NotWhitelisted => 5,
        CheckOutcome::ReviewRequired => 4,
        CheckOutcome::ControlledQualitative => 3,
        CheckOutcome::RestrictedWarn => 2,
        CheckOutcome::Pass => 1,
        CheckOutcome::NotListed => 0,
    }
}

fn generate_record_id(prefix: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{millis}_{seq}")
}

fn current_local_timestamp(conn: &Connection) -> Result<String, String> {
    conn.query_row(
        "SELECT strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')",
        [],
        |row| row.get::<_, String>(0),
    )
    .map_err(|e| e.to_string())
}

fn map_project_db_error(err: DbError, name: &str) -> String {
    if let DbError::Sqlite(ref sq_err) = err {
        let msg = sq_err.to_string();
        if msg.contains("UNIQUE constraint failed") {
            return format!("项目名称“{name}”已存在，请更换其他名称");
        }
    }
    err.to_string()
}

/// Converts a live `ComplianceReport` into an Option-B sanitized audit snapshot with zero concentrations.
pub fn sanitize_report_to_snapshot(
    project: &ProjectRecord,
    model_code: &str,
    evaluated_at: &str,
    report: &ComplianceReport,
) -> SanitizedEvaluationSnapshot {
    let reg_code_by_id: HashMap<&str, &str> = report
        .sections
        .iter()
        .map(|s| (s.regulation_id.as_str(), s.regulation_code.as_str()))
        .collect();

    let regulations: Vec<SanitizedSnapshotRegulationSummary> = report
        .sections
        .iter()
        .map(|sec| SanitizedSnapshotRegulationSummary {
            regulation_id: sec.regulation_id.clone(),
            regulation_code: sec.regulation_code.clone(),
            regulation_name_zh: sec.regulation_name_zh.clone(),
            country_region: sec.country_region.clone(),
            industry: sec.industry.clone(),
            version: sec.version.clone(),
            summary: sec.summary.clone(),
        })
        .collect();

    let mut verdicts_by_row: HashMap<&str, Vec<SanitizedItemVerdict>> = HashMap::new();
    for sec in &report.sections {
        for item in &sec.items {
            let matched_rules = item
                .matched_rules
                .iter()
                .map(|rule| SanitizedMatchedRuleVerdict {
                    group_code: rule.group_code.clone(),
                    group_name_zh: rule.group_name_zh.clone(),
                    substance_name: rule.substance_name.clone(),
                    rule_mode: rule.rule_mode.clone(),
                    limit_display: rule.limit_display.clone(),
                    scope: rule.scope.clone(),
                    outcome: rule.outcome,
                    outcome_label: outcome_label_zh(rule.outcome).to_owned(),
                })
                .collect();

            verdicts_by_row
                .entry(item.row_id.as_str())
                .or_default()
                .push(SanitizedItemVerdict {
                    regulation_id: sec.regulation_id.clone(),
                    regulation_code: sec.regulation_code.clone(),
                    regulation_name_zh: sec.regulation_name_zh.clone(),
                    primary_group_name: item.primary_group_name.clone(),
                    primary_rule_mode: item.primary_rule_mode.clone(),
                    limit_display: item.limit_display.clone(),
                    scope_note: item.scope_note.clone(),
                    outcome: item.outcome,
                    outcome_label: item.outcome_label.clone(),
                    matched_rules,
                });
        }
    }

    let items: Vec<SanitizedItemSummary> = report
        .input_rows
        .iter()
        .map(|row| {
            let verdicts = verdicts_by_row.remove(row.row_id.as_str()).unwrap_or_default();
            let worst_outcome = verdicts
                .iter()
                .map(|v| v.outcome)
                .max_by_key(|o| outcome_severity(*o))
                .unwrap_or(CheckOutcome::NotListed);
            SanitizedItemSummary {
                row_number: row.row_number,
                cas_no: row.cas_no.clone(),
                substance_name_zh: row.substance_name_zh.clone(),
                substance_name_en: row.substance_name_en.clone(),
                substance_aliases_zh: row.substance_aliases_zh.clone(),
                material_note: row.material_note.clone(),
                assessment_mode: row.assessment_mode,
                worst_outcome,
                worst_outcome_label: outcome_label_zh(worst_outcome).to_owned(),
                verdicts,
            }
        })
        .collect();

    let group_warnings = report
        .group_warnings
        .iter()
        .map(|gw| SanitizedGroupWarning {
            regulation_id: gw.regulation_id.clone(),
            regulation_code: reg_code_by_id
                .get(gw.regulation_id.as_str())
                .copied()
                .unwrap_or(gw.regulation_id.as_str())
                .to_owned(),
            regulation_name_zh: gw.regulation_name_zh.clone(),
            aggregation_key: gw.aggregation_key.clone(),
            label: gw.label.clone(),
            cas_list: gw.cas_list.clone(),
            limit_display: gw.limit_display.clone(),
            qualitative_row_count: gw.qualitative_row_count,
            outcome: gw.outcome,
            outcome_label: outcome_label_zh(gw.outcome).to_owned(),
        })
        .collect();

    SanitizedEvaluationSnapshot {
        snapshot_version: "1.0".to_owned(),
        sanitized: true,
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        customer_name: project.customer_name.clone(),
        model_code: model_code.trim().to_owned(),
        evaluated_at: evaluated_at.to_owned(),
        summary: report.summary.clone(),
        regulations,
        items,
        group_warnings,
    }
}

pub fn list_project_overviews(
    db_path: &Path,
    keyword: Option<&str>,
) -> Result<Vec<ProjectSummaryRecord>, String> {
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    list_project_summaries(&conn, keyword).map_err(|e| e.to_string())
}

pub fn create_project(
    db_path: &Path,
    name: &str,
    customer_name: Option<&str>,
) -> Result<ProjectRecord, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("请输入项目名称".to_owned());
    }
    let clean_customer = customer_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let record = ProjectRecord {
        id: generate_record_id("proj"),
        name: clean_name.to_owned(),
        customer_name: clean_customer,
    };
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    upsert_project(&conn, &record).map_err(|e| map_project_db_error(e, clean_name))?;
    Ok(record)
}

pub fn update_project(
    db_path: &Path,
    project_id: &str,
    name: &str,
    customer_name: Option<&str>,
) -> Result<ProjectRecord, String> {
    let clean_id = project_id.trim();
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("项目名称不能为空".to_owned());
    }
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    if get_project_by_id(&conn, clean_id)
        .map_err(|e| e.to_string())?
        .is_none()
    {
        return Err("未找到对应的项目记录".to_owned());
    }
    let clean_customer = customer_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let updated = ProjectRecord {
        id: clean_id.to_owned(),
        name: clean_name.to_owned(),
        customer_name: clean_customer,
    };
    upsert_project(&conn, &updated).map_err(|e| map_project_db_error(e, clean_name))?;
    Ok(updated)
}

pub fn remove_project(db_path: &Path, project_id: &str) -> Result<(), String> {
    let mut conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let changed = delete_project_cascade(&mut conn, project_id.trim()).map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("未找到需要删除的项目记录".to_owned());
    }
    Ok(())
}

pub fn archive_compliance_evaluation(
    db_path: &Path,
    project_id: &str,
    model_code: &str,
    report: &ComplianceReport,
) -> Result<EvaluationHistoryItem, String> {
    let clean_pid = project_id.trim();
    let clean_model = model_code.trim();
    if clean_pid.is_empty() {
        return Err("请先选择归档项目".to_owned());
    }
    if clean_model.is_empty() {
        return Err("请填写配方 / 型号编号".to_owned());
    }

    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let project = get_project_by_id(&conn, clean_pid)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "所选归档项目不存在".to_owned())?;

    let evaluated_at = current_local_timestamp(&conn)?;
    let snapshot = sanitize_report_to_snapshot(&project, clean_model, &evaluated_at, report);
    let result_json =
        serde_json::to_string(&snapshot).map_err(|e| format!("序列化检测快照失败: {e}"))?;

    let mut countries = BTreeSet::new();
    let mut industries = BTreeSet::new();
    for sec in &report.sections {
        for tok in sec.country_region.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            countries.insert(tok.to_owned());
        }
        for tok in sec.industry.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            industries.insert(tok.to_owned());
        }
    }
    let country_region = (!countries.is_empty())
        .then(|| countries.into_iter().collect::<Vec<_>>().join(","));
    let industry = (!industries.is_empty())
        .then(|| industries.into_iter().collect::<Vec<_>>().join(","));

    let record = EvaluationResultRecord {
        id: generate_record_id("eval"),
        project_id: project.id,
        model_code: clean_model.to_owned(),
        country_region,
        industry,
        result_json,
        evaluated_at,
    };
    insert_evaluation_result(&conn, &record).map_err(|e| e.to_string())?;
    Ok(to_history_item(&record, Some(&snapshot)))
}

pub fn get_project_records_detail(
    db_path: &Path,
    project_id: &str,
) -> Result<ProjectRecordsDetail, String> {
    let clean_pid = project_id.trim();
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let project = get_project_by_id(&conn, clean_pid)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "未找到对应的项目记录".to_owned())?;

    let model_rows = list_project_models(&conn, clean_pid).map_err(|e| e.to_string())?;
    let models = model_rows
        .into_iter()
        .map(|row| {
            let parsed = serde_json::from_str::<SanitizedEvaluationSnapshot>(&row.latest_result_json).ok();
            ProjectModelOverview {
                project_id: row.project_id,
                model_code: row.model_code,
                evaluation_count: row.evaluation_count,
                latest_evaluation_id: row.latest_evaluation_id,
                latest_evaluated_at: row.latest_evaluated_at,
                latest_overall_verdict: parsed.as_ref().map(|s| s.summary.overall_verdict),
                latest_verdict_label: parsed
                    .as_ref()
                    .map(|s| s.summary.verdict_label.clone())
                    .unwrap_or_else(|| "历史快照".to_owned()),
                latest_fail_count: parsed.as_ref().map(|s| s.summary.fail_count).unwrap_or(0),
                latest_warn_count: parsed.as_ref().map(|s| s.summary.warn_count).unwrap_or(0),
                latest_review_count: parsed
                    .as_ref()
                    .map(|s| {
                        s.summary.review_count
                            + s.summary.risk_count
                            + s.summary.not_whitelisted_count
                    })
                    .unwrap_or(0),
                latest_cas_count: parsed.as_ref().map(|s| s.summary.cas_count).unwrap_or(0),
                latest_regulation_ids: parsed
                    .as_ref()
                    .map(|s| s.regulations.iter().map(|r| r.regulation_id.clone()).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();

    let eval_rows =
        list_evaluation_results(&conn, Some(clean_pid), None).map_err(|e| e.to_string())?;
    let history = eval_rows
        .into_iter()
        .map(|rec| {
            let parsed = serde_json::from_str::<SanitizedEvaluationSnapshot>(&rec.result_json).ok();
            to_history_item(&rec, parsed.as_ref())
        })
        .collect();

    Ok(ProjectRecordsDetail {
        project,
        models,
        history,
    })
}

pub fn get_evaluation_history_detail(
    db_path: &Path,
    evaluation_id: &str,
) -> Result<EvaluationHistoryDetail, String> {
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let record = get_evaluation_result_by_id(&conn, evaluation_id.trim())
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "未找到对应的检测历史记录".to_owned())?;
    let snapshot: SanitizedEvaluationSnapshot = serde_json::from_str(&record.result_json)
        .map_err(|e| format!("该历史记录格式无法按标准快照解析: {e}"))?;

    Ok(EvaluationHistoryDetail {
        id: record.id,
        project_id: record.project_id,
        model_code: record.model_code,
        country_region: record.country_region,
        industry: record.industry,
        evaluated_at: record.evaluated_at,
        snapshot,
    })
}

pub fn remove_evaluation_history(db_path: &Path, evaluation_id: &str) -> Result<(), String> {
    let conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let changed = delete_evaluation_result(&conn, evaluation_id.trim()).map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("未找到要删除的检测历史记录".to_owned());
    }
    Ok(())
}

pub fn compare_evaluation_history(
    db_path: &Path,
    older_id: &str,
    newer_id: &str,
) -> Result<SnapshotDiffResult, String> {
    let older = get_evaluation_history_detail(db_path, older_id)?;
    let newer = get_evaluation_history_detail(db_path, newer_id)?;
    Ok(diff_snapshots(&older, &newer))
}

fn to_history_item(
    record: &EvaluationResultRecord,
    snapshot: Option<&SanitizedEvaluationSnapshot>,
) -> EvaluationHistoryItem {
    EvaluationHistoryItem {
        id: record.id.clone(),
        project_id: record.project_id.clone(),
        model_code: record.model_code.clone(),
        country_region: record.country_region.clone(),
        industry: record.industry.clone(),
        evaluated_at: record.evaluated_at.clone(),
        overall_verdict: snapshot.map(|s| s.summary.overall_verdict),
        verdict_label: snapshot
            .map(|s| s.summary.verdict_label.clone())
            .unwrap_or_else(|| "历史快照".to_owned()),
        regulation_count: snapshot.map(|s| s.summary.regulation_count).unwrap_or(0),
        cas_count: snapshot.map(|s| s.summary.cas_count).unwrap_or(0),
        fail_count: snapshot.map(|s| s.summary.fail_count).unwrap_or(0),
        warn_count: snapshot.map(|s| s.summary.warn_count).unwrap_or(0),
        review_count: snapshot
            .map(|s| {
                s.summary.review_count + s.summary.risk_count + s.summary.not_whitelisted_count
            })
            .unwrap_or(0),
        regulation_names: snapshot
            .map(|s| {
                s.regulations
                    .iter()
                    .map(|r| r.regulation_name_zh.clone())
                    .collect()
            })
            .unwrap_or_default(),
        regulation_ids: snapshot
            .map(|s| {
                s.regulations
                    .iter()
                    .map(|r| r.regulation_id.clone())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn diff_snapshots(
    older: &EvaluationHistoryDetail,
    newer: &EvaluationHistoryDetail,
) -> SnapshotDiffResult {
    let old_regs: BTreeMap<&str, &SanitizedSnapshotRegulationSummary> = older
        .snapshot
        .regulations
        .iter()
        .map(|r| (r.regulation_code.as_str(), r))
        .collect();
    let new_regs: BTreeMap<&str, &SanitizedSnapshotRegulationSummary> = newer
        .snapshot
        .regulations
        .iter()
        .map(|r| (r.regulation_code.as_str(), r))
        .collect();

    let all_reg_codes: BTreeSet<&str> = old_regs
        .keys()
        .chain(new_regs.keys())
        .copied()
        .collect();

    let mut regulation_changes = Vec::with_capacity(all_reg_codes.len());
    for code in all_reg_codes {
        let reg_name = new_regs
            .get(code)
            .or_else(|| old_regs.get(code))
            .map(|r| r.regulation_name_zh.clone())
            .unwrap_or_else(|| code.to_owned());

        let entry = match (old_regs.get(code), new_regs.get(code)) {
            (None, Some(n)) => RegulationDiffEntry {
                regulation_code: code.to_owned(),
                regulation_name_zh: reg_name,
                change_kind: "ADDED".to_owned(),
                older_version: None,
                newer_version: Some(n.version.clone()),
                older_fail_count: 0,
                newer_fail_count: n.summary.fail_count,
                older_warn_count: 0,
                newer_warn_count: n.summary.warn_count,
                older_review_count: 0,
                newer_review_count: review_alert_total(&n.summary),
            },
            (Some(o), None) => RegulationDiffEntry {
                regulation_code: code.to_owned(),
                regulation_name_zh: reg_name,
                change_kind: "REMOVED".to_owned(),
                older_version: Some(o.version.clone()),
                newer_version: None,
                older_fail_count: o.summary.fail_count,
                newer_fail_count: 0,
                older_warn_count: o.summary.warn_count,
                newer_warn_count: 0,
                older_review_count: review_alert_total(&o.summary),
                newer_review_count: 0,
            },
            (Some(o), Some(n)) => {
                let o_rev = review_alert_total(&o.summary);
                let n_rev = review_alert_total(&n.summary);
                let change_kind = if o.summary.fail_count != n.summary.fail_count
                    || o.summary.warn_count != n.summary.warn_count
                    || o_rev != n_rev
                {
                    "VERDICT_CHANGED"
                } else if o.version != n.version {
                    "VERSION_CHANGED"
                } else {
                    "UNCHANGED"
                };
                RegulationDiffEntry {
                    regulation_code: code.to_owned(),
                    regulation_name_zh: reg_name,
                    change_kind: change_kind.to_owned(),
                    older_version: Some(o.version.clone()),
                    newer_version: Some(n.version.clone()),
                    older_fail_count: o.summary.fail_count,
                    newer_fail_count: n.summary.fail_count,
                    older_warn_count: o.summary.warn_count,
                    newer_warn_count: n.summary.warn_count,
                    older_review_count: o_rev,
                    newer_review_count: n_rev,
                }
            }
            (None, None) => continue,
        };
        regulation_changes.push(entry);
    }

    let old_findings = index_worst_findings(&older.snapshot.items);
    let new_findings = index_worst_findings(&newer.snapshot.items);

    let all_keys: BTreeSet<(String, String)> = old_findings
        .keys()
        .chain(new_findings.keys())
        .cloned()
        .collect();

    let mut finding_changes = Vec::new();
    for key in all_keys {
        let old_pair = old_findings.get(&key).copied();
        let new_pair = new_findings.get(&key).copied();

        let (change_kind, substance_name_zh, reg_name, group_name, limit_display, old_lbl, new_lbl) =
            match (old_pair, new_pair) {
                (Some((oi, ov)), Some((ni, nv))) => {
                    let os = outcome_severity(ov.outcome);
                    let ns = outcome_severity(nv.outcome);
                    if os == ns && os <= 1 {
                        continue;
                    }
                    let kind = if os == ns {
                        "UNCHANGED"
                    } else if ns <= 1 && os >= 2 {
                        "RESOLVED"
                    } else if ns < os {
                        "IMPROVED"
                    } else {
                        "WORSENED"
                    };
                    (
                        kind,
                        ni.substance_name_zh.clone().or_else(|| oi.substance_name_zh.clone()),
                        nv.regulation_name_zh.clone(),
                        nv.primary_group_name.clone().or_else(|| ov.primary_group_name.clone()),
                        nv.limit_display.clone(),
                        Some(ov.outcome_label.clone()),
                        Some(nv.outcome_label.clone()),
                    )
                }
                (Some((oi, ov)), None) => {
                    if outcome_severity(ov.outcome) <= 1 {
                        continue;
                    }
                    (
                        "RESOLVED",
                        oi.substance_name_zh.clone(),
                        ov.regulation_name_zh.clone(),
                        ov.primary_group_name.clone(),
                        ov.limit_display.clone(),
                        Some(ov.outcome_label.clone()),
                        None,
                    )
                }
                (None, Some((ni, nv))) => {
                    if outcome_severity(nv.outcome) <= 1 {
                        continue;
                    }
                    (
                        "NEW_ISSUE",
                        ni.substance_name_zh.clone(),
                        nv.regulation_name_zh.clone(),
                        nv.primary_group_name.clone(),
                        nv.limit_display.clone(),
                        None,
                        Some(nv.outcome_label.clone()),
                    )
                }
                (None, None) => continue,
            };

        finding_changes.push(FindingDiffEntry {
            cas_no: key.0,
            substance_name_zh,
            regulation_code: key.1,
            regulation_name_zh: reg_name,
            primary_group_name: group_name,
            limit_display,
            change_kind: change_kind.to_owned(),
            older_outcome_label: old_lbl,
            newer_outcome_label: new_lbl,
        });
    }

    finding_changes.sort_by_key(|f| match f.change_kind.as_str() {
        "NEW_ISSUE" => 0,
        "WORSENED" => 1,
        "RESOLVED" => 2,
        "IMPROVED" => 3,
        _ => 4,
    });

    SnapshotDiffResult {
        older_id: older.id.clone(),
        newer_id: newer.id.clone(),
        older_model_code: older.model_code.clone(),
        newer_model_code: newer.model_code.clone(),
        older_evaluated_at: older.evaluated_at.clone(),
        newer_evaluated_at: newer.evaluated_at.clone(),
        older_verdict: older.snapshot.summary.overall_verdict,
        newer_verdict: newer.snapshot.summary.overall_verdict,
        older_verdict_label: older.snapshot.summary.verdict_label.clone(),
        newer_verdict_label: newer.snapshot.summary.verdict_label.clone(),
        regulation_changes,
        finding_changes,
    }
}
