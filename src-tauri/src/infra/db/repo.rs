use rusqlite::{params, types::Value, Connection, Row};
use serde::{Deserialize, Serialize};

use super::DbResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub id: String,
    pub name: String,
    pub customer_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSummaryRecord {
    pub id: String,
    pub name: String,
    pub customer_name: Option<String>,
    pub model_count: usize,
    pub evaluation_count: usize,
    pub latest_evaluated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectModelRecord {
    pub project_id: String,
    pub model_code: String,
    pub evaluation_count: usize,
    pub latest_evaluation_id: String,
    pub latest_evaluated_at: String,
    pub latest_country_region: Option<String>,
    pub latest_industry: Option<String>,
    pub latest_result_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvaluationResultRecord {
    pub id: String,
    pub project_id: String,
    pub model_code: String,
    pub country_region: Option<String>,
    pub industry: Option<String>,
    pub result_json: String,
    pub evaluated_at: String,
}

/// Standardized cross-regulation profile overview metadata (`L1` structured fields).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applicable_scenarios: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controlled_objects: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core_requirements: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exemption_rules: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calculation_method: Option<String>,
}

impl RegulationProfile {
    pub fn is_empty(&self) -> bool {
        self.authority.is_none()
            && self.status.is_none()
            && self.effective_date.is_none()
            && self.source_ref.is_none()
            && self.applicable_scenarios.is_none()
            && self.controlled_objects.is_none()
            && self.core_requirements.is_none()
            && self.exemption_rules.is_none()
            && self.calculation_method.is_none()
    }
}

/// Authoritative full-text source document attached to a regulation (stored in SQLite,
/// hidden from desktop UI, exposed for report citations and future Agent MCP reasoning).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationSourceDoc {
    pub doc_id: String,
    pub title: String,
    pub doc_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    pub content_markdown: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceDocSearchHit {
    pub regulation_code: String,
    pub regulation_name_zh: String,
    pub doc_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_ref: Option<String>,
    pub section_heading: String,
    pub excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationRecord {
    pub id: String,
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    #[serde(default)]
    pub profile: Option<RegulationProfile>,
}

/// Summary projection of a regulation paired with its total rule count (`L1` read model).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationSummaryRecord {
    pub id: String,
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    pub updated_at: String,
    pub profile: Option<RegulationProfile>,
    pub rule_count: usize,
}

/// Structured L1 per-rule control type, non-mass limit text & scenario applicability metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applicable_tags: Vec<String>,
}

impl RuleMeta {
    pub fn is_empty(&self) -> bool {
        self.control_type.is_none()
            && self.limit_text.is_none()
            && self.applicable_tags.is_empty()
    }
}

/// Rule projection enriched with its optional substance group display fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegulationRuleDetailRecord {
    pub id: String,
    pub regulation_id: String,
    pub group_code: Option<String>,
    pub group_name_zh: Option<String>,
    pub cas_no: String,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    pub limit_value: Option<f64>,
    pub limit_unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_text: Option<String>,
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applicable_tags: Vec<String>,
}

/// Complete detail view payload for one regulation and its dynamically discovered rule facets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegulationDetailResult {
    pub regulation: RegulationSummaryRecord,
    pub groups: Vec<SubstanceGroupRecord>,
    pub rule_modes: Vec<String>,
    pub rules: Vec<RegulationRuleDetailRecord>,
}

/// Dynamically aggregated country and industry filter facets from stored regulations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegulationFacets {
    pub countries: Vec<String>,
    pub industries: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubstanceGroupRecord {
    pub id: String,
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegulationRuleRecord {
    pub id: String,
    pub regulation_id: String,
    pub group_id: Option<String>,
    pub cas_no: String,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    pub limit_value: Option<f64>,
    pub limit_unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_text: Option<String>,
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applicable_tags: Vec<String>,
}

pub fn upsert_project(conn: &Connection, project: &ProjectRecord) -> DbResult<()> {
    conn.execute(
        "INSERT INTO projects (id, name, customer_name)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET
           name = excluded.name,
           customer_name = excluded.customer_name",
        params![project.id, project.name, project.customer_name],
    )?;
    Ok(())
}

pub fn rename_project(conn: &Connection, id: &str, new_name: &str) -> DbResult<usize> {
    let changed = conn.execute(
        "UPDATE projects SET name = ?2 WHERE id = ?1",
        params![id, new_name],
    )?;
    Ok(changed)
}

pub fn delete_project(conn: &Connection, id: &str) -> DbResult<usize> {
    let changed = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(changed)
}

/// Atomically deletes a project and all linked evaluation history rows inside one transaction.
pub fn delete_project_cascade(conn: &mut Connection, id: &str) -> DbResult<usize> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM evaluation_results WHERE project_id = ?1", params![id])?;
    let changed = tx.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    tx.commit()?;
    Ok(changed)
}

/// Atomically clears all evaluation history and project records, then executes `VACUUM`
/// to purge leftover SQLite page fragments while leaving regulation tables intact.
pub fn clear_all_project_records(conn: &mut Connection) -> DbResult<(usize, usize)> {
    let (deleted_evals, deleted_projects) = {
        let tx = conn.transaction()?;
        let deleted_evals = tx.execute("DELETE FROM evaluation_results", [])?;
        let deleted_projects = tx.execute("DELETE FROM projects", [])?;
        tx.commit()?;
        (deleted_evals, deleted_projects)
    };
    conn.execute_batch("VACUUM;")?;
    Ok((deleted_projects, deleted_evals))
}

pub fn get_project_by_id(conn: &Connection, id: &str) -> DbResult<Option<ProjectRecord>> {
    let mut stmt =
        conn.prepare("SELECT id, name, customer_name FROM projects WHERE id = ?1")?;
    let mut rows = stmt.query_map(params![id], |row| {
        Ok(ProjectRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            customer_name: row.get(2)?,
        })
    })?;
    match rows.next() {
        Some(item) => Ok(Some(item?)),
        None => Ok(None),
    }
}

pub fn list_projects(conn: &Connection) -> DbResult<Vec<ProjectRecord>> {
    let mut stmt =
        conn.prepare("SELECT id, name, customer_name FROM projects ORDER BY name ASC")?;
    collect_rows(&mut stmt, [], |row| {
        Ok(ProjectRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            customer_name: row.get(2)?,
        })
    })
}

/// Lists persisted projects enriched with distinct model count, evaluation count, and latest timestamp.
pub fn list_project_summaries(
    conn: &Connection,
    keyword: Option<&str>,
) -> DbResult<Vec<ProjectSummaryRecord>> {
    let mut values: Vec<Value> = Vec::new();
    let where_sql = if let Some(kw) = keyword.map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = escape_like_pattern(kw);
        values.push(Value::Text(pattern.clone()));
        values.push(Value::Text(pattern));
        " WHERE (p.name LIKE ? ESCAPE '\\' COLLATE NOCASE \
          OR COALESCE(p.customer_name, '') LIKE ? ESCAPE '\\' COLLATE NOCASE)"
    } else {
        ""
    };

    let sql = format!(
        "SELECT p.id, p.name, p.customer_name,
                COUNT(DISTINCT e.model_code) AS model_count,
                COUNT(e.id) AS evaluation_count,
                MAX(e.evaluated_at) AS latest_evaluated_at
         FROM projects p
         LEFT JOIN evaluation_results e ON e.project_id = p.id{where_sql}
         GROUP BY p.id
         ORDER BY COALESCE(MAX(e.evaluated_at), '') DESC, p.name ASC"
    );

    let mut stmt = conn.prepare(&sql)?;
    collect_rows(&mut stmt, rusqlite::params_from_iter(values), |row| {
        let model_cnt: i64 = row.get(3)?;
        let eval_cnt: i64 = row.get(4)?;
        Ok(ProjectSummaryRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            customer_name: row.get(2)?,
            model_count: usize::try_from(model_cnt).unwrap_or(0),
            evaluation_count: usize::try_from(eval_cnt).unwrap_or(0),
            latest_evaluated_at: row.get(5)?,
        })
    })
}

pub fn get_evaluation_result_by_id(
    conn: &Connection,
    id: &str,
) -> DbResult<Option<EvaluationResultRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, model_code, country_region, industry, result_json, evaluated_at
         FROM evaluation_results
         WHERE id = ?1",
    )?;
    let mut rows = stmt.query_map(params![id], |row| {
        Ok(EvaluationResultRecord {
            id: row.get(0)?,
            project_id: row.get(1)?,
            model_code: row.get(2)?,
            country_region: row.get(3)?,
            industry: row.get(4)?,
            result_json: row.get(5)?,
            evaluated_at: row.get(6)?,
        })
    })?;
    match rows.next() {
        Some(item) => Ok(Some(item?)),
        None => Ok(None),
    }
}

pub fn delete_evaluation_result(conn: &Connection, id: &str) -> DbResult<usize> {
    let changed = conn.execute("DELETE FROM evaluation_results WHERE id = ?1", params![id])?;
    Ok(changed)
}

/// Aggregates distinct recipe/model records for one project with their latest evaluation snapshot.
pub fn list_project_models(
    conn: &Connection,
    project_id: &str,
) -> DbResult<Vec<ProjectModelRecord>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.project_id, e.model_code, e.country_region, e.industry,
                e.result_json, e.evaluated_at
         FROM evaluation_results e
         WHERE e.project_id = ?1
         ORDER BY e.evaluated_at DESC, e.rowid DESC",
    )?;
    let rows = collect_rows(&mut stmt, params![project_id], |row| {
        Ok(EvaluationResultRecord {
            id: row.get(0)?,
            project_id: row.get(1)?,
            model_code: row.get(2)?,
            country_region: row.get(3)?,
            industry: row.get(4)?,
            result_json: row.get(5)?,
            evaluated_at: row.get(6)?,
        })
    })?;

    let mut by_model: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut ordered_models: Vec<ProjectModelRecord> = Vec::new();
    for rec in rows {
        let idx_opt = by_model.get(&rec.model_code).copied();
        if let Some(idx) = idx_opt {
            ordered_models[idx].evaluation_count += 1;
        } else {
            by_model.insert(rec.model_code.clone(), ordered_models.len());
            ordered_models.push(ProjectModelRecord {
                project_id: rec.project_id,
                model_code: rec.model_code,
                evaluation_count: 1,
                latest_evaluation_id: rec.id,
                latest_evaluated_at: rec.evaluated_at,
                latest_country_region: rec.country_region,
                latest_industry: rec.industry,
                latest_result_json: rec.result_json,
            });
        }
    }
    Ok(ordered_models)
}

pub fn insert_evaluation_result(
    conn: &Connection,
    record: &EvaluationResultRecord,
) -> DbResult<()> {
    conn.execute(
        "INSERT INTO evaluation_results (
           id, project_id, model_code, country_region, industry, result_json, evaluated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            record.id,
            record.project_id,
            record.model_code,
            record.country_region,
            record.industry,
            record.result_json,
            record.evaluated_at,
        ],
    )?;
    Ok(())
}

pub fn list_evaluation_results(
    conn: &Connection,
    project_id: Option<&str>,
    model_code: Option<&str>,
) -> DbResult<Vec<EvaluationResultRecord>> {
    let mut conditions = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if let Some(pid) = project_id {
        conditions.push("project_id = ?");
        values.push(Value::Text(pid.to_owned()));
    }
    if let Some(model) = model_code {
        conditions.push("model_code = ?");
        values.push(Value::Text(model.to_owned()));
    }

    let sql = if conditions.is_empty() {
        "SELECT id, project_id, model_code, country_region, industry, result_json, evaluated_at
         FROM evaluation_results
         ORDER BY evaluated_at DESC, rowid DESC"
            .to_owned()
    } else {
        format!(
            "SELECT id, project_id, model_code, country_region, industry, result_json, evaluated_at
             FROM evaluation_results
             WHERE {}
             ORDER BY evaluated_at DESC, rowid DESC",
            conditions.join(" AND ")
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    collect_rows(&mut stmt, rusqlite::params_from_iter(values), |row| {
        Ok(EvaluationResultRecord {
            id: row.get(0)?,
            project_id: row.get(1)?,
            model_code: row.get(2)?,
            country_region: row.get(3)?,
            industry: row.get(4)?,
            result_json: row.get(5)?,
            evaluated_at: row.get(6)?,
        })
    })
}

pub fn upsert_regulation(conn: &Connection, regulation: &RegulationRecord) -> DbResult<()> {
    let profile_json = serialize_profile(regulation.profile.as_ref());
    conn.execute(
        "INSERT INTO regulations (id, code, name_zh, name_en, country_region, industry, version, updated_at, profile_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'), ?8)
         ON CONFLICT(id) DO UPDATE SET
           code = excluded.code,
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           country_region = excluded.country_region,
           industry = excluded.industry,
           version = excluded.version,
           updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'),
           profile_json = excluded.profile_json",
        params![
            regulation.id,
            regulation.code,
            regulation.name_zh,
            regulation.name_en,
            regulation.country_region,
            regulation.industry,
            regulation.version,
            profile_json,
        ],
    )?;
    Ok(())
}

/// Upserts a regulation keyed by `code` and returns the persisted `id`.
pub fn upsert_regulation_by_code(
    conn: &Connection,
    regulation: &RegulationRecord,
) -> DbResult<String> {
    let profile_json = serialize_profile(regulation.profile.as_ref());
    let persisted_id: String = conn.query_row(
        "INSERT INTO regulations (id, code, name_zh, name_en, country_region, industry, version, updated_at, profile_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'), ?8)
         ON CONFLICT(code) DO UPDATE SET
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           country_region = excluded.country_region,
           industry = excluded.industry,
           version = excluded.version,
           updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'),
           profile_json = excluded.profile_json
         RETURNING id",
        params![
            regulation.id,
            regulation.code,
            regulation.name_zh,
            regulation.name_en,
            regulation.country_region,
            regulation.industry,
            regulation.version,
            profile_json,
        ],
        |row| row.get(0),
    )?;
    Ok(persisted_id)
}

pub fn set_regulation_source_docs(
    conn: &Connection,
    regulation_id: &str,
    docs: &[RegulationSourceDoc],
) -> DbResult<()> {
    let serialized = if docs.is_empty() {
        None
    } else {
        serde_json::to_string(docs).ok()
    };
    conn.execute(
        "UPDATE regulations SET source_docs_json = ?2 WHERE id = ?1",
        params![regulation_id, serialized],
    )?;
    Ok(())
}

pub fn get_regulation_source_docs_by_code(
    conn: &Connection,
    regulation_code: &str,
) -> DbResult<Vec<RegulationSourceDoc>> {
    let mut stmt = conn.prepare(
        "SELECT source_docs_json FROM regulations WHERE UPPER(code) = UPPER(?1) LIMIT 1",
    )?;
    let mut rows = stmt.query_map(params![regulation_code.trim()], |row| {
        row.get::<_, Option<String>>(0)
    })?;
    let Some(raw) = rows.next() else {
        return Ok(Vec::new());
    };
    let Some(json_text) = raw? else {
        return Ok(Vec::new());
    };
    Ok(serde_json::from_str::<Vec<RegulationSourceDoc>>(&json_text).unwrap_or_default())
}

pub fn search_regulation_source_docs(
    conn: &Connection,
    query: &str,
    regulation_code: Option<&str>,
    limit: usize,
) -> DbResult<Vec<SourceDocSearchHit>> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }

    let (sql, param_vec): (&str, Vec<Value>) = match regulation_code
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(code) => (
            "SELECT code, name_zh, source_docs_json FROM regulations
             WHERE source_docs_json IS NOT NULL AND UPPER(code) = UPPER(?1)
             ORDER BY code ASC",
            vec![Value::Text(code.to_owned())],
        ),
        None => (
            "SELECT code, name_zh, source_docs_json FROM regulations
             WHERE source_docs_json IS NOT NULL
             ORDER BY code ASC",
            Vec::new(),
        ),
    };

    let mut stmt = conn.prepare(sql)?;
    let rows = collect_rows(&mut stmt, rusqlite::params_from_iter(param_vec), |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;

    let mut scored: Vec<(usize, SourceDocSearchHit)> = Vec::new();
    for (reg_code, reg_name_zh, docs_json) in rows {
        let Ok(docs) = serde_json::from_str::<Vec<RegulationSourceDoc>>(&docs_json) else {
            continue;
        };
        for doc in docs {
            let mut current_heading = doc.title.clone();
            let mut current_body: Vec<&str> = Vec::new();
            let flush_section = |heading: &str,
                                 body_lines: &[&str],
                                 out: &mut Vec<(usize, SourceDocSearchHit)>| {
                let body = body_lines.join("\n").trim().to_owned();
                if body.is_empty() && heading.is_empty() {
                    return;
                }
                let haystack = format!("{heading}\n{body}").to_ascii_lowercase();
                let hits = tokens.iter().filter(|tok| haystack.contains(tok.as_str())).count();
                if hits == 0 {
                    return;
                }
                let excerpt = if body.chars().count() > 600 {
                    let prefix: String = body.chars().take(600).collect();
                    format!("{prefix}...")
                } else {
                    body
                };
                out.push((
                    hits,
                    SourceDocSearchHit {
                        regulation_code: reg_code.clone(),
                        regulation_name_zh: reg_name_zh.clone(),
                        doc_id: doc.doc_id.clone(),
                        title: doc.title.clone(),
                        official_ref: doc.official_ref.clone(),
                        section_heading: heading.to_owned(),
                        excerpt,
                    },
                ));
            };

            for line in doc.content_markdown.lines() {
                if line.starts_with("## ") || line.starts_with("### ") {
                    flush_section(&current_heading, &current_body, &mut scored);
                    current_heading = line.trim_start_matches('#').trim().to_owned();
                    current_body.clear();
                } else {
                    current_body.push(line);
                }
            }
            flush_section(&current_heading, &current_body, &mut scored);
        }
    }

    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    Ok(scored.into_iter().take(limit).map(|(_, hit)| hit).collect())
}

pub fn query_regulations(
    conn: &Connection,
    countries: &[&str],
    industries: &[&str],
) -> DbResult<Vec<RegulationRecord>> {
    let (where_sql, values) =
        build_regulation_where_clause("regulations", countries, industries, None);
    let sql = format!(
        "SELECT id, code, name_zh, name_en, country_region, industry, version, profile_json
         FROM regulations{where_sql}
         ORDER BY code ASC"
    );

    let mut stmt = conn.prepare(&sql)?;
    collect_rows(&mut stmt, rusqlite::params_from_iter(values), |row| {
        let profile_raw: Option<String> = row.get(7)?;
        Ok(RegulationRecord {
            id: row.get(0)?,
            code: row.get(1)?,
            name_zh: row.get(2)?,
            name_en: row.get(3)?,
            country_region: row.get(4)?,
            industry: row.get(5)?,
            version: row.get(6)?,
            profile: parse_profile_json(profile_raw),
        })
    })
}

/// Queries regulations with exact country/industry token filters, escaped keyword search, and rule counts.
pub fn query_regulation_summaries(
    conn: &Connection,
    countries: &[&str],
    industries: &[&str],
    keyword: Option<&str>,
) -> DbResult<Vec<RegulationSummaryRecord>> {
    let (where_sql, values) =
        build_regulation_where_clause("r", countries, industries, keyword);
    let sql = format!(
        "SELECT r.id, r.code, r.name_zh, r.name_en, r.country_region, r.industry, r.version,
                r.updated_at, r.profile_json, COUNT(rr.id) AS rule_count
         FROM regulations r
         LEFT JOIN regulation_rules rr ON rr.regulation_id = r.id{where_sql}
         GROUP BY r.id
         ORDER BY r.code ASC"
    );

    let mut stmt = conn.prepare(&sql)?;
    collect_rows(&mut stmt, rusqlite::params_from_iter(values), map_regulation_summary_row)
}

fn map_regulation_summary_row(row: &Row<'_>) -> rusqlite::Result<RegulationSummaryRecord> {
    let profile_raw: Option<String> = row.get(8)?;
    let raw_count: i64 = row.get(9)?;
    Ok(RegulationSummaryRecord {
        id: row.get(0)?,
        code: row.get(1)?,
        name_zh: row.get(2)?,
        name_en: row.get(3)?,
        country_region: row.get(4)?,
        industry: row.get(5)?,
        version: row.get(6)?,
        updated_at: row.get(7)?,
        profile: parse_profile_json(profile_raw),
        rule_count: usize::try_from(raw_count).unwrap_or(0),
    })
}

fn serialize_profile(profile: Option<&RegulationProfile>) -> Option<String> {
    profile
        .filter(|p| !p.is_empty())
        .and_then(|p| serde_json::to_string(p).ok())
}

fn parse_profile_json(raw: Option<String>) -> Option<RegulationProfile> {
    raw.and_then(|json| serde_json::from_str::<RegulationProfile>(&json).ok())
        .filter(|p| !p.is_empty())
}

fn serialize_rule_meta(
    control_type: Option<&str>,
    limit_text: Option<&str>,
    applicable_tags: &[String],
) -> Option<String> {
    let meta = RuleMeta {
        control_type: control_type.map(ToOwned::to_owned),
        limit_text: limit_text
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        applicable_tags: applicable_tags.to_vec(),
    };
    if meta.is_empty() {
        None
    } else {
        serde_json::to_string(&meta).ok()
    }
}

fn parse_rule_meta_json(raw: Option<String>) -> RuleMeta {
    raw.and_then(|json| serde_json::from_str::<RuleMeta>(&json).ok())
        .unwrap_or_default()
}

/// Extracts distinct country/region and industry tokens dynamically from persisted regulations.
pub fn list_regulation_facets(conn: &Connection) -> DbResult<RegulationFacets> {
    let mut stmt = conn.prepare(
        "SELECT country_region, industry FROM regulations ORDER BY code ASC",
    )?;
    let rows = collect_rows(&mut stmt, [], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut countries = Vec::new();
    let mut industries = Vec::new();
    for (country_raw, industry_raw) in rows {
        push_unique_csv_tokens(&country_raw, &mut countries);
        push_unique_csv_tokens(&industry_raw, &mut industries);
    }
    Ok(RegulationFacets {
        countries,
        industries,
    })
}

pub fn upsert_substance_group(conn: &Connection, group: &SubstanceGroupRecord) -> DbResult<()> {
    conn.execute(
        "INSERT INTO substance_groups (id, code, name_zh, name_en, kind)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
           code = excluded.code,
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           kind = excluded.kind",
        params![
            group.id,
            group.code,
            group.name_zh,
            group.name_en,
            group.kind,
        ],
    )?;
    Ok(())
}

/// Upserts a substance group keyed by `code` and returns the persisted `id`.
pub fn upsert_substance_group_by_code(
    conn: &Connection,
    group: &SubstanceGroupRecord,
) -> DbResult<String> {
    let persisted_id: String = conn.query_row(
        "INSERT INTO substance_groups (id, code, name_zh, name_en, kind)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(code) DO UPDATE SET
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           kind = excluded.kind
         RETURNING id",
        params![
            group.id,
            group.code,
            group.name_zh,
            group.name_en,
            group.kind,
        ],
        |row| row.get(0),
    )?;
    Ok(persisted_id)
}

pub fn get_substance_group_by_code(
    conn: &Connection,
    code: &str,
) -> DbResult<Option<SubstanceGroupRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, code, name_zh, name_en, kind FROM substance_groups WHERE code = ?1",
    )?;
    let mut rows = stmt.query_map(params![code], |row| {
        Ok(SubstanceGroupRecord {
            id: row.get(0)?,
            code: row.get(1)?,
            name_zh: row.get(2)?,
            name_en: row.get(3)?,
            kind: row.get(4)?,
        })
    })?;
    match rows.next() {
        Some(item) => Ok(Some(item?)),
        None => Ok(None),
    }
}

pub fn list_substance_groups(conn: &Connection) -> DbResult<Vec<SubstanceGroupRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, code, name_zh, name_en, kind FROM substance_groups ORDER BY code ASC",
    )?;
    collect_rows(&mut stmt, [], |row| {
        Ok(SubstanceGroupRecord {
            id: row.get(0)?,
            code: row.get(1)?,
            name_zh: row.get(2)?,
            name_en: row.get(3)?,
            kind: row.get(4)?,
        })
    })
}

pub fn upsert_regulation_rule(conn: &Connection, rule: &RegulationRuleRecord) -> DbResult<()> {
    let meta_json = serialize_rule_meta(
        rule.control_type.as_deref(),
        rule.limit_text.as_deref(),
        &rule.applicable_tags,
    );
    conn.execute(
        "INSERT INTO regulation_rules (
           id, regulation_id, group_id, cas_no, substance_name, rule_mode, limit_value, limit_unit, scope, rule_meta_json
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(id) DO UPDATE SET
           regulation_id = excluded.regulation_id,
           group_id = excluded.group_id,
           cas_no = excluded.cas_no,
           substance_name = excluded.substance_name,
           rule_mode = excluded.rule_mode,
           limit_value = excluded.limit_value,
           limit_unit = excluded.limit_unit,
           scope = excluded.scope,
           rule_meta_json = excluded.rule_meta_json",
        params![
            rule.id,
            rule.regulation_id,
            rule.group_id,
            rule.cas_no,
            rule.substance_name,
            rule.rule_mode,
            rule.limit_value,
            rule.limit_unit,
            rule.scope,
            meta_json,
        ],
    )?;
    Ok(())
}

/// Replaces all rules for `regulation_id` within an active transaction or connection.
pub fn replace_rules_for_regulation(
    conn: &Connection,
    regulation_id: &str,
    rules: &[RegulationRuleRecord],
) -> DbResult<usize> {
    conn.execute(
        "DELETE FROM regulation_rules WHERE regulation_id = ?1",
        params![regulation_id],
    )?;
    for rule in rules {
        upsert_regulation_rule(conn, rule)?;
    }
    Ok(rules.len())
}

pub fn list_rules_by_regulation(
    conn: &Connection,
    regulation_id: &str,
) -> DbResult<Vec<RegulationRuleRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, regulation_id, group_id, cas_no, substance_name, rule_mode, limit_value, limit_unit, scope, rule_meta_json
         FROM regulation_rules
         WHERE regulation_id = ?1
         ORDER BY cas_no ASC, id ASC",
    )?;
    collect_rows(&mut stmt, params![regulation_id], |row| {
        let meta = parse_rule_meta_json(row.get(9)?);
        Ok(RegulationRuleRecord {
            id: row.get(0)?,
            regulation_id: row.get(1)?,
            group_id: row.get(2)?,
            cas_no: row.get(3)?,
            substance_name: row.get(4)?,
            rule_mode: row.get(5)?,
            limit_value: row.get(6)?,
            limit_unit: row.get(7)?,
            limit_text: meta.limit_text,
            scope: row.get(8)?,
            control_type: meta.control_type,
            applicable_tags: meta.applicable_tags,
        })
    })
}

/// Queries full detail metadata, associated substance groups, rule modes, and filtered rules for a regulation.
pub fn query_regulation_detail(
    conn: &Connection,
    regulation_id: &str,
    group_code: Option<&str>,
    rule_mode: Option<&str>,
    keyword: Option<&str>,
) -> DbResult<Option<RegulationDetailResult>> {
    let mut reg_stmt = conn.prepare(
        "SELECT r.id, r.code, r.name_zh, r.name_en, r.country_region, r.industry, r.version,
                r.updated_at, r.profile_json, COUNT(rr.id) AS rule_count
         FROM regulations r
         LEFT JOIN regulation_rules rr ON rr.regulation_id = r.id
         WHERE r.id = ?1
         GROUP BY r.id",
    )?;
    let mut reg_rows = reg_stmt.query_map(params![regulation_id], map_regulation_summary_row)?;
    let Some(reg_res) = reg_rows.next() else {
        return Ok(None);
    };
    let regulation = reg_res?;

    let mut group_stmt = conn.prepare(
        "SELECT DISTINCT g.id, g.code, g.name_zh, g.name_en, g.kind
         FROM substance_groups g
         INNER JOIN regulation_rules rr ON rr.group_id = g.id
         WHERE rr.regulation_id = ?1
         ORDER BY g.code ASC",
    )?;
    let groups = collect_rows(&mut group_stmt, params![regulation_id], |row| {
        Ok(SubstanceGroupRecord {
            id: row.get(0)?,
            code: row.get(1)?,
            name_zh: row.get(2)?,
            name_en: row.get(3)?,
            kind: row.get(4)?,
        })
    })?;

    let mut mode_stmt = conn.prepare(
        "SELECT DISTINCT rule_mode
         FROM regulation_rules
         WHERE regulation_id = ?1
         ORDER BY rule_mode ASC",
    )?;
    let rule_modes = collect_rows(&mut mode_stmt, params![regulation_id], |row| row.get(0))?;

    let mut clauses = vec!["rr.regulation_id = ?".to_owned()];
    let mut values = vec![Value::Text(regulation_id.to_owned())];

    if let Some(gc) = group_code.map(str::trim).filter(|s| !s.is_empty()) {
        clauses.push("g.code = ?".to_owned());
        values.push(Value::Text(gc.to_owned()));
    }
    if let Some(mode) = rule_mode.map(str::trim).filter(|s| !s.is_empty()) {
        clauses.push("rr.rule_mode = ?".to_owned());
        values.push(Value::Text(mode.to_owned()));
    }
    if let Some(kw) = keyword.map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = escape_like_pattern(kw);
        clauses.push(
            "(rr.cas_no LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR COALESCE(rr.substance_name, '') LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR COALESCE(rr.scope, '') LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR COALESCE(g.name_zh, '') LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR COALESCE(g.code, '') LIKE ? ESCAPE '\\' COLLATE NOCASE)"
                .to_owned(),
        );
        for _ in 0..5 {
            values.push(Value::Text(pattern.clone()));
        }
    }

    let sql = format!(
        "SELECT rr.id, rr.regulation_id, g.code, g.name_zh, rr.cas_no, rr.substance_name,
                rr.rule_mode, rr.limit_value, rr.limit_unit, rr.scope, rr.rule_meta_json
         FROM regulation_rules rr
         LEFT JOIN substance_groups g ON g.id = rr.group_id
         WHERE {}
         ORDER BY COALESCE(g.code, ''), rr.cas_no ASC, rr.id ASC",
        clauses.join(" AND ")
    );

    let mut stmt = conn.prepare(&sql)?;
    let rules = collect_rows(&mut stmt, rusqlite::params_from_iter(values), |row| {
        let meta = parse_rule_meta_json(row.get(10)?);
        Ok(RegulationRuleDetailRecord {
            id: row.get(0)?,
            regulation_id: row.get(1)?,
            group_code: row.get(2)?,
            group_name_zh: row.get(3)?,
            cas_no: row.get(4)?,
            substance_name: row.get(5)?,
            rule_mode: row.get(6)?,
            limit_value: row.get(7)?,
            limit_unit: row.get(8)?,
            limit_text: meta.limit_text,
            scope: row.get(9)?,
            control_type: meta.control_type,
            applicable_tags: meta.applicable_tags,
        })
    })?;

    Ok(Some(RegulationDetailResult {
        regulation,
        groups,
        rule_modes,
        rules,
    }))
}

fn build_regulation_where_clause(
    qualifier: &str,
    countries: &[&str],
    industries: &[&str],
    keyword: Option<&str>,
) -> (String, Vec<Value>) {
    let mut clauses = Vec::new();
    let mut values = Vec::new();

    let clean_countries: Vec<&str> = countries
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if !clean_countries.is_empty() {
        clauses.push(build_token_match_clause(
            &format!("{qualifier}.country_region"),
            &clean_countries,
            &mut values,
        ));
    }

    let clean_industries: Vec<&str> = industries
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if !clean_industries.is_empty() {
        clauses.push(build_token_match_clause(
            &format!("{qualifier}.industry"),
            &clean_industries,
            &mut values,
        ));
    }

    if let Some(kw) = keyword.map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = escape_like_pattern(kw);
        clauses.push(format!(
            "({qualifier}.code LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR {qualifier}.name_zh LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR COALESCE({qualifier}.name_en, '') LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR {qualifier}.version LIKE ? ESCAPE '\\' COLLATE NOCASE)"
        ));
        for _ in 0..4 {
            values.push(Value::Text(pattern.clone()));
        }
    }

    if clauses.is_empty() {
        (String::new(), values)
    } else {
        (format!(" WHERE {}", clauses.join(" AND ")), values)
    }
}

fn escape_like_pattern(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    for ch in raw.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    format!("%{out}%")
}

fn push_unique_csv_tokens(raw: &str, target: &mut Vec<String>) {
    for token in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if !target.iter().any(|existing| existing == token) {
            target.push(token.to_owned());
        }
    }
}

fn build_token_match_clause(column: &str, items: &[&str], values: &mut Vec<Value>) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|item| {
            values.push(Value::Text(item.trim().to_owned()));
            format!("instr(',' || replace({column}, ', ', ',') || ',', ',' || ? || ',') > 0")
        })
        .collect();
    format!("({})", parts.join(" OR "))
}

fn collect_rows<T, P, F>(stmt: &mut rusqlite::Statement<'_>, params: P, mapper: F) -> DbResult<Vec<T>>
where
    P: rusqlite::Params,
    F: FnMut(&Row<'_>) -> rusqlite::Result<T>,
{
    let rows = stmt.query_map(params, mapper)?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item?);
    }
    Ok(out)
}
