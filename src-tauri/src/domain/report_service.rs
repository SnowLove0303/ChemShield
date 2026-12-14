use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::core::cas::CasInputRow;
use crate::core::report::{
    evaluate_compliance_report_with_tokens, ComplianceReport, ReportRegulationSpec,
    ReportRuleSpec, ScenarioProfile,
};
use crate::domain::undisclosed_tokens::get_undisclosed_cas_tokens;
use crate::infra::db::{
    catalog::{open_and_init_catalog, resolve_cas_metadata_combined},
    open_and_init,
    repo::{
        list_regulation_facets, query_regulation_detail, query_regulation_summaries,
        RegulationFacets, RegulationSummaryRecord,
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegulationSelection {
    All,
    Refs(Vec<String>),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ComplianceCheckRequest {
    pub rows: Vec<CasInputRow>,
    #[serde(default)]
    pub regulations: Vec<String>,
    #[serde(default)]
    pub all_regulations: bool,
    #[serde(default)]
    pub scenario_profile: Option<ScenarioProfile>,
}

impl ComplianceCheckRequest {
    pub fn selection(&self) -> RegulationSelection {
        if self.all_regulations {
            RegulationSelection::All
        } else {
            RegulationSelection::Refs(self.regulations.clone())
        }
    }
}

/// Lists available regulations in `compliance.db` along with country/industry facets.
pub fn list_available_regulations_with_facets(
    db_path: &Path,
    country_filter: &[&str],
    industry_filter: &[&str],
    keyword: Option<&str>,
) -> Result<(Vec<RegulationSummaryRecord>, RegulationFacets), String> {
    let conn = open_and_init(db_path).map_err(|err| err.to_string())?;
    let items = query_regulation_summaries(&conn, country_filter, industry_filter, keyword)
        .map_err(|err| err.to_string())?;
    let facets = list_regulation_facets(&conn).map_err(|err| err.to_string())?;
    Ok((items, facets))
}

/// Lists available regulations in `compliance.db` using dynamic filters (no hardcoded IDs).
pub fn list_available_regulations(
    db_path: &Path,
    country_filter: &[&str],
    industry_filter: &[&str],
    keyword: Option<&str>,
) -> Result<Vec<RegulationSummaryRecord>, String> {
    list_available_regulations_with_facets(db_path, country_filter, industry_filter, keyword)
        .map(|(items, _)| items)
}

/// Resolves caller-supplied regulation IDs or codes (`EU_ROHS`, etc.), or all active regulations.
pub fn resolve_regulation_ids(
    conn: &Connection,
    selection: RegulationSelection,
) -> Result<Vec<String>, String> {
    let available =
        query_regulation_summaries(conn, &[], &[], None).map_err(|err| err.to_string())?;
    if available.is_empty() {
        return Err("当前法规库为空，请先导入或同步法律法规".to_owned());
    }

    match selection {
        RegulationSelection::All => Ok(available.into_iter().map(|r| r.id).collect()),
        RegulationSelection::Refs(refs) => {
            let mut by_id: HashMap<String, String> = HashMap::with_capacity(available.len());
            let mut by_code: HashMap<String, String> = HashMap::with_capacity(available.len());
            for reg in available {
                by_id.insert(reg.id.clone(), reg.id.clone());
                by_code.insert(reg.code.to_ascii_uppercase(), reg.id);
            }

            let mut seen = HashSet::new();
            let mut ordered_ids = Vec::new();
            for raw in refs {
                let token = raw.trim();
                if token.is_empty() {
                    continue;
                }
                let resolved = by_id
                    .get(token)
                    .or_else(|| by_code.get(&token.to_ascii_uppercase()))
                    .cloned()
                    .ok_or_else(|| format!("未找到编号或代码为 '{token}' 的法律法规"))?;
                if seen.insert(resolved.clone()) {
                    ordered_ids.push(resolved);
                }
            }

            if ordered_ids.is_empty() {
                return Err("请至少选择 1 部比对法律法规".to_owned());
            }
            Ok(ordered_ids)
        }
    }
}

/// Loads one regulation detail into an L2 `ReportRegulationSpec` with `group_kind` metadata.
pub fn load_report_regulation_spec(
    conn: &Connection,
    reg_id: &str,
) -> Result<ReportRegulationSpec, String> {
    let detail = query_regulation_detail(conn, reg_id, None, None, None)
        .map_err(|err| err.to_string())?
        .ok_or_else(|| format!("未找到编号为 '{reg_id}' 的法律法规"))?;

    let group_kinds: HashMap<String, String> = detail
        .groups
        .iter()
        .map(|g| (g.code.clone(), g.kind.clone()))
        .collect();

    Ok(ReportRegulationSpec {
        id: detail.regulation.id,
        code: detail.regulation.code,
        name_zh: detail.regulation.name_zh,
        name_en: detail.regulation.name_en,
        country_region: detail.regulation.country_region,
        industry: detail.regulation.industry,
        version: detail.regulation.version,
        rules: detail
            .rules
            .into_iter()
            .map(|r| {
                let group_kind = r
                    .group_code
                    .as_deref()
                    .and_then(|c| group_kinds.get(c))
                    .cloned();
                ReportRuleSpec {
                    rule_id: r.id,
                    group_code: r.group_code,
                    group_name_zh: r.group_name_zh,
                    group_kind,
                    cas_no: r.cas_no,
                    substance_name: r.substance_name,
                    rule_mode: r.rule_mode,
                    limit_value: r.limit_value,
                    limit_unit: r.limit_unit,
                    limit_text: r.limit_text,
                    scope: r.scope,
                    control_type: r.control_type,
                    applicable_tags: r.applicable_tags,
                }
            })
            .collect(),
    })
}

/// Executes an end-to-end compliance check using `compliance.db` and optional `cas_catalog.db`.
pub fn execute_compliance_check(
    db_path: &Path,
    catalog_db_path: Option<&Path>,
    rows: &[CasInputRow],
    selection: RegulationSelection,
) -> Result<ComplianceReport, String> {
    execute_compliance_check_with_scenario(db_path, catalog_db_path, rows, selection, None)
}

/// Executes an end-to-end compliance check with optional orthogonal scenario profile filtering.
pub fn execute_compliance_check_with_scenario(
    db_path: &Path,
    catalog_db_path: Option<&Path>,
    rows: &[CasInputRow],
    selection: RegulationSelection,
    scenario_profile: Option<&ScenarioProfile>,
) -> Result<ComplianceReport, String> {
    let conn = open_and_init(db_path).map_err(|err| err.to_string())?;
    let ordered_ids = resolve_regulation_ids(&conn, selection)?;
    let mut specs = Vec::with_capacity(ordered_ids.len());
    for reg_id in ordered_ids {
        specs.push(load_report_regulation_spec(&conn, &reg_id)?);
    }

    let cas_list: Vec<String> = rows.iter().map(|r| r.cas_no.clone()).collect();
    let catalog_conn = catalog_db_path
        .filter(|p| p.is_file())
        .and_then(|p| open_and_init_catalog(p).ok());
    let catalog_map = resolve_cas_metadata_combined(&conn, catalog_conn.as_ref(), &cas_list)
        .map_err(|err| err.to_string())?;

    evaluate_compliance_report_with_tokens(
        rows,
        &specs,
        &catalog_map,
        scenario_profile,
        get_undisclosed_cas_tokens(),
    )
}

/// Convenience wrapper for API/CLI request structs.
pub fn execute_compliance_check_request(
    db_path: &Path,
    catalog_db_path: Option<&Path>,
    request: &ComplianceCheckRequest,
) -> Result<ComplianceReport, String> {
    execute_compliance_check_with_scenario(
        db_path,
        catalog_db_path,
        &request.rows,
        request.selection(),
        request.scenario_profile.as_ref(),
    )
}
