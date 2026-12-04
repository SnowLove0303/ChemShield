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
pub struct EvaluationResultRecord {
    pub id: String,
    pub project_id: String,
    pub model_code: String,
    pub country_region: Option<String>,
    pub industry: Option<String>,
    pub result_json: String,
    pub evaluated_at: String,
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
    pub scope: Option<String>,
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
         ORDER BY evaluated_at DESC"
            .to_owned()
    } else {
        format!(
            "SELECT id, project_id, model_code, country_region, industry, result_json, evaluated_at
             FROM evaluation_results
             WHERE {}
             ORDER BY evaluated_at DESC",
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
    conn.execute(
        "INSERT INTO regulations (id, code, name_zh, name_en, country_region, industry, version)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
           code = excluded.code,
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           country_region = excluded.country_region,
           industry = excluded.industry,
           version = excluded.version",
        params![
            regulation.id,
            regulation.code,
            regulation.name_zh,
            regulation.name_en,
            regulation.country_region,
            regulation.industry,
            regulation.version,
        ],
    )?;
    Ok(())
}

/// Upserts a regulation keyed by `code` and returns the persisted `id`.
pub fn upsert_regulation_by_code(
    conn: &Connection,
    regulation: &RegulationRecord,
) -> DbResult<String> {
    let persisted_id: String = conn.query_row(
        "INSERT INTO regulations (id, code, name_zh, name_en, country_region, industry, version)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(code) DO UPDATE SET
           name_zh = excluded.name_zh,
           name_en = excluded.name_en,
           country_region = excluded.country_region,
           industry = excluded.industry,
           version = excluded.version
         RETURNING id",
        params![
            regulation.id,
            regulation.code,
            regulation.name_zh,
            regulation.name_en,
            regulation.country_region,
            regulation.industry,
            regulation.version,
        ],
        |row| row.get(0),
    )?;
    Ok(persisted_id)
}

pub fn query_regulations(
    conn: &Connection,
    countries: &[&str],
    industries: &[&str],
) -> DbResult<Vec<RegulationRecord>> {
    let mut clauses = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if !countries.is_empty() {
        clauses.push(build_token_match_clause("country_region", countries, &mut values));
    }
    if !industries.is_empty() {
        clauses.push(build_token_match_clause("industry", industries, &mut values));
    }

    let sql = if clauses.is_empty() {
        "SELECT id, code, name_zh, name_en, country_region, industry, version
         FROM regulations
         ORDER BY code ASC"
            .to_owned()
    } else {
        format!(
            "SELECT id, code, name_zh, name_en, country_region, industry, version
             FROM regulations
             WHERE {}
             ORDER BY code ASC",
            clauses.join(" AND ")
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    collect_rows(&mut stmt, rusqlite::params_from_iter(values), |row| {
        Ok(RegulationRecord {
            id: row.get(0)?,
            code: row.get(1)?,
            name_zh: row.get(2)?,
            name_en: row.get(3)?,
            country_region: row.get(4)?,
            industry: row.get(5)?,
            version: row.get(6)?,
        })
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
    conn.execute(
        "INSERT INTO regulation_rules (
           id, regulation_id, group_id, cas_no, substance_name, rule_mode, limit_value, limit_unit, scope
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
           regulation_id = excluded.regulation_id,
           group_id = excluded.group_id,
           cas_no = excluded.cas_no,
           substance_name = excluded.substance_name,
           rule_mode = excluded.rule_mode,
           limit_value = excluded.limit_value,
           limit_unit = excluded.limit_unit,
           scope = excluded.scope",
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
        "SELECT id, regulation_id, group_id, cas_no, substance_name, rule_mode, limit_value, limit_unit, scope
         FROM regulation_rules
         WHERE regulation_id = ?1
         ORDER BY cas_no ASC, id ASC",
    )?;
    collect_rows(&mut stmt, params![regulation_id], |row| {
        Ok(RegulationRuleRecord {
            id: row.get(0)?,
            regulation_id: row.get(1)?,
            group_id: row.get(2)?,
            cas_no: row.get(3)?,
            substance_name: row.get(4)?,
            rule_mode: row.get(5)?,
            limit_value: row.get(6)?,
            limit_unit: row.get(7)?,
            scope: row.get(8)?,
        })
    })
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
