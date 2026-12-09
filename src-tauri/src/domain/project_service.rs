use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::core::cas::{AssessmentMode, CasInputRow};
use crate::core::report::{
    CheckOutcome, ComplianceReport, ComplianceReportSummary, OverallVerdict,
    RegulationSectionSummary,
};
use crate::infra::db::{
    open_and_init,
    repo::{
        clear_all_project_records, delete_evaluation_result, delete_project_cascade,
        get_evaluation_result_by_id, get_project_by_id, insert_evaluation_result,
        list_evaluation_results, list_project_models, list_project_summaries, upsert_project,
        EvaluationResultRecord, ProjectRecord, ProjectSummaryRecord,
    },
    DbError,
};

const DEFAULT_WORKSPACE_ID: &str = "default";
const DEFAULT_WORKSPACE_LABEL: &str = "当前系统默认私有库";
const WORKSPACE_REGISTRY_FILE: &str = "workspaces.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPreferences {
    #[serde(default = "default_archive_enabled")]
    pub archive_enabled: bool,
}

fn default_archive_enabled() -> bool {
    true
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            archive_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearProjectsResult {
    pub deleted_projects: usize,
    pub deleted_evaluations: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: String,
    pub label: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct WorkspaceRegistry {
    #[serde(default = "default_active_workspace_id")]
    active_workspace_id: String,
    #[serde(default)]
    workspaces: Vec<WorkspaceRecord>,
}

fn default_active_workspace_id() -> String {
    DEFAULT_WORKSPACE_ID.to_owned()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceEntry {
    pub id: String,
    pub label: String,
    pub is_default: bool,
    pub data_dir: String,
    pub project_count: usize,
    pub evaluation_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceStateSummary {
    pub active_workspace_id: String,
    pub active_workspace_label: String,
    pub active_data_dir: String,
    pub runtime_mode: String,
    pub archive_enabled: bool,
    pub workspaces: Vec<WorkspaceEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredInputRow {
    pub row_id: String,
    pub row_number: usize,
    pub cas_no: String,
    #[serde(default)]
    pub content_raw: Option<String>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub material_note: Option<String>,
    pub input_display: String,
    #[serde(default)]
    pub converted_ppm_display: Option<String>,
    #[serde(default)]
    pub substance_name_zh: Option<String>,
    #[serde(default)]
    pub substance_name_en: Option<String>,
    #[serde(default)]
    pub substance_aliases_zh: Option<String>,
    pub assessment_mode: AssessmentMode,
}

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
    #[serde(default)]
    pub explanation: Option<String>,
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
    #[serde(default)]
    pub explanation: Option<String>,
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
    #[serde(default)]
    pub input_display: Option<String>,
    #[serde(default)]
    pub converted_ppm_display: Option<String>,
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
    #[serde(default)]
    pub combined_ppm_display: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    pub qualitative_row_count: usize,
    pub outcome: CheckOutcome,
    pub outcome_label: String,
}

/// Evaluation snapshot persisted in `evaluation_results.result_json`.
/// Supports full `v2.0` user-retained snapshots (with raw entered CAS/concentrations) while
/// remaining backward-compatible with legacy `v1.0` sanitized snapshots.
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
    #[serde(default)]
    pub input_rows: Vec<StoredInputRow>,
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
        CheckOutcome::NotApplicable => "场景不适用",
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
        CheckOutcome::NotApplicable => 0,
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

pub fn load_user_preferences(prefs_path: &Path) -> UserPreferences {
    match std::fs::read_to_string(prefs_path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => UserPreferences::default(),
    }
}

pub fn save_user_preferences(
    prefs_path: &Path,
    prefs: &UserPreferences,
) -> Result<UserPreferences, String> {
    if let Some(parent) = prefs_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建用户配置目录失败: {e}"))?;
    }
    let payload =
        serde_json::to_string_pretty(prefs).map_err(|e| format!("序列化偏好设置失败: {e}"))?;
    let tmp_path = prefs_path.with_extension("json.tmp");
    std::fs::write(&tmp_path, payload).map_err(|e| format!("写入偏好临时文件失败: {e}"))?;
    std::fs::rename(&tmp_path, prefs_path).map_err(|e| format!("保存偏好设置失败: {e}"))?;
    Ok(prefs.clone())
}

fn load_workspace_registry(base_data_dir: &Path) -> WorkspaceRegistry {
    let path = base_data_dir.join(WORKSPACE_REGISTRY_FILE);
    match std::fs::read_to_string(path) {
        Ok(raw) => {
            let mut reg: WorkspaceRegistry = serde_json::from_str(&raw).unwrap_or_default();
            if reg.active_workspace_id.trim().is_empty() {
                reg.active_workspace_id = DEFAULT_WORKSPACE_ID.to_owned();
            }
            reg
        }
        Err(_) => WorkspaceRegistry::default(),
    }
}

fn save_workspace_registry(base_data_dir: &Path, registry: &WorkspaceRegistry) -> Result<(), String> {
    std::fs::create_dir_all(base_data_dir).map_err(|e| format!("创建用户数据根目录失败: {e}"))?;
    let path = base_data_dir.join(WORKSPACE_REGISTRY_FILE);
    let payload = serde_json::to_string_pretty(registry)
        .map_err(|e| format!("序列化工作区清单失败: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, payload).map_err(|e| format!("写入工作区临时文件失败: {e}"))?;
    std::fs::rename(&tmp_path, path).map_err(|e| format!("保存工作区清单失败: {e}"))?;
    Ok(())
}

pub fn resolve_active_workspace_paths(base_data_dir: &Path) -> (String, String, PathBuf) {
    let reg = load_workspace_registry(base_data_dir);
    if reg.active_workspace_id != DEFAULT_WORKSPACE_ID {
        if let Some(found) = reg
            .workspaces
            .iter()
            .find(|w| w.id == reg.active_workspace_id)
        {
            let dir = base_data_dir.join("workspaces").join(&found.id);
            return (found.id.clone(), found.label.clone(), dir);
        }
    }
    (
        DEFAULT_WORKSPACE_ID.to_owned(),
        DEFAULT_WORKSPACE_LABEL.to_owned(),
        base_data_dir.to_path_buf(),
    )
}

pub fn resolve_workspace_by_id(
    base_data_dir: &Path,
    workspace_id: &str,
) -> Result<(String, String, PathBuf), String> {
    let clean_id = workspace_id.trim();
    if clean_id == DEFAULT_WORKSPACE_ID {
        return Ok((
            DEFAULT_WORKSPACE_ID.to_owned(),
            DEFAULT_WORKSPACE_LABEL.to_owned(),
            base_data_dir.to_path_buf(),
        ));
    }
    let reg = load_workspace_registry(base_data_dir);
    let found = reg
        .workspaces
        .into_iter()
        .find(|w| w.id == clean_id)
        .ok_or_else(|| "未找到目标独立工作区".to_owned())?;
    Ok((
        found.id.clone(),
        found.label,
        base_data_dir.join("workspaces").join(found.id),
    ))
}

pub fn register_user_workspace(
    base_data_dir: &Path,
    label: &str,
) -> Result<(String, String, PathBuf), String> {
    let clean_label = label.trim();
    if clean_label.is_empty() {
        return Err("请输入个人工作区名称".to_owned());
    }
    if clean_label == DEFAULT_WORKSPACE_LABEL {
        return Err("工作区名称与系统默认名称冲突，请更换名称".to_owned());
    }
    let mut reg = load_workspace_registry(base_data_dir);
    if reg
        .workspaces
        .iter()
        .any(|w| w.label.eq_ignore_ascii_case(clean_label))
    {
        return Err(format!("工作区“{clean_label}”已存在，请直接使用或更换名称"));
    }

    let id = generate_record_id("ws");
    let created_at = format!(
        "{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    );
    let dir = base_data_dir.join("workspaces").join(&id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建独立工作区目录失败: {e}"))?;

    reg.workspaces.push(WorkspaceRecord {
        id: id.clone(),
        label: clean_label.to_owned(),
        created_at,
    });
    reg.active_workspace_id = id.clone();
    save_workspace_registry(base_data_dir, &reg)?;
    Ok((id, clean_label.to_owned(), dir))
}

pub fn set_active_workspace_id(base_data_dir: &Path, workspace_id: &str) -> Result<(), String> {
    let mut reg = load_workspace_registry(base_data_dir);
    if workspace_id != DEFAULT_WORKSPACE_ID
        && !reg.workspaces.iter().any(|w| w.id == workspace_id)
    {
        return Err("目标工作区不存在".to_owned());
    }
    reg.active_workspace_id = workspace_id.to_owned();
    save_workspace_registry(base_data_dir, &reg)
}

pub fn remove_user_workspace(
    base_data_dir: &Path,
    workspace_id: &str,
) -> Result<bool, String> {
    let clean_id = workspace_id.trim();
    if clean_id == DEFAULT_WORKSPACE_ID {
        return Err("默认系统私有库不可移除，可使用“彻底清空”清理其中记录".to_owned());
    }
    let mut reg = load_workspace_registry(base_data_dir);
    let orig_len = reg.workspaces.len();
    reg.workspaces.retain(|w| w.id != clean_id);
    if reg.workspaces.len() == orig_len {
        return Err("未找到需要移除的工作区".to_owned());
    }
    let switched_to_default = reg.active_workspace_id == clean_id;
    if switched_to_default {
        reg.active_workspace_id = DEFAULT_WORKSPACE_ID.to_owned();
    }
    save_workspace_registry(base_data_dir, &reg)?;

    let ws_dir = base_data_dir.join("workspaces").join(clean_id);
    if ws_dir.exists() {
        std::fs::remove_dir_all(&ws_dir).map_err(|e| format!("删除工作区目录失败: {e}"))?;
    }
    Ok(switched_to_default)
}

fn inspect_workspace_counts(data_dir: &Path) -> (usize, usize) {
    let db_path = data_dir.join("compliance.db");
    if !db_path.is_file() {
        return (0, 0);
    }
    let Ok(conn) = open_and_init(&db_path) else {
        return (0, 0);
    };
    let proj_cnt = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0);
    let eval_cnt = conn
        .query_row("SELECT COUNT(*) FROM evaluation_results", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap_or(0);
    (
        usize::try_from(proj_cnt).unwrap_or(0),
        usize::try_from(eval_cnt).unwrap_or(0),
    )
}

pub fn list_workspace_state(
    base_data_dir: &Path,
    active_workspace_id: &str,
    active_workspace_label: &str,
    active_data_dir: &Path,
    prefs_path: &Path,
    runtime_mode: &str,
) -> WorkspaceStateSummary {
    let reg = load_workspace_registry(base_data_dir);
    let (def_proj, def_eval) = inspect_workspace_counts(base_data_dir);
    let mut workspaces = vec![WorkspaceEntry {
        id: DEFAULT_WORKSPACE_ID.to_owned(),
        label: DEFAULT_WORKSPACE_LABEL.to_owned(),
        is_default: true,
        data_dir: base_data_dir.to_string_lossy().into_owned(),
        project_count: def_proj,
        evaluation_count: def_eval,
    }];

    for ws in reg.workspaces {
        let dir = base_data_dir.join("workspaces").join(&ws.id);
        let (p_cnt, e_cnt) = inspect_workspace_counts(&dir);
        workspaces.push(WorkspaceEntry {
            id: ws.id,
            label: ws.label,
            is_default: false,
            data_dir: dir.to_string_lossy().into_owned(),
            project_count: p_cnt,
            evaluation_count: e_cnt,
        });
    }

    let prefs = load_user_preferences(prefs_path);
    WorkspaceStateSummary {
        active_workspace_id: active_workspace_id.to_owned(),
        active_workspace_label: active_workspace_label.to_owned(),
        active_data_dir: active_data_dir.to_string_lossy().into_owned(),
        runtime_mode: runtime_mode.to_owned(),
        archive_enabled: prefs.archive_enabled,
        workspaces,
    }
}

pub fn clear_all_user_project_records(db_path: &Path) -> Result<ClearProjectsResult, String> {
    let mut conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    let (deleted_projects, deleted_evaluations) =
        clear_all_project_records(&mut conn).map_err(|e| e.to_string())?;
    Ok(ClearProjectsResult {
        deleted_projects,
        deleted_evaluations,
    })
}

/// Converts a live `ComplianceReport` into a sanitized (`v1.0`) or complete (`v2.0`) snapshot.
pub fn build_evaluation_snapshot(
    project: &ProjectRecord,
    model_code: &str,
    evaluated_at: &str,
    report: &ComplianceReport,
    raw_rows: Option<&[CasInputRow]>,
    include_concentrations: bool,
) -> SanitizedEvaluationSnapshot {
    let reg_code_by_id: HashMap<&str, &str> = report
        .sections
        .iter()
        .map(|s| (s.regulation_id.as_str(), s.regulation_code.as_str()))
        .collect();

    let raw_by_row_id: HashMap<&str, &CasInputRow> = raw_rows
        .unwrap_or(&[])
        .iter()
        .map(|r| (r.row_id.as_str(), r))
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
                    explanation: include_concentrations.then(|| rule.explanation.clone()),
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
                    explanation: include_concentrations.then(|| item.explanation.clone()),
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
                input_display: include_concentrations.then(|| row.input_display.clone()),
                converted_ppm_display: include_concentrations
                    .then(|| row.converted_ppm_display.clone())
                    .flatten(),
                worst_outcome,
                worst_outcome_label: outcome_label_zh(worst_outcome).to_owned(),
                verdicts,
            }
        })
        .collect();

    let input_rows: Vec<StoredInputRow> = if include_concentrations {
        report
            .input_rows
            .iter()
            .map(|row| {
                let raw = raw_by_row_id.get(row.row_id.as_str()).copied();
                StoredInputRow {
                    row_id: row.row_id.clone(),
                    row_number: row.row_number,
                    cas_no: row.cas_no.clone(),
                    content_raw: raw.and_then(|r| r.content_raw.clone()),
                    unit: raw.map(|r| r.unit.clone()).unwrap_or_else(|| "ppm".to_owned()),
                    material_note: row.material_note.clone(),
                    input_display: row.input_display.clone(),
                    converted_ppm_display: row.converted_ppm_display.clone(),
                    substance_name_zh: row.substance_name_zh.clone(),
                    substance_name_en: row.substance_name_en.clone(),
                    substance_aliases_zh: row.substance_aliases_zh.clone(),
                    assessment_mode: row.assessment_mode,
                }
            })
            .collect()
    } else {
        Vec::new()
    };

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
            combined_ppm_display: include_concentrations.then(|| gw.combined_ppm_display.clone()),
            message: include_concentrations.then(|| gw.message.clone()),
            qualitative_row_count: gw.qualitative_row_count,
            outcome: gw.outcome,
            outcome_label: outcome_label_zh(gw.outcome).to_owned(),
        })
        .collect();

    SanitizedEvaluationSnapshot {
        snapshot_version: if include_concentrations {
            "2.0".to_owned()
        } else {
            "1.0".to_owned()
        },
        sanitized: !include_concentrations,
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        customer_name: project.customer_name.clone(),
        model_code: model_code.trim().to_owned(),
        evaluated_at: evaluated_at.to_owned(),
        summary: report.summary.clone(),
        input_rows,
        regulations,
        items,
        group_warnings,
    }
}

/// Converts a live `ComplianceReport` into a `v1.0` sanitized snapshot with zero concentrations.
pub fn sanitize_report_to_snapshot(
    project: &ProjectRecord,
    model_code: &str,
    evaluated_at: &str,
    report: &ComplianceReport,
) -> SanitizedEvaluationSnapshot {
    build_evaluation_snapshot(project, model_code, evaluated_at, report, None, false)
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
    archive_compliance_evaluation_with_options(db_path, None, project_id, model_code, None, report)
}

pub fn archive_compliance_evaluation_with_options(
    db_path: &Path,
    prefs_path: Option<&Path>,
    project_id: &str,
    model_code: &str,
    raw_rows: Option<&[CasInputRow]>,
    report: &ComplianceReport,
) -> Result<EvaluationHistoryItem, String> {
    if let Some(p) = prefs_path {
        if !load_user_preferences(p).archive_enabled {
            return Err("当前已关闭「自动留档检测结果」开关，未写入项目历史".to_owned());
        }
    }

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
    let snapshot =
        build_evaluation_snapshot(&project, clean_model, &evaluated_at, report, raw_rows, true);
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
