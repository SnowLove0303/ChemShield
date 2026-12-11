/// Pure L2 multi-regulation compliance report evaluator.
/// Zero SQLite imports, zero persistence, and zero hardcoded regulation identifiers.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::cas::{
    evaluate_concentration_limit, format_bounds_ppm, format_ppm, unit_scale_to_ppm,
    validate_cas_batch_with_tokens, AssessmentMode, CasInputRow, CasSubjectKind,
    ConcentrationInputKind, LimitComplianceOutcome, NormalizedConcentration, ValidatedCasRow,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportRuleSpec {
    pub rule_id: String,
    pub group_code: Option<String>,
    pub group_name_zh: Option<String>,
    #[serde(default)]
    pub group_kind: Option<String>,
    pub cas_no: String,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    pub limit_value: Option<f64>,
    pub limit_unit: String,
    #[serde(default)]
    pub limit_text: Option<String>,
    pub scope: Option<String>,
    #[serde(default)]
    pub control_type: Option<String>,
    #[serde(default)]
    pub applicable_tags: Vec<String>,
}

/// Pure orthogonal product scenario filter supplied by caller (L1 dimension:value tokens).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioProfile {
    #[serde(default)]
    pub dimensions: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub closed_dimensions: Vec<String>,
}

impl ScenarioProfile {
    pub fn is_empty(&self) -> bool {
        self.dimensions.values().all(|vals| vals.is_empty()) && self.closed_dimensions.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportRegulationSpec {
    pub id: String,
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    pub rules: Vec<ReportRuleSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CheckOutcome {
    Fail,
    Risk,
    ReviewRequired,
    MissingCas,
    NotWhitelisted,
    ControlledQualitative,
    RestrictedWarn,
    Pass,
    NotApplicable,
    NotListed,
}

impl CheckOutcome {
    pub fn severity_rank(self) -> u8 {
        match self {
            Self::Fail => 7,
            Self::Risk => 6,
            Self::NotWhitelisted => 5,
            Self::ReviewRequired => 4,
            Self::MissingCas => 4,
            Self::ControlledQualitative => 3,
            Self::RestrictedWarn => 2,
            Self::Pass => 1,
            Self::NotApplicable => 0,
            Self::NotListed => 0,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Fail => "超标",
            Self::Risk => "待核实",
            Self::ReviewRequired => "限用条件",
            Self::MissingCas => "缺 CAS 待核实",
            Self::NotWhitelisted => "未在白名单",
            Self::ControlledQualitative => "受控",
            Self::RestrictedWarn => "受限警示",
            Self::Pass => "达标",
            Self::NotApplicable => "场景不适用",
            Self::NotListed => "未受控",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OverallVerdict {
    Fail,
    Risk,
    RestrictedAlert,
    QualitativeOnly,
    Pass,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchedRuleSummary {
    pub rule_id: String,
    pub group_code: Option<String>,
    pub group_name_zh: Option<String>,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_type: Option<String>,
    pub limit_display: String,
    pub scope: Option<String>,
    pub outcome: CheckOutcome,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CasNameMetadata {
    pub name_zh: Option<String>,
    pub name_en: Option<String>,
    #[serde(default)]
    pub aliases_zh: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceCheckItem {
    pub row_id: String,
    pub row_number: usize,
    pub cas_no: String,
    #[serde(default)]
    pub subject_kind: CasSubjectKind,
    pub substance_name_zh: Option<String>,
    pub substance_name_en: Option<String>,
    #[serde(default)]
    pub substance_aliases_zh: Option<String>,
    pub substance_name_source: Option<String>,
    pub material_note: Option<String>,
    pub input_display: String,
    pub converted_ppm_display: Option<String>,
    pub assessment_mode: AssessmentMode,
    pub matched_rule_count: usize,
    pub primary_substance_name: Option<String>,
    pub primary_group_name: Option<String>,
    pub primary_rule_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_control_type: Option<String>,
    pub limit_display: String,
    pub scope_note: Option<String>,
    pub outcome: CheckOutcome,
    pub outcome_label: String,
    pub explanation: String,
    pub matched_rules: Vec<MatchedRuleSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupAggregationWarning {
    pub regulation_id: String,
    pub regulation_name_zh: String,
    pub aggregation_key: String,
    pub label: String,
    pub row_numbers: Vec<usize>,
    pub cas_list: Vec<String>,
    pub combined_ppm_display: String,
    pub limit_display: String,
    pub qualitative_row_count: usize,
    pub outcome: CheckOutcome,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegulationSectionSummary {
    pub total_cas_count: usize,
    pub fail_count: usize,
    pub risk_count: usize,
    pub review_count: usize,
    #[serde(default)]
    pub missing_cas_count: usize,
    pub not_whitelisted_count: usize,
    pub qualitative_count: usize,
    #[serde(default)]
    pub warn_count: usize,
    pub pass_count: usize,
    #[serde(default)]
    pub not_applicable_count: usize,
    pub not_listed_count: usize,
    pub has_findings: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegulationReportSection {
    pub regulation_id: String,
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub regulation_name_en: Option<String>,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    pub summary: RegulationSectionSummary,
    pub items: Vec<ComplianceCheckItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportInputRowSummary {
    pub row_id: String,
    pub row_number: usize,
    pub cas_no: String,
    #[serde(default)]
    pub subject_kind: CasSubjectKind,
    pub substance_name_zh: Option<String>,
    pub substance_name_en: Option<String>,
    #[serde(default)]
    pub substance_aliases_zh: Option<String>,
    pub substance_name_source: Option<String>,
    pub material_note: Option<String>,
    pub input_display: String,
    pub converted_ppm_display: Option<String>,
    pub assessment_mode: AssessmentMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceReportSummary {
    pub overall_verdict: OverallVerdict,
    pub verdict_label: String,
    pub regulation_count: usize,
    pub cas_count: usize,
    pub fail_count: usize,
    pub risk_count: usize,
    pub review_count: usize,
    #[serde(default)]
    pub missing_cas_count: usize,
    pub not_whitelisted_count: usize,
    pub qualitative_count: usize,
    #[serde(default)]
    pub warn_count: usize,
    pub pass_count: usize,
    #[serde(default)]
    pub not_applicable_count: usize,
    pub not_listed_count: usize,
    pub group_warning_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub summary: ComplianceReportSummary,
    pub input_rows: Vec<ReportInputRowSummary>,
    pub sections: Vec<RegulationReportSection>,
    pub group_warnings: Vec<GroupAggregationWarning>,
}

struct PreparedInputRow<'a> {
    raw: &'a CasInputRow,
    validated: &'a ValidatedCasRow,
    cas_no: String,
    subject_kind: CasSubjectKind,
    substance_name_zh: Option<String>,
    substance_name_en: Option<String>,
    substance_aliases_zh: Option<String>,
    substance_name_source: Option<String>,
    mode: AssessmentMode,
    input_display: String,
    converted_ppm_display: Option<String>,
}

/// Evaluates validated CAS rows against IoC-injected regulation rule sets purely in memory.
pub fn evaluate_compliance_report(
    rows: &[CasInputRow],
    regulations: &[ReportRegulationSpec],
) -> Result<ComplianceReport, String> {
    evaluate_compliance_report_with_catalog(rows, regulations, &HashMap::new())
}

/// Evaluates validated CAS rows with an injected CAS chemical name dictionary.
pub fn evaluate_compliance_report_with_catalog(
    rows: &[CasInputRow],
    regulations: &[ReportRegulationSpec],
    cas_catalog: &HashMap<String, CasNameMetadata>,
) -> Result<ComplianceReport, String> {
    evaluate_compliance_report_with_options(rows, regulations, cas_catalog, None)
}

/// Evaluates validated CAS rows with an injected CAS dictionary and optional orthogonal scenario filter.
pub fn evaluate_compliance_report_with_options(
    rows: &[CasInputRow],
    regulations: &[ReportRegulationSpec],
    cas_catalog: &HashMap<String, CasNameMetadata>,
    scenario_profile: Option<&ScenarioProfile>,
) -> Result<ComplianceReport, String> {
    evaluate_compliance_report_with_tokens(rows, regulations, cas_catalog, scenario_profile, &[])
}

/// Evaluates validated CAS rows with an injected CAS dictionary, optional scenario filter,
/// and L1-injected undisclosed CAS placeholder tokens.
pub fn evaluate_compliance_report_with_tokens(
    rows: &[CasInputRow],
    regulations: &[ReportRegulationSpec],
    cas_catalog: &HashMap<String, CasNameMetadata>,
    scenario_profile: Option<&ScenarioProfile>,
    undisclosed_tokens: &[&str],
) -> Result<ComplianceReport, String> {
    if regulations.is_empty() {
        return Err("请至少选择 1 部比对法律法规".to_owned());
    }

    let validation = validate_cas_batch_with_tokens(rows, undisclosed_tokens);
    if !validation.can_run_check {
        return Err("CAS 输入存在异常或尚未录入有效 CAS 号，请先修正后再检测".to_owned());
    }

    let mut rule_names_fallback: HashMap<&str, &str> = HashMap::new();
    for reg in regulations {
        for rule in &reg.rules {
            if let Some(name) = rule.substance_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                rule_names_fallback.entry(rule.cas_no.trim()).or_insert(name);
            }
        }
    }

    let prepared_rows: Vec<PreparedInputRow<'_>> = rows
        .iter()
        .zip(validation.rows.iter())
        .filter_map(|(raw, validated)| {
            let cas_no = validated.normalized_cas.clone()?;
            let mode = validated.assessment_mode?;
            let subject_kind = validated.subject_kind;
            let input_display = match raw.content_raw.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(c) => format!("{c} {}", raw.unit.trim()),
                None => "留空（查限值）".to_owned(),
            };
            let converted_ppm_display = validated
                .concentration_bounds
                .as_ref()
                .map(format_bounds_ppm);
            let (substance_name_zh, substance_name_en, substance_aliases_zh, substance_name_source) =
                if subject_kind == CasSubjectKind::Undisclosed {
                    let note = raw
                        .material_note
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned);
                    let src = note.as_ref().map(|_| "MATERIAL_NOTE".to_owned());
                    (note, None, None, src)
                } else {
                    let cat_meta = cas_catalog.get(&cas_no);
                    let fallback_rule_name = rule_names_fallback.get(cas_no.as_str()).copied();
                    let zh = cat_meta.and_then(|m| m.name_zh.clone()).or_else(|| {
                        fallback_rule_name
                            .filter(|s| s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)))
                            .map(ToOwned::to_owned)
                    });
                    let en = cat_meta.and_then(|m| m.name_en.clone()).or_else(|| {
                        fallback_rule_name
                            .filter(|s| !s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)))
                            .map(ToOwned::to_owned)
                    });
                    let aliases = cat_meta.and_then(|m| m.aliases_zh.clone());
                    let source = cat_meta
                        .map(|m| m.source.clone())
                        .or_else(|| fallback_rule_name.map(|_| "MATCHED_RULE".to_owned()));
                    (zh, en, aliases, source)
                };
            Some(PreparedInputRow {
                raw,
                validated,
                cas_no,
                subject_kind,
                substance_name_zh,
                substance_name_en,
                substance_aliases_zh,
                substance_name_source,
                mode,
                input_display,
                converted_ppm_display,
            })
        })
        .collect();

    if prepared_rows.is_empty() {
        return Err("未找到有效 CAS 录入行，无法生成核查报告".to_owned());
    }

    let input_rows: Vec<ReportInputRowSummary> = prepared_rows
        .iter()
        .map(|entry| ReportInputRowSummary {
            row_id: entry.raw.row_id.clone(),
            row_number: entry.validated.row_number,
            cas_no: entry.cas_no.clone(),
            subject_kind: entry.subject_kind,
            substance_name_zh: entry.substance_name_zh.clone(),
            substance_name_en: entry.substance_name_en.clone(),
            substance_aliases_zh: entry.substance_aliases_zh.clone(),
            substance_name_source: entry.substance_name_source.clone(),
            material_note: entry.raw.material_note.clone(),
            input_display: entry.input_display.clone(),
            converted_ppm_display: entry.converted_ppm_display.clone(),
            assessment_mode: entry.mode,
        })
        .collect();

    let mut sections = Vec::with_capacity(regulations.len());
    let mut group_warnings = Vec::new();
    let mut batch_summary = ComplianceReportSummary {
        overall_verdict: OverallVerdict::Pass,
        verdict_label: String::new(),
        regulation_count: regulations.len(),
        cas_count: prepared_rows.len(),
        fail_count: 0,
        risk_count: 0,
        review_count: 0,
        missing_cas_count: 0,
        not_whitelisted_count: 0,
        qualitative_count: 0,
        warn_count: 0,
        pass_count: 0,
        not_applicable_count: 0,
        not_listed_count: 0,
        group_warning_count: 0,
    };

    for reg in regulations {
        let mut rules_by_cas: HashMap<&str, Vec<&ReportRuleSpec>> = HashMap::new();
        for rule in &reg.rules {
            rules_by_cas
                .entry(rule.cas_no.trim())
                .or_default()
                .push(rule);
        }

        let is_whitelist_only =
            !reg.rules.is_empty() && reg.rules.iter().all(|r| r.rule_mode == "WHITELIST");

        let mut sec_summary = RegulationSectionSummary {
            total_cas_count: prepared_rows.len(),
            fail_count: 0,
            risk_count: 0,
            review_count: 0,
            missing_cas_count: 0,
            not_whitelisted_count: 0,
            qualitative_count: 0,
            warn_count: 0,
            pass_count: 0,
            not_applicable_count: 0,
            not_listed_count: 0,
            has_findings: false,
        };

        let mut items = Vec::with_capacity(prepared_rows.len());
        let mut group_hits: BTreeMap<String, Vec<(usize, &PreparedInputRow<'_>, &ReportRuleSpec)>> =
            BTreeMap::new();
        let mut duplicate_cas_hits: BTreeMap<String, Vec<(usize, &PreparedInputRow<'_>, &ReportRuleSpec)>> =
            BTreeMap::new();

        for (p_idx, entry) in prepared_rows.iter().enumerate() {
            if entry.subject_kind == CasSubjectKind::Undisclosed {
                let item = ComplianceCheckItem {
                    row_id: entry.raw.row_id.clone(),
                    row_number: entry.validated.row_number,
                    cas_no: entry.cas_no.clone(),
                    subject_kind: CasSubjectKind::Undisclosed,
                    substance_name_zh: entry.substance_name_zh.clone(),
                    substance_name_en: entry.substance_name_en.clone(),
                    substance_aliases_zh: entry.substance_aliases_zh.clone(),
                    substance_name_source: entry.substance_name_source.clone(),
                    material_note: entry.raw.material_note.clone(),
                    input_display: entry.input_display.clone(),
                    converted_ppm_display: entry.converted_ppm_display.clone(),
                    assessment_mode: entry.mode,
                    matched_rule_count: 0,
                    primary_substance_name: None,
                    primary_group_name: None,
                    primary_rule_mode: None,
                    primary_control_type: None,
                    limit_display: "缺乏 CAS 号".to_owned(),
                    scope_note: None,
                    outcome: CheckOutcome::MissingCas,
                    outcome_label: CheckOutcome::MissingCas.label_zh().to_owned(),
                    explanation: "未提供有效 CAS 号（商业机密或未披露），无法比对当前法规受控物质清单，请向供应商索取完整成分信息或按物质类别人工复核。".to_owned(),
                    matched_rules: Vec::new(),
                };
                tally_outcome(&mut sec_summary, &mut batch_summary, item.outcome);
                items.push(item);
                continue;
            }

            let matched = rules_by_cas
                .get(entry.cas_no.as_str())
                .cloned()
                .unwrap_or_default();

            let item = if matched.is_empty() {
                let outcome = if is_whitelist_only {
                    CheckOutcome::NotWhitelisted
                } else {
                    CheckOutcome::NotListed
                };
                let explanation = if is_whitelist_only {
                    "该物质未纳入此白名单准用清单，请确认适用性。".to_owned()
                } else {
                    "该物质未列入此法规受控物质清单。".to_owned()
                };
                ComplianceCheckItem {
                    row_id: entry.raw.row_id.clone(),
                    row_number: entry.validated.row_number,
                    cas_no: entry.cas_no.clone(),
                    subject_kind: entry.subject_kind,
                    substance_name_zh: entry.substance_name_zh.clone(),
                    substance_name_en: entry.substance_name_en.clone(),
                    substance_aliases_zh: entry.substance_aliases_zh.clone(),
                    substance_name_source: entry.substance_name_source.clone(),
                    material_note: entry.raw.material_note.clone(),
                    input_display: entry.input_display.clone(),
                    converted_ppm_display: entry.converted_ppm_display.clone(),
                    assessment_mode: entry.mode,
                    matched_rule_count: 0,
                    primary_substance_name: None,
                    primary_group_name: None,
                    primary_rule_mode: None,
                    primary_control_type: None,
                    limit_display: "—".to_owned(),
                    scope_note: None,
                    outcome,
                    outcome_label: outcome.label_zh().to_owned(),
                    explanation,
                    matched_rules: Vec::new(),
                }
            } else {
                let mut rule_summaries = Vec::with_capacity(matched.len());
                for rule in &matched {
                    let summary = evaluate_single_rule(entry, rule, scenario_profile);
                    if summary.outcome != CheckOutcome::NotApplicable {
                        let group_bucket = (rule.rule_mode == "GROUP_SUM"
                            || rule.group_kind.as_deref() == Some("ELEMENT"))
                            .then_some(rule.group_code.as_deref())
                            .flatten();
                        if let Some(group_code) = group_bucket {
                            group_hits
                                .entry(group_code.to_owned())
                                .or_default()
                                .push((p_idx, entry, *rule));
                        } else {
                            duplicate_cas_hits
                                .entry(entry.cas_no.clone())
                                .or_default()
                                .push((p_idx, entry, *rule));
                        }
                    }
                    rule_summaries.push(summary);
                }

                let primary = rule_summaries
                    .iter()
                    .max_by_key(|r| r.outcome.severity_rank())
                    .expect("matched is non-empty");
                let scope_note = matched
                    .iter()
                    .zip(rule_summaries.iter())
                    .filter(|(_, s)| {
                        primary.outcome == CheckOutcome::NotApplicable
                            || s.outcome != CheckOutcome::NotApplicable
                    })
                    .filter_map(|(r, _)| r.scope.as_deref().map(str::trim).filter(|s| !s.is_empty()))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>();

                ComplianceCheckItem {
                    row_id: entry.raw.row_id.clone(),
                    row_number: entry.validated.row_number,
                    cas_no: entry.cas_no.clone(),
                    subject_kind: entry.subject_kind,
                    substance_name_zh: entry.substance_name_zh.clone(),
                    substance_name_en: entry.substance_name_en.clone(),
                    substance_aliases_zh: entry.substance_aliases_zh.clone(),
                    substance_name_source: entry.substance_name_source.clone(),
                    material_note: entry.raw.material_note.clone(),
                    input_display: entry.input_display.clone(),
                    converted_ppm_display: entry.converted_ppm_display.clone(),
                    assessment_mode: entry.mode,
                    matched_rule_count: rule_summaries.len(),
                    primary_substance_name: primary.substance_name.clone(),
                    primary_group_name: primary.group_name_zh.clone(),
                    primary_rule_mode: Some(primary.rule_mode.clone()),
                    primary_control_type: primary.control_type.clone(),
                    limit_display: primary.limit_display.clone(),
                    scope_note: if scope_note.is_empty() {
                        None
                    } else {
                        Some(scope_note.join("；"))
                    },
                    outcome: primary.outcome,
                    outcome_label: primary.outcome.label_zh().to_owned(),
                    explanation: primary.explanation.clone(),
                    matched_rules: rule_summaries,
                }
            };

            tally_outcome(&mut sec_summary, &mut batch_summary, item.outcome);
            items.push(item);
        }

        collect_aggregation_warnings(reg, &group_hits, false, &mut group_warnings);
        collect_aggregation_warnings(reg, &duplicate_cas_hits, true, &mut group_warnings);

        sections.push(RegulationReportSection {
            regulation_id: reg.id.clone(),
            regulation_code: reg.code.clone(),
            regulation_name_zh: reg.name_zh.clone(),
            regulation_name_en: reg.name_en.clone(),
            country_region: reg.country_region.clone(),
            industry: reg.industry.clone(),
            version: reg.version.clone(),
            summary: sec_summary,
            items,
        });
    }

    batch_summary.group_warning_count = group_warnings.len();
    let (verdict, label) = compute_overall_verdict(&batch_summary, &group_warnings);
    batch_summary.overall_verdict = verdict;
    batch_summary.verdict_label = label;

    Ok(ComplianceReport {
        summary: batch_summary,
        input_rows,
        sections,
        group_warnings,
    })
}

/// Structural result of set-intersection matching between L1 `dimension:value` tags and `ScenarioProfile`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioMatchState {
    MatchedExplicitly,
    MatchedPassively,
    NotApplicable,
}

/// Pure set-intersection applicability evaluation between L1 `dimension:value` rule tags
/// and caller-supplied `ScenarioProfile`. Zero domain literals.
pub fn evaluate_scenario_match(
    rule_tags: &[String],
    profile: Option<&ScenarioProfile>,
) -> ScenarioMatchState {
    let Some(profile) = profile else {
        return ScenarioMatchState::MatchedPassively;
    };
    if profile.is_empty() || rule_tags.is_empty() {
        return ScenarioMatchState::MatchedPassively;
    }

    let mut rule_by_dim: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for tag in rule_tags {
        if let Some((dim, val)) = tag.split_once(':') {
            let d = dim.trim();
            let v = val.trim();
            if !d.is_empty() && !v.is_empty() {
                rule_by_dim.entry(d).or_default().push(v);
            }
        }
    }
    if rule_by_dim.is_empty() {
        return ScenarioMatchState::MatchedPassively;
    }

    let mut all_explicit = true;
    for (dim, rule_vals) in rule_by_dim {
        let user_vals = profile
            .dimensions
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(dim))
            .map(|(_, v)| v);
        match user_vals {
            Some(selected) if !selected.is_empty() => {
                let intersects = rule_vals
                    .iter()
                    .any(|rv| selected.iter().any(|uv| uv.eq_ignore_ascii_case(rv)));
                if !intersects {
                    return ScenarioMatchState::NotApplicable;
                }
            }
            _ => {
                if profile
                    .closed_dimensions
                    .iter()
                    .any(|cd| cd.eq_ignore_ascii_case(dim))
                {
                    return ScenarioMatchState::NotApplicable;
                }
                all_explicit = false;
            }
        }
    }
    if all_explicit {
        ScenarioMatchState::MatchedExplicitly
    } else {
        ScenarioMatchState::MatchedPassively
    }
}

/// Pure boolean wrapper over `evaluate_scenario_match`.
pub fn rule_matches_scenario(rule_tags: &[String], profile: Option<&ScenarioProfile>) -> bool {
    evaluate_scenario_match(rule_tags, profile) != ScenarioMatchState::NotApplicable
}

fn build_conditional_explanation(
    bounds_opt: Option<&NormalizedConcentration>,
    limit_display: &str,
    has_numeric_limit: bool,
    has_explicit_limit_text: bool,
    scope: Option<&str>,
) -> String {
    let scope_text = scope.map(str::trim).filter(|s| !s.is_empty());
    let measured = bounds_opt.map(format_bounds_ppm);

    match (
        measured.as_deref(),
        has_numeric_limit,
        has_explicit_limit_text,
        scope_text,
    ) {
        (Some(m), true, _, Some(s)) => format!("实测 {m} 未超 {limit_display}；适用条件：{s}"),
        (Some(m), true, _, None) => format!("实测 {m} 未超 {limit_display}，需核对适用条件"),
        (Some(m), false, true, Some(s)) => format!("实测 {m}；法定限值：{limit_display}；{s}"),
        (Some(m), false, true, None) => format!("实测 {m}；法定限值：{limit_display}"),
        (Some(m), false, false, Some(s)) => format!("实测 {m}；适用条件：{s}"),
        (Some(m), false, false, None) => format!("实测 {m}，需核对适用条件"),
        (None, true, _, Some(s)) => format!("限值 {limit_display}（待补含量）；适用条件：{s}"),
        (None, true, _, None) => format!("限值 {limit_display}，待补含量并核对适用条件"),
        (None, false, true, Some(s)) => format!("法定限值：{limit_display}（待补含量）；{s}"),
        (None, false, true, None) => format!("法定限值：{limit_display}（待补含量）"),
        (None, false, false, Some(s)) => format!("适用条件：{s}"),
        (None, false, false, None) => "需核对适用条件".to_owned(),
    }
}

fn evaluate_single_rule(
    entry: &PreparedInputRow<'_>,
    rule: &ReportRuleSpec,
    scenario_profile: Option<&ScenarioProfile>,
) -> MatchedRuleSummary {
    let limit_ppm_opt = rule
        .limit_value
        .and_then(|val| unit_scale_to_ppm(&rule.limit_unit).map(|f| (val, val * f)));
    let explicit_limit_text = rule
        .limit_text
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let has_explicit_limit_text = explicit_limit_text.is_some();
    let limit_display = format_rule_limit(
        rule.limit_value,
        &rule.limit_unit,
        &rule.rule_mode,
        explicit_limit_text,
    );

    let scenario_match = evaluate_scenario_match(&rule.applicable_tags, scenario_profile);
    if scenario_match == ScenarioMatchState::NotApplicable {
        let explanation = match rule.scope.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => format!("当前产品场景不适用（该条款仅适用于：{s}）"),
            None => "当前产品场景不适用".to_owned(),
        };
        return MatchedRuleSummary {
            rule_id: rule.rule_id.clone(),
            group_code: rule.group_code.clone(),
            group_name_zh: rule.group_name_zh.clone(),
            substance_name: rule.substance_name.clone(),
            rule_mode: rule.rule_mode.clone(),
            control_type: rule.control_type.clone(),
            limit_display,
            scope: rule.scope.clone(),
            outcome: CheckOutcome::NotApplicable,
            explanation,
        };
    }

    let is_conditional = rule.rule_mode == "CONDITIONAL";
    let is_whitelist = rule.rule_mode == "WHITELIST";

    let (outcome, explanation) = match (entry.validated.concentration_bounds.as_ref(), limit_ppm_opt) {
        (None, Some(_)) => {
            if is_conditional {
                (
                    CheckOutcome::ReviewRequired,
                    build_conditional_explanation(
                        None,
                        &limit_display,
                        true,
                        has_explicit_limit_text,
                        rule.scope.as_deref(),
                    ),
                )
            } else {
                (
                    CheckOutcome::ControlledQualitative,
                    format!("列入受限清单（限值 {limit_display}），待补含量"),
                )
            }
        }
        (None, None) => {
            if is_whitelist {
                (
                    CheckOutcome::Pass,
                    "列入准用白名单，无附加含量上限".to_owned(),
                )
            } else if is_conditional {
                (
                    CheckOutcome::ReviewRequired,
                    build_conditional_explanation(
                        None,
                        &limit_display,
                        false,
                        has_explicit_limit_text,
                        rule.scope.as_deref(),
                    ),
                )
            } else {
                (
                    CheckOutcome::ControlledQualitative,
                    "列入受限禁用清单，未设豁免限值".to_owned(),
                )
            }
        }
        (Some(bounds), Some((_raw_val, limit_ppm))) => {
            match evaluate_concentration_limit(bounds, limit_ppm, true) {
                LimitComplianceOutcome::Fail => (
                    CheckOutcome::Fail,
                    format!(
                        "实测 {} 超出限值 {limit_display}",
                        format_bounds_ppm(bounds)
                    ),
                ),
                LimitComplianceOutcome::PossibleExceedance => (
                    CheckOutcome::Risk,
                    format!(
                        "区间 {} 跨越或逼近 {limit_display}，请核实",
                        format_bounds_ppm(bounds)
                    ),
                ),
                LimitComplianceOutcome::Pass => {
                    if is_whitelist {
                        (
                            CheckOutcome::Pass,
                            format!(
                                "白名单准用，{} 符合 {limit_display}",
                                format_bounds_ppm(bounds)
                            ),
                        )
                    } else if is_conditional {
                        if scenario_match == ScenarioMatchState::MatchedExplicitly && limit_ppm == 0.0
                        {
                            (
                                CheckOutcome::RestrictedWarn,
                                "匹配所选场景（0 ppm），注意不得刻意添加".to_owned(),
                            )
                        } else {
                            (
                                CheckOutcome::ReviewRequired,
                                build_conditional_explanation(
                                    Some(bounds),
                                    &limit_display,
                                    true,
                                    has_explicit_limit_text,
                                    rule.scope.as_deref(),
                                ),
                            )
                        }
                    } else {
                        (
                            CheckOutcome::RestrictedWarn,
                            format!(
                                "列入受限清单（{} / 限值 {limit_display}），暂未超限仍需管控",
                                format_bounds_ppm(bounds)
                            ),
                        )
                    }
                }
            }
        }
        (Some(bounds), None) => {
            if is_whitelist {
                (
                    CheckOutcome::Pass,
                    "列入准用白名单，无附加含量上限".to_owned(),
                )
            } else if is_conditional {
                (
                    CheckOutcome::ReviewRequired,
                    build_conditional_explanation(
                        Some(bounds),
                        &limit_display,
                        false,
                        has_explicit_limit_text,
                        rule.scope.as_deref(),
                    ),
                )
            } else {
                match evaluate_concentration_limit(bounds, 0.0, true) {
                    LimitComplianceOutcome::Fail => (
                        CheckOutcome::Fail,
                        format!(
                            "受限禁用物质（无豁免限值），实测含 {}",
                            format_bounds_ppm(bounds)
                        ),
                    ),
                    LimitComplianceOutcome::PossibleExceedance => (
                        CheckOutcome::Risk,
                        format!(
                            "受限禁用物质（无豁免限值），{} 无法排除检出风险",
                            format_bounds_ppm(bounds)
                        ),
                    ),
                    LimitComplianceOutcome::Pass => (
                        CheckOutcome::RestrictedWarn,
                        "列入受限禁用清单（0 ppm），注意不得刻意添加".to_owned(),
                    ),
                }
            }
        }
    };

    MatchedRuleSummary {
        rule_id: rule.rule_id.clone(),
        group_code: rule.group_code.clone(),
        group_name_zh: rule.group_name_zh.clone(),
        substance_name: rule.substance_name.clone(),
        rule_mode: rule.rule_mode.clone(),
        control_type: rule.control_type.clone(),
        limit_display,
        scope: rule.scope.clone(),
        outcome,
        explanation,
    }
}

fn collect_aggregation_warnings(
    reg: &ReportRegulationSpec,
    buckets: &BTreeMap<String, Vec<(usize, &PreparedInputRow<'_>, &ReportRuleSpec)>>,
    is_same_cas_fallback: bool,
    out: &mut Vec<GroupAggregationWarning>,
) {
    for (key, hits) in buckets {
        // Deduplicate by prepared row index so multiple rules in the same group for 1 input row don't double-count.
        let mut by_row: BTreeMap<usize, (&PreparedInputRow<'_>, &ReportRuleSpec)> = BTreeMap::new();
        for (p_idx, entry, rule) in hits {
            by_row.entry(*p_idx).or_insert((*entry, *rule));
        }

        if by_row.len() < 2 {
            continue;
        }

        let strictest_rule_limit = hits
            .iter()
            .filter_map(|(_, _, r)| {
                r.limit_value
                    .and_then(|v| unit_scale_to_ppm(&r.limit_unit).map(|f| (v, v * f, r)))
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        let Some((_raw_val, limit_ppm, sample_rule)) = strictest_rule_limit else {
            continue;
        };

        let mut sum_low = 0.0_f64;
        let mut sum_high: Option<f64> = Some(0.0);
        let mut any_strict_low = false;
        let mut any_strict_high = false;
        let mut quant_rows = 0usize;
        let mut qual_rows = 0usize;
        let mut row_numbers = Vec::with_capacity(by_row.len());
        let mut cas_set = BTreeSet::new();

        for (entry, _rule) in by_row.values() {
            row_numbers.push(entry.validated.row_number);
            cas_set.insert(entry.cas_no.clone());
            if let Some(bounds) = entry.validated.concentration_bounds.as_ref() {
                quant_rows += 1;
                sum_low += bounds.lower_ppm;
                if !bounds.lower_inclusive {
                    any_strict_low = true;
                }
                sum_high = match (sum_high, bounds.upper_ppm) {
                    (Some(acc), Some(u)) => {
                        if !bounds.upper_inclusive {
                            any_strict_high = true;
                        }
                        Some(acc + u)
                    }
                    _ => None,
                };
            } else {
                qual_rows += 1;
                sum_high = None;
            }
        }

        if quant_rows == 0 {
            continue;
        }

        let combined_kind = match (sum_high, any_strict_low, any_strict_high) {
            (None, true, _) => ConcentrationInputKind::GreaterThan,
            (None, false, _) => ConcentrationInputKind::GreaterOrEqual,
            (Some(u), false, false) if (u - sum_low).abs() <= 1e-9 => ConcentrationInputKind::Exact,
            (Some(_), _, _) => ConcentrationInputKind::Range,
        };
        let combined_bounds = NormalizedConcentration {
            kind: combined_kind,
            lower_ppm: sum_low,
            lower_inclusive: !any_strict_low,
            upper_ppm: sum_high,
            upper_inclusive: !any_strict_high,
        };

        let combined_outcome = match evaluate_concentration_limit(&combined_bounds, limit_ppm, true) {
            LimitComplianceOutcome::Fail => CheckOutcome::Fail,
            LimitComplianceOutcome::PossibleExceedance => CheckOutcome::Risk,
            LimitComplianceOutcome::Pass => continue,
        };

        let combined_ppm_display = format_bounds_ppm(&combined_bounds);
        let limit_display = format_rule_limit(
            sample_rule.limit_value,
            &sample_rule.limit_unit,
            &sample_rule.rule_mode,
            sample_rule.limit_text.as_deref(),
        );
        let label = if is_same_cas_fallback {
            format!("同 CAS 重复累加（{key}）")
        } else {
            sample_rule
                .group_name_zh
                .clone()
                .unwrap_or_else(|| key.clone())
        };
        let row_desc = row_numbers
            .iter()
            .map(|n| format!("第 {n} 行"))
            .collect::<Vec<_>>()
            .join("、");
        let qual_suffix = if qual_rows > 0 {
            format!("（另有 {qual_rows} 行未填含量）")
        } else {
            String::new()
        };
        let action_hint = if combined_outcome == CheckOutcome::Fail {
            "合并超标"
        } else {
            "合并待核实"
        };

        out.push(GroupAggregationWarning {
            regulation_id: reg.id.clone(),
            regulation_name_zh: reg.name_zh.clone(),
            aggregation_key: key.clone(),
            label: label.clone(),
            row_numbers,
            cas_list: cas_set.into_iter().collect(),
            combined_ppm_display: combined_ppm_display.clone(),
            limit_display: limit_display.clone(),
            qualitative_row_count: qual_rows,
            outcome: combined_outcome,
            message: format!(
                "{row_desc}「{label}」合计 {combined_ppm_display}{qual_suffix}（限值 {limit_display}），{action_hint}"
            ),
        });
    }
}

fn tally_outcome(
    sec: &mut RegulationSectionSummary,
    batch: &mut ComplianceReportSummary,
    outcome: CheckOutcome,
) {
    match outcome {
        CheckOutcome::Fail => {
            sec.fail_count += 1;
            sec.has_findings = true;
            batch.fail_count += 1;
        }
        CheckOutcome::Risk => {
            sec.risk_count += 1;
            sec.has_findings = true;
            batch.risk_count += 1;
        }
        CheckOutcome::ReviewRequired => {
            sec.review_count += 1;
            sec.has_findings = true;
            batch.review_count += 1;
        }
        CheckOutcome::MissingCas => {
            sec.missing_cas_count += 1;
            sec.has_findings = true;
            batch.missing_cas_count += 1;
        }
        CheckOutcome::NotWhitelisted => {
            sec.not_whitelisted_count += 1;
            sec.has_findings = true;
            batch.not_whitelisted_count += 1;
        }
        CheckOutcome::ControlledQualitative => {
            sec.qualitative_count += 1;
            sec.has_findings = true;
            batch.qualitative_count += 1;
        }
        CheckOutcome::RestrictedWarn => {
            sec.warn_count += 1;
            sec.has_findings = true;
            batch.warn_count += 1;
        }
        CheckOutcome::Pass => {
            sec.pass_count += 1;
            batch.pass_count += 1;
        }
        CheckOutcome::NotApplicable => {
            sec.not_applicable_count += 1;
            batch.not_applicable_count += 1;
        }
        CheckOutcome::NotListed => {
            sec.not_listed_count += 1;
            batch.not_listed_count += 1;
        }
    }
}

fn compute_overall_verdict(
    summary: &ComplianceReportSummary,
    warnings: &[GroupAggregationWarning],
) -> (OverallVerdict, String) {
    if summary.fail_count > 0 || warnings.iter().any(|w| w.outcome == CheckOutcome::Fail) {
        (OverallVerdict::Fail, "存在超标项".to_owned())
    } else if summary.risk_count > 0
        || summary.review_count > 0
        || summary.not_whitelisted_count > 0
        || warnings.iter().any(|w| w.outcome == CheckOutcome::Risk)
    {
        let label = if summary.missing_cas_count > 0 {
            "存在待核实及缺 CAS 项"
        } else {
            "存在待核实项"
        };
        (OverallVerdict::Risk, label.to_owned())
    } else if summary.missing_cas_count > 0 {
        (OverallVerdict::Risk, "存在缺 CAS 待核实项".to_owned())
    } else if summary.warn_count > 0 {
        (OverallVerdict::RestrictedAlert, "含受限物质（暂未超限）".to_owned())
    } else if summary.qualitative_count > 0 {
        (OverallVerdict::QualitativeOnly, "受控待补含量".to_owned())
    } else {
        (OverallVerdict::Pass, "未见超标".to_owned())
    }
}

fn format_rule_limit(
    limit_value: Option<f64>,
    limit_unit: &str,
    rule_mode: &str,
    limit_text: Option<&str>,
) -> String {
    let Some(val) = limit_value else {
        if let Some(text) = limit_text.map(str::trim).filter(|s| !s.is_empty()) {
            return text.to_owned();
        }
        return match rule_mode {
            "WHITELIST" => "准用".to_owned(),
            "CONDITIONAL" => "按适用条件".to_owned(),
            _ => "全面禁用".to_owned(),
        };
    };

    let unit_trimmed = limit_unit.trim();
    if let Some(scale) = unit_scale_to_ppm(unit_trimmed) {
        let ppm = val * scale;
        if unit_trimmed.eq_ignore_ascii_case("ppm") || unit_trimmed.is_empty() {
            format!("≤ {} ppm", format_ppm(ppm))
        } else {
            format!("≤ {val} {unit_trimmed} ({} ppm)", format_ppm(ppm))
        }
    } else {
        format!("≤ {val} {unit_trimmed}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_regulations() -> Vec<ReportRegulationSpec> {
        vec![
            ReportRegulationSpec {
                id: "reg-rohs".into(),
                code: "TEST_ROHS".into(),
                name_zh: "电子电器有害物质限制测试标准".into(),
                name_en: None,
                country_region: "EU".into(),
                industry: "电子电器".into(),
                version: "2026".into(),
                rules: vec![
                    ReportRuleSpec {
                        rule_id: "r-pb".into(),
                        group_code: Some("ELM_PB".into()),
                        group_name_zh: Some("铅及其化合物".into()),
                        group_kind: Some("ELEMENT".into()),
                        cas_no: "7439-92-1".into(),
                        substance_name: Some("铅".into()),
                        rule_mode: "BLACKLIST".into(),
                        limit_value: Some(1000.0),
                        limit_unit: "ppm".into(),
                    limit_text: None,
                        scope: Some("均质材料".into()),
                        control_type: None,
                        applicable_tags: Vec::new(),
                    },
                    ReportRuleSpec {
                        rule_id: "r-dehp".into(),
                        group_code: Some("SUB_DEHP".into()),
                        group_name_zh: Some("邻苯二甲酸二(2-乙基己基)酯".into()),
                        group_kind: Some("ELEMENT".into()),
                        cas_no: "117-81-7".into(),
                        substance_name: Some("DEHP".into()),
                        rule_mode: "BLACKLIST".into(),
                        limit_value: Some(0.1),
                        limit_unit: "%".into(),
                    limit_text: None,
                        scope: Some("增塑材料".into()),
                        control_type: None,
                        applicable_tags: Vec::new(),
                    },
                    ReportRuleSpec {
                        rule_id: "r-pbb-1".into(),
                        group_code: Some("GRP_PBBS".into()),
                        group_name_zh: Some("多溴联苯 (PBBs)".into()),
                        group_kind: Some("GROUP".into()),
                        cas_no: "59536-65-1".into(),
                        substance_name: Some("PBB 混合物".into()),
                        rule_mode: "GROUP_SUM".into(),
                        limit_value: Some(1000.0),
                        limit_unit: "ppm".into(),
                    limit_text: None,
                        scope: None,
                        control_type: None,
                        applicable_tags: Vec::new(),
                    },
                    ReportRuleSpec {
                        rule_id: "r-pbb-2".into(),
                        group_code: Some("GRP_PBBS".into()),
                        group_name_zh: Some("多溴联苯 (PBBs)".into()),
                        group_kind: Some("GROUP".into()),
                        cas_no: "13654-09-6".into(),
                        substance_name: Some("十溴联苯".into()),
                        rule_mode: "GROUP_SUM".into(),
                        limit_value: Some(1000.0),
                        limit_unit: "ppm".into(),
                    limit_text: None,
                        scope: None,
                        control_type: None,
                        applicable_tags: Vec::new(),
                    },
                ],
            },
            ReportRegulationSpec {
                id: "reg-whitelist".into(),
                code: "TEST_WL".into(),
                name_zh: "准用添加剂白名单测试".into(),
                name_en: None,
                country_region: "CN".into(),
                industry: "食品接触".into(),
                version: "2026".into(),
                rules: vec![ReportRuleSpec {
                    rule_id: "wl-1".into(),
                    group_code: None,
                    group_name_zh: None,
                    group_kind: None,
                    cas_no: "7732-18-5".into(),
                    substance_name: Some("纯水".into()),
                    rule_mode: "WHITELIST".into(),
                    limit_value: None,
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: None,
                    control_type: None,
                    applicable_tags: Vec::new(),
                }],
            },
        ]
    }

    #[test]
    fn evaluates_qualitative_range_risk_group_sum_and_whitelist() {
        let rows = vec![
            CasInputRow {
                row_id: "row-pb".into(),
                cas_no: "7439-92-1".into(),
                content_raw: None,
                unit: "%".into(),
                material_note: Some("焊料".into()),
            },
            CasInputRow {
                row_id: "row-dehp".into(),
                cas_no: "117-81-7".into(),
                content_raw: Some("0.05-0.2".into()),
                unit: "%".into(),
                material_note: Some("增塑剂".into()),
            },
            CasInputRow {
                row_id: "row-pbb1".into(),
                cas_no: "59536-65-1".into(),
                content_raw: Some("0.06".into()),
                unit: "%".into(),
                material_note: Some("阻燃剂A".into()),
            },
            CasInputRow {
                row_id: "row-pbb2".into(),
                cas_no: "13654-09-6".into(),
                content_raw: Some("0.06".into()),
                unit: "%".into(),
                material_note: Some("阻燃剂B".into()),
            },
            CasInputRow {
                row_id: "row-water".into(),
                cas_no: "7732-18-5".into(),
                content_raw: Some("＞40".into()),
                unit: "%".into(),
                material_note: Some("溶剂".into()),
            },
        ];

        let regs = sample_regulations();
        let report = evaluate_compliance_report(&rows, &regs).expect("valid report");

        assert_eq!(report.summary.overall_verdict, OverallVerdict::Fail);
        assert_eq!(report.summary.cas_count, 5);
        assert_eq!(report.summary.regulation_count, 2);

        let rohs_items = &report.sections[0].items;
        assert_eq!(rohs_items[0].outcome, CheckOutcome::ControlledQualitative);
        assert_eq!(rohs_items[0].limit_display, "≤ 1000 ppm");
        assert_eq!(rohs_items[1].outcome, CheckOutcome::Risk);
        assert_eq!(rohs_items[2].outcome, CheckOutcome::RestrictedWarn);
        assert_eq!(rohs_items[3].outcome, CheckOutcome::RestrictedWarn);
        assert_eq!(rohs_items[4].outcome, CheckOutcome::NotListed);

        assert_eq!(report.group_warnings.len(), 1);
        assert_eq!(report.group_warnings[0].aggregation_key, "GRP_PBBS");
        assert_eq!(report.group_warnings[0].outcome, CheckOutcome::Fail);
        assert_eq!(report.group_warnings[0].combined_ppm_display, "1200 ppm");

        let wl_items = &report.sections[1].items;
        assert_eq!(wl_items[0].outcome, CheckOutcome::NotWhitelisted);
        assert_eq!(wl_items[4].outcome, CheckOutcome::Pass);
    }

    #[test]
    fn warns_when_restricted_substance_is_below_limit_while_keeping_whitelist_pass() {
        let rows = vec![
            CasInputRow {
                row_id: "low-pb".into(),
                cas_no: "7439-92-1".into(),
                content_raw: Some("0.01".into()),
                unit: "%".into(),
                material_note: Some("微量杂质".into()),
            },
            CasInputRow {
                row_id: "safe-solvent".into(),
                cas_no: "108-01-0".into(),
                content_raw: Some("2.5".into()),
                unit: "%".into(),
                material_note: None,
            },
        ];
        let rohs_only = vec![sample_regulations().into_iter().next().unwrap()];
        let report = evaluate_compliance_report(&rows, &rohs_only).expect("valid report");

        assert_eq!(report.summary.overall_verdict, OverallVerdict::RestrictedAlert);
        assert_eq!(report.summary.verdict_label, "含受限物质（暂未超限）");
        assert_eq!(report.summary.warn_count, 1);
        assert_eq!(report.sections[0].items[0].outcome, CheckOutcome::RestrictedWarn);
        assert_eq!(report.sections[0].items[0].outcome_label, "受限警示");
        assert!(report.sections[0].items[0].explanation.contains("受限清单"));
        assert_eq!(report.sections[0].items[1].outcome, CheckOutcome::NotListed);
    }

    #[test]
    fn rejects_empty_regulations_or_invalid_cas_batch() {
        let rows = vec![CasInputRow {
            row_id: "bad".into(),
            cas_no: "7439-92-2".into(),
            content_raw: None,
            unit: "%".into(),
            material_note: None,
        }];
        let regs = sample_regulations();
        assert!(evaluate_compliance_report(&rows, &regs).is_err());

        let valid_rows = vec![CasInputRow {
            row_id: "ok".into(),
            cas_no: "7439-92-1".into(),
            content_raw: None,
            unit: "%".into(),
            material_note: None,
        }];
        assert!(evaluate_compliance_report(&valid_rows, &[]).is_err());
    }

    #[test]
    fn attaches_catalog_chinese_names_to_unlisted_and_controlled_items() {
        let rows = vec![
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "64742-95-6".into(),
                content_raw: Some("25".into()),
                unit: "%".into(),
                material_note: Some("芳香溶剂".into()),
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "7732-18-5".into(),
                content_raw: None,
                unit: "%".into(),
                material_note: None,
            },
        ];
        let mut catalog = HashMap::new();
        catalog.insert(
            "64742-95-6".to_owned(),
            CasNameMetadata {
                name_zh: Some("轻芳烃溶剂石脑油(石油)".to_owned()),
                name_en: Some("Solvent naphtha, petroleum, light arom.".to_owned()),
                aliases_zh: Some("溶剂石脑油".to_owned()),
                source: "IECSC".to_owned(),
            },
        );
        catalog.insert(
            "7732-18-5".to_owned(),
            CasNameMetadata {
                name_zh: Some("水".to_owned()),
                name_en: Some("Water".to_owned()),
                aliases_zh: None,
                source: "IECSC".to_owned(),
            },
        );

        let regs = vec![sample_regulations().into_iter().next().unwrap()];
        let report = evaluate_compliance_report_with_catalog(&rows, &regs, &catalog).unwrap();
        assert_eq!(
            report.input_rows[0].substance_name_zh.as_deref(),
            Some("轻芳烃溶剂石脑油(石油)")
        );
        assert_eq!(
            report.input_rows[0].substance_aliases_zh.as_deref(),
            Some("溶剂石脑油")
        );
        assert_eq!(report.sections[0].items[0].outcome, CheckOutcome::NotListed);
        assert_eq!(
            report.sections[0].items[0].substance_name_zh.as_deref(),
            Some("轻芳烃溶剂石脑油(石油)")
        );
        assert_eq!(
            report.sections[0].items[0].substance_aliases_zh.as_deref(),
            Some("溶剂石脑油")
        );
        assert_eq!(
            report.sections[0].items[1].substance_name_zh.as_deref(),
            Some("水")
        );
        assert_eq!(report.sections[0].items[1].substance_aliases_zh, None);
    }

    #[test]
    fn conditional_without_bulk_limit_returns_review_and_category_groups_do_not_cross_sum() {
        let reg = ReportRegulationSpec {
            id: "reg-cond-cat".into(),
            code: "TEST_ORTHO_CAT".into(),
            name_zh: "条件与分类分组正交测试".into(),
            name_en: None,
            country_region: "EU".into(),
            industry: "通用".into(),
            version: "2026".into(),
            rules: vec![
                ReportRuleSpec {
                    rule_id: "cond-no-limit".into(),
                    group_code: Some("GRP_COND_CAT".into()),
                    group_name_zh: Some("非质量限值条件组".into()),
                    group_kind: Some("GROUP".into()),
                    cas_no: "7440-02-0".into(),
                    substance_name: Some("镍".into()),
                    rule_mode: "CONDITIONAL".into(),
                    limit_value: None,
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("释放量条件".into()),
                    control_type: Some("SCENARIO_BAN".into()),
                    applicable_tags: vec!["contact:skin_contact".into()],
                },
                ReportRuleSpec {
                    rule_id: "cat-bl-strict".into(),
                    group_code: Some("GRP_MIXED_CAT".into()),
                    group_name_zh: Some("混合限值分类组".into()),
                    group_kind: Some("GROUP".into()),
                    cas_no: "7440-43-9".into(),
                    substance_name: Some("镉".into()),
                    rule_mode: "BLACKLIST".into(),
                    limit_value: Some(1.0),
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("子场景A".into()),
                    control_type: None,
                    applicable_tags: Vec::new(),
                },
                ReportRuleSpec {
                    rule_id: "cat-bl-mild-1".into(),
                    group_code: Some("GRP_MIXED_CAT".into()),
                    group_name_zh: Some("混合限值分类组".into()),
                    group_kind: Some("GROUP".into()),
                    cas_no: "50-00-0".into(),
                    substance_name: Some("甲醛".into()),
                    rule_mode: "BLACKLIST".into(),
                    limit_value: Some(75.0),
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("子场景B".into()),
                    control_type: None,
                    applicable_tags: Vec::new(),
                },
                ReportRuleSpec {
                    rule_id: "cat-bl-mild-2".into(),
                    group_code: Some("GRP_MIXED_CAT".into()),
                    group_name_zh: Some("混合限值分类组".into()),
                    group_kind: Some("GROUP".into()),
                    cas_no: "127-19-5".into(),
                    substance_name: Some("N,N-二甲基乙酰胺".into()),
                    rule_mode: "BLACKLIST".into(),
                    limit_value: Some(3000.0),
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("子场景C".into()),
                    control_type: None,
                    applicable_tags: Vec::new(),
                },
            ],
        };

        // Positive measurement on CONDITIONAL without limit -> ReviewRequired (not Fail);
        // Two distinct chemicals in the same category GROUP (limits 75 & 3000 alongside a 1 ppm rule) -> no cross-CAS Fail!
        let rows = vec![
            CasInputRow {
                row_id: "r-ni".into(),
                cas_no: "7440-02-0".into(),
                content_raw: Some("25".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r-ch2o".into(),
                cas_no: "50-00-0".into(),
                content_raw: Some("20".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r-dmac".into(),
                cas_no: "127-19-5".into(),
                content_raw: Some("50".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ];

        let report = evaluate_compliance_report(&rows, std::slice::from_ref(&reg)).unwrap();
        assert_eq!(report.sections[0].items[0].outcome, CheckOutcome::ReviewRequired);
        assert_eq!(report.sections[0].items[1].outcome, CheckOutcome::RestrictedWarn);
        assert_eq!(report.sections[0].items[2].outcome, CheckOutcome::RestrictedWarn);
        assert!(report.group_warnings.is_empty());
        assert_eq!(report.summary.overall_verdict, OverallVerdict::Risk);

        // Same CAS split across two rows still triggers duplicate_cas_hits aggregation!
        let dup_rows = vec![
            CasInputRow {
                row_id: "r-f1".into(),
                cas_no: "50-00-0".into(),
                content_raw: Some("50".into()),
                unit: "ppm".into(),
                material_note: Some("组分A".into()),
            },
            CasInputRow {
                row_id: "r-f2".into(),
                cas_no: "50-00-0".into(),
                content_raw: Some("50".into()),
                unit: "ppm".into(),
                material_note: Some("组分B".into()),
            },
        ];
        let dup_report = evaluate_compliance_report(&dup_rows, &[reg]).unwrap();
        assert_eq!(dup_report.group_warnings.len(), 1);
        assert_eq!(dup_report.group_warnings[0].aggregation_key, "50-00-0");
        assert_eq!(dup_report.group_warnings[0].outcome, CheckOutcome::Fail);
    }

    #[test]
    fn scenario_filter_excludes_disjoint_tags_and_control_types_render_clear_explanations() {
        let reg = ReportRegulationSpec {
            id: "reg-scen".into(),
            code: "TEST_SCEN".into(),
            name_zh: "场景过滤与直白结论测试".into(),
            name_en: None,
            country_region: "EU".into(),
            industry: "通用".into(),
            version: "2026".into(),
            rules: vec![
                ReportRuleSpec {
                    rule_id: "r-skin".into(),
                    group_code: None,
                    group_name_zh: None,
                    group_kind: None,
                    cas_no: "7440-02-0".into(),
                    substance_name: Some("镍".into()),
                    rule_mode: "CONDITIONAL".into(),
                    limit_value: None,
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("穿刺件与长期接触皮肤制品".into()),
                    control_type: Some("SCENARIO_BAN".into()),
                    applicable_tags: vec!["contact:skin_contact".into()],
                },
                ReportRuleSpec {
                    rule_id: "r-label".into(),
                    group_code: None,
                    group_name_zh: None,
                    group_kind: None,
                    cas_no: "117-81-7".into(),
                    substance_name: Some("DEHP".into()),
                    rule_mode: "CONDITIONAL".into(),
                    limit_value: None,
                    limit_unit: "ppm".into(),
                    limit_text: Some("NSRL 310 ug/day; MADL 410 ug/day".into()),
                    scope: Some("安全港暴露量阈值 NSRL 310 ug/day".into()),
                    control_type: Some("EXPOSURE_LABEL".into()),
                    applicable_tags: Vec::new(),
                },
                ReportRuleSpec {
                    rule_id: "r-ind".into(),
                    group_code: None,
                    group_name_zh: None,
                    group_kind: None,
                    cas_no: "822-06-0".into(),
                    substance_name: Some("HDI".into()),
                    rule_mode: "CONDITIONAL".into(),
                    limit_value: Some(1000.0),
                    limit_unit: "ppm".into(),
                    limit_text: None,
                    scope: Some("工业聚氨酯，>=0.1%须培训".into()),
                    control_type: Some("TRAINING_OR_PROCESS".into()),
                    applicable_tags: vec!["audience:industrial".into(), "sector:coating_ink".into()],
                },
            ],
        };
        let rows = vec![
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "7440-02-0".into(),
                content_raw: Some("500".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "117-81-7".into(),
                content_raw: Some("200".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r3".into(),
                cas_no: "822-06-0".into(),
                content_raw: Some("500".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ];

        let mut profile = ScenarioProfile::default();
        profile.dimensions.insert("audience".into(), vec!["industrial".into()]);
        profile.dimensions.insert("sector".into(), vec!["coating_ink".into()]);
        profile.closed_dimensions.push("contact".into());

        let rep = evaluate_compliance_report_with_options(
            &rows,
            std::slice::from_ref(&reg),
            &HashMap::new(),
            Some(&profile),
        )
        .unwrap();

        assert_eq!(rep.sections[0].items[0].outcome, CheckOutcome::NotApplicable);
        assert_eq!(rep.summary.not_applicable_count, 1);
        assert_eq!(rep.sections[0].items[1].outcome, CheckOutcome::ReviewRequired);
        assert_eq!(
            rep.sections[0].items[1].primary_control_type.as_deref(),
            Some("EXPOSURE_LABEL")
        );
        assert_eq!(
            rep.sections[0].items[1].matched_rules[0].limit_display,
            "NSRL 310 ug/day; MADL 410 ug/day"
        );
        assert!(rep.sections[0].items[1]
            .explanation
            .contains("NSRL 310 ug/day; MADL 410 ug/day"));
        assert!(!rep.sections[0].items[1].explanation.contains("无单一质量限值"));
        assert_eq!(rep.sections[0].items[2].outcome, CheckOutcome::ReviewRequired);
        assert_eq!(
            rep.sections[0].items[2].primary_control_type.as_deref(),
            Some("TRAINING_OR_PROCESS")
        );

        // Case-insensitive dimension key lookup check ("Contact:skin_contact" vs profile "contact")
        let mut mixed_case_profile = ScenarioProfile::default();
        mixed_case_profile
            .dimensions
            .insert("Contact".into(), vec!["skin_contact".into()]);
        mixed_case_profile.closed_dimensions.push("contact".into());
        assert!(rule_matches_scenario(
            &["contact:skin_contact".into()],
            Some(&mixed_case_profile)
        ));

        // Explicit scenario match on non-mass null-limit rule stays ReviewRequired (no FP 0ppm guess),
        // while explicit L1 limit_value = Some(0.0) produces decisive Fail (>0) / RestrictedWarn (==0).
        let mut consumer_skin_profile = ScenarioProfile::default();
        consumer_skin_profile
            .dimensions
            .insert("audience".into(), vec!["consumer".into()]);
        consumer_skin_profile
            .dimensions
            .insert("contact".into(), vec!["skin_contact".into()]);
        let rep_matched = evaluate_compliance_report_with_options(
            &rows,
            std::slice::from_ref(&reg),
            &HashMap::new(),
            Some(&consumer_skin_profile),
        )
        .unwrap();
        assert_eq!(rep_matched.sections[0].items[0].outcome, CheckOutcome::ReviewRequired);

        let mut zero_ban_reg = reg.clone();
        zero_ban_reg.rules[0].limit_value = Some(0.0);
        let rep_fail = evaluate_compliance_report_with_options(
            &rows,
            std::slice::from_ref(&zero_ban_reg),
            &HashMap::new(),
            Some(&consumer_skin_profile),
        )
        .unwrap();
        assert_eq!(rep_fail.sections[0].items[0].outcome, CheckOutcome::Fail);

        let zero_rows = vec![CasInputRow {
            row_id: "z1".into(),
            cas_no: "7440-02-0".into(),
            content_raw: Some("0".into()),
            unit: "ppm".into(),
            material_note: None,
        }];
        let rep_zero = evaluate_compliance_report_with_options(
            &zero_rows,
            std::slice::from_ref(&zero_ban_reg),
            &HashMap::new(),
            Some(&consumer_skin_profile),
        )
        .unwrap();
        assert_eq!(rep_zero.sections[0].items[0].outcome, CheckOutcome::RestrictedWarn);
    }

    #[test]
    fn evaluates_undisclosed_cas_as_missing_cas_and_escalates_overall_verdict() {
        let regs = sample_regulations();
        let rows = vec![
            CasInputRow {
                row_id: "cbi1".into(),
                cas_no: "CBI_TOKEN".into(),
                content_raw: Some("35-45".into()),
                unit: "%".into(),
                material_note: Some("Proprietary Polymer".into()),
            },
            CasInputRow {
                row_id: "water".into(),
                cas_no: "7732-18-5".into(),
                content_raw: Some("55-65".into()),
                unit: "%".into(),
                material_note: Some("Water".into()),
            },
        ];

        let rep = evaluate_compliance_report_with_tokens(
            &rows,
            &regs,
            &HashMap::new(),
            None,
            &["cbi_token"],
        )
        .expect("evaluate report with undisclosed cas");

        assert_eq!(rep.summary.overall_verdict, OverallVerdict::Risk);
        assert_eq!(rep.summary.verdict_label, "存在缺 CAS 待核实项");
        assert_eq!(rep.summary.missing_cas_count, regs.len());
        assert_eq!(rep.input_rows[0].subject_kind, CasSubjectKind::Undisclosed);
        assert_eq!(rep.input_rows[0].substance_name_zh.as_deref(), Some("Proprietary Polymer"));

        for sec in &rep.sections {
            assert_eq!(sec.summary.missing_cas_count, 1);
            assert!(sec.summary.has_findings);
            assert_eq!(sec.items[0].outcome, CheckOutcome::MissingCas);
            assert_eq!(sec.items[0].outcome_label, "缺 CAS 待核实");
            assert_eq!(sec.items[0].limit_display, "缺乏 CAS 号");
            assert_ne!(sec.items[1].outcome, CheckOutcome::MissingCas);
        }
    }
}
