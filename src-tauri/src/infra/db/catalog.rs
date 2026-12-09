use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use rusqlite::{params, types::Value, Connection};
use serde::{Deserialize, Serialize};

use super::{open_connection, DbResult};
use crate::core::cas::normalize_cas;
use crate::core::report::CasNameMetadata;

const CATALOG_SCHEMA_SQL: &str = "
CREATE TABLE IF NOT EXISTS cas_catalog (
    cas_no TEXT PRIMARY KEY NOT NULL,
    name_zh TEXT,
    name_en TEXT,
    aliases_zh TEXT,
    source TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS cas_missing_names (
    cas_no TEXT PRIMARY KEY NOT NULL,
    hit_count INTEGER NOT NULL DEFAULT 1,
    last_source TEXT NOT NULL DEFAULT 'INPUT_LOOKUP',
    sample_hint TEXT,
    status TEXT NOT NULL DEFAULT 'PENDING',
    first_seen_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')),
    last_seen_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')),
    resolved_at TEXT
);
";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingCasNameRecord {
    pub cas_no: String,
    pub hit_count: i64,
    pub last_source: String,
    pub sample_hint: Option<String>,
    pub status: String,
    pub first_seen_at: String,
    pub last_seen_at: String,
    pub resolved_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasNameSearchHit {
    pub cas_no: String,
    pub name_zh: Option<String>,
    pub name_en: Option<String>,
    pub aliases_zh: Option<String>,
    pub source: String,
    pub controlled_reg_count: usize,
    pub controlled_reg_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchCasNameSearchItem {
    pub query: String,
    pub hits: Vec<CasNameSearchHit>,
}

/// Initializes the companion CAS chemical name catalog database.
pub fn open_and_init_catalog(path: &Path) -> DbResult<Connection> {
    let conn = open_connection(path)?;
    init_catalog_schema(&conn)?;
    Ok(conn)
}

/// Applies the idempotent schema for `cas_catalog.db`.
pub fn init_catalog_schema(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(CATALOG_SCHEMA_SQL)?;
    migrate_catalog_columns(conn)?;
    Ok(())
}

fn migrate_catalog_columns(conn: &Connection) -> DbResult<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(cas_catalog)")?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<HashSet<String>, _>>()?;
    if !cols.contains("aliases_zh") {
        conn.execute("ALTER TABLE cas_catalog ADD COLUMN aliases_zh TEXT", [])?;
    }
    Ok(())
}

/// Seeds or backfills common aliases into `cas_catalog.db` from a TSV file without overriding curated entries.
pub fn seed_catalog_from_tsv_if_empty(conn: &mut Connection, tsv_path: &Path) -> DbResult<usize> {
    let existing_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cas_catalog WHERE source = 'IECSC'",
        [],
        |row| row.get(0),
    )?;
    let alias_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cas_catalog WHERE aliases_zh IS NOT NULL AND TRIM(aliases_zh) != ''",
        [],
        |row| row.get(0),
    )?;
    if existing_count > 0 && alias_count > 0 {
        return Ok(0);
    }

    let file = File::open(tsv_path)?;
    let reader = BufReader::new(file);
    sync_catalog_from_tsv_reader(conn, reader)
}

/// Incrementally merges CAS names/aliases from TSV text without overwriting user `MANUAL` overrides.
pub fn sync_catalog_from_tsv_str(conn: &mut Connection, tsv_content: &str) -> DbResult<usize> {
    sync_catalog_from_tsv_reader(conn, std::io::Cursor::new(tsv_content.as_bytes()))
}

fn sync_catalog_from_tsv_reader<R: BufRead>(conn: &mut Connection, reader: R) -> DbResult<usize> {
    let tx = conn.transaction()?;
    let mut changed = 0usize;

    {
        let mut stmt = tx.prepare(
            "INSERT INTO cas_catalog (cas_no, name_zh, name_en, aliases_zh, source)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(cas_no) DO UPDATE SET
               aliases_zh = COALESCE(NULLIF(TRIM(cas_catalog.aliases_zh), ''), excluded.aliases_zh),
               name_zh = COALESCE(cas_catalog.name_zh, excluded.name_zh),
               name_en = COALESCE(cas_catalog.name_en, excluded.name_en)",
        )?;

        let mut resolve_stmt = tx.prepare(
            "UPDATE cas_missing_names
             SET status = 'RESOLVED',
                 resolved_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE cas_no = ?1 AND status = 'PENDING'",
        )?;

        for line_res in reader.lines() {
            let line = line_res?;
            let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
            if trimmed.is_empty() {
                continue;
            }
            let mut cols = trimmed.split('\t');
            let raw_cas = cols.next().unwrap_or("").trim();
            let raw_zh = cols.next().unwrap_or("").trim();
            let raw_en = cols.next().unwrap_or("").trim();
            let raw_aliases = cols.next().unwrap_or("").trim();
            let raw_source = cols.next().unwrap_or("").trim();
            if raw_cas.is_empty() || (raw_zh.is_empty() && raw_en.is_empty()) {
                continue;
            }
            let Ok(canonical_cas) = normalize_cas(raw_cas) else {
                continue;
            };
            let name_zh = (!raw_zh.is_empty()).then_some(raw_zh);
            let name_en = (!raw_en.is_empty()).then_some(raw_en);
            let aliases_zh = (!raw_aliases.is_empty()).then_some(raw_aliases);
            let source = match raw_source.to_ascii_uppercase().as_str() {
                "WIKIDATA" => "WIKIDATA",
                _ => "IECSC",
            };
            changed += stmt.execute(params![canonical_cas, name_zh, name_en, aliases_zh, source])?;
            if name_zh.is_some() {
                let _ = resolve_stmt.execute(params![canonical_cas]);
            }
        }
    }

    tx.commit()?;
    Ok(changed)
}

/// Inserts or updates a user-curated or online-cached CAS name entry after canonical validation.
pub fn upsert_catalog_entry(
    conn: &Connection,
    raw_cas: &str,
    name_zh: Option<&str>,
    name_en: Option<&str>,
    aliases_zh: Option<&str>,
    source: &str,
) -> Result<CasNameMetadata, String> {
    let canonical_cas = normalize_cas(raw_cas).map_err(|err| err.to_string())?;
    let clean_zh = name_zh.map(str::trim).filter(|s| !s.is_empty()).map(ToOwned::to_owned);
    let clean_en = name_en.map(str::trim).filter(|s| !s.is_empty()).map(ToOwned::to_owned);
    let clean_aliases = aliases_zh.map(str::trim).filter(|s| !s.is_empty()).map(ToOwned::to_owned);
    if clean_zh.is_none() && clean_en.is_none() {
        return Err("请至少填写中文名称或英文名称".to_owned());
    }

    let clean_source = match source.trim().to_ascii_uppercase().as_str() {
        "MANUAL" => "MANUAL",
        "WIKIDATA" => "WIKIDATA",
        "PUBCHEM" => "PUBCHEM",
        "WIKIDATA_PUBCHEM" => "WIKIDATA_PUBCHEM",
        _ => "MANUAL",
    };

    conn.execute(
        "INSERT INTO cas_catalog (cas_no, name_zh, name_en, aliases_zh, source)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(cas_no) DO UPDATE SET
           name_zh = CASE
             WHEN excluded.source = 'MANUAL' THEN COALESCE(excluded.name_zh, cas_catalog.name_zh)
             ELSE COALESCE(cas_catalog.name_zh, excluded.name_zh)
           END,
           name_en = COALESCE(excluded.name_en, cas_catalog.name_en),
           aliases_zh = COALESCE(excluded.aliases_zh, cas_catalog.aliases_zh),
           source = CASE
             WHEN cas_catalog.source = 'MANUAL' AND excluded.source != 'MANUAL' THEN cas_catalog.source
             ELSE excluded.source
           END,
           updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')",
        params![canonical_cas, clean_zh, clean_en, clean_aliases, clean_source],
    )
    .map_err(|err| err.to_string())?;

    if clean_zh.is_some() {
        let _ = conn.execute(
            "UPDATE cas_missing_names
             SET status = 'RESOLVED',
                 resolved_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE cas_no = ?1 AND status = 'PENDING'",
            params![canonical_cas],
        );
    }

    let mut out = lookup_catalog_batch(conn, std::slice::from_ref(&canonical_cas))
        .map_err(|err| err.to_string())?;
    Ok(out.remove(&canonical_cas).unwrap_or(CasNameMetadata {
        name_zh: clean_zh,
        name_en: clean_en,
        aliases_zh: clean_aliases,
        source: clean_source.to_owned(),
    }))
}

/// Queries `cas_catalog.db` for a batch of canonical CAS numbers.
pub fn lookup_catalog_batch(
    conn: &Connection,
    cas_list: &[String],
) -> DbResult<HashMap<String, CasNameMetadata>> {
    let unique = dedupe_cas(cas_list);
    let mut map = HashMap::new();
    if unique.is_empty() {
        return Ok(map);
    }

    for chunk in unique.chunks(400) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT cas_no, name_zh, name_en, aliases_zh, source
             FROM cas_catalog
             WHERE cas_no IN ({placeholders})"
        );
        let values: Vec<Value> = chunk.iter().cloned().map(Value::Text).collect();
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        for row_res in rows {
            let (cas_no, name_zh, name_en, aliases_zh, source) = row_res?;
            map.insert(
                cas_no,
                CasNameMetadata {
                    name_zh,
                    name_en,
                    aliases_zh,
                    source,
                },
            );
        }
    }

    Ok(map)
}

/// Cross-references `compliance.db` across all imported regulations (even unselected ones) for CAS names.
pub fn lookup_names_in_regulations(
    compliance_conn: &Connection,
    cas_list: &[String],
) -> DbResult<HashMap<String, CasNameMetadata>> {
    let unique = dedupe_cas(cas_list);
    let mut map: HashMap<String, CasNameMetadata> = HashMap::new();
    if unique.is_empty() {
        return Ok(map);
    }

    for chunk in unique.chunks(400) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT cas_no, substance_name
             FROM regulation_rules
             WHERE cas_no IN ({placeholders})
               AND substance_name IS NOT NULL
               AND TRIM(substance_name) != ''"
        );
        let values: Vec<Value> = chunk.iter().cloned().map(Value::Text).collect();
        let mut stmt = compliance_conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row_res in rows {
            let (cas_no, raw_name) = row_res?;
            let clean = raw_name.trim().to_owned();
            if clean.is_empty() {
                continue;
            }
            let has_zh = contains_cjk(&clean);
            let entry = map.entry(cas_no).or_insert_with(|| CasNameMetadata {
                name_zh: has_zh.then(|| clean.clone()),
                name_en: (!has_zh).then(|| clean.clone()),
                aliases_zh: None,
                source: "REGULATION_LIBRARY".to_owned(),
            });
            if has_zh && entry.name_zh.is_none() {
                entry.name_zh = Some(clean);
            } else if !has_zh && entry.name_en.is_none() {
                entry.name_en = Some(clean);
            }
        }
    }

    Ok(map)
}

/// Resolves CAS names with priority: MANUAL > IECSC/REGULATION_LIBRARY Chinese > cached online > English fallback.
pub fn resolve_cas_metadata_combined(
    compliance_conn: &Connection,
    catalog_conn: Option<&Connection>,
    cas_list: &[String],
) -> DbResult<HashMap<String, CasNameMetadata>> {
    let reg_names = lookup_names_in_regulations(compliance_conn, cas_list)?;
    let cat_names = match catalog_conn {
        Some(conn) => lookup_catalog_batch(conn, cas_list)?,
        None => HashMap::new(),
    };

    let mut combined = HashMap::new();
    for cas in dedupe_cas(cas_list) {
        let cat = cat_names.get(&cas);
        let reg = reg_names.get(&cas);

        let resolved = match (cat, reg) {
            (Some(c), r_opt) if c.source == "MANUAL" => Some(CasNameMetadata {
                name_zh: c.name_zh.clone().or_else(|| r_opt.and_then(|r| r.name_zh.clone())),
                name_en: c.name_en.clone().or_else(|| r_opt.and_then(|r| r.name_en.clone())),
                aliases_zh: c.aliases_zh.clone(),
                source: "MANUAL".to_owned(),
            }),
            (Some(c), Some(r)) => {
                let (name_zh, src) = if let Some(rz) = r.name_zh.clone() {
                    (Some(rz), r.source.clone())
                } else if let Some(cz) = c.name_zh.clone() {
                    (Some(cz), c.source.clone())
                } else {
                    (None, c.source.clone())
                };
                let name_en = c.name_en.clone().or_else(|| r.name_en.clone());
                Some(CasNameMetadata {
                    name_zh,
                    name_en,
                    aliases_zh: c.aliases_zh.clone(),
                    source: src,
                })
            }
            (Some(c), None) => Some(c.clone()),
            (None, Some(r)) => Some(r.clone()),
            (None, None) => None,
        };

        if let Some(meta) = resolved {
            combined.insert(cas, meta);
        }
    }

    Ok(combined)
}

/// Silently records valid CAS numbers missing a Chinese name into the system ledger (`cas_missing_names`).
/// Invalid CAS strings and CAS entries that already have a Chinese name in `cas_catalog` are ignored.
pub fn record_missing_cas_names(
    conn: &Connection,
    items: &[(String, Option<String>)],
    source: &str,
) -> DbResult<usize> {
    let mut normalized: Vec<(String, Option<String>)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (raw_cas, hint) in items {
        let Ok(canon) = normalize_cas(raw_cas) else {
            continue;
        };
        if seen.insert(canon.clone()) {
            let clean_hint = hint
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(120).collect::<String>());
            normalized.push((canon, clean_hint));
        }
    }
    if normalized.is_empty() {
        return Ok(0);
    }

    let cas_keys: Vec<String> = normalized.iter().map(|(c, _)| c.clone()).collect();
    let existing = lookup_catalog_batch(conn, &cas_keys)?;
    let clean_source = source.trim();
    let src_tag = if clean_source.is_empty() {
        "INPUT_LOOKUP"
    } else {
        clean_source
    };

    let mut recorded = 0usize;
    let mut stmt = conn.prepare(
        "INSERT INTO cas_missing_names (cas_no, hit_count, last_source, sample_hint, status)
         VALUES (?1, 1, ?2, ?3, 'PENDING')
         ON CONFLICT(cas_no) DO UPDATE SET
           hit_count = cas_missing_names.hit_count + 1,
           last_source = excluded.last_source,
           sample_hint = COALESCE(excluded.sample_hint, cas_missing_names.sample_hint),
           status = 'PENDING',
           last_seen_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'),
           resolved_at = NULL",
    )?;

    for (cas, hint) in normalized {
        let has_zh = existing
            .get(&cas)
            .and_then(|m| m.name_zh.as_deref())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if has_zh {
            continue;
        }
        recorded += stmt.execute(params![cas, src_tag, hint])?;
    }

    Ok(recorded)
}

/// Lists missing CAS name records from the system ledger ordered by frequency and recency.
pub fn list_missing_cas_names(
    conn: &Connection,
    status_filter: Option<&str>,
) -> DbResult<Vec<MissingCasNameRecord>> {
    let filter = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_uppercase);

    let mut out = Vec::new();
    if let Some(st) = filter {
        let mut stmt = conn.prepare(
            "SELECT cas_no, hit_count, last_source, sample_hint, status, first_seen_at, last_seen_at, resolved_at
             FROM cas_missing_names
             WHERE status = ?1
             ORDER BY hit_count DESC, last_seen_at DESC",
        )?;
        let rows = stmt.query_map(params![st], |row| {
            Ok(MissingCasNameRecord {
                cas_no: row.get(0)?,
                hit_count: row.get(1)?,
                last_source: row.get(2)?,
                sample_hint: row.get(3)?,
                status: row.get(4)?,
                first_seen_at: row.get(5)?,
                last_seen_at: row.get(6)?,
                resolved_at: row.get(7)?,
            })
        })?;
        for r in rows {
            out.push(r?);
        }
    } else {
        let mut stmt = conn.prepare(
            "SELECT cas_no, hit_count, last_source, sample_hint, status, first_seen_at, last_seen_at, resolved_at
             FROM cas_missing_names
             ORDER BY hit_count DESC, last_seen_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(MissingCasNameRecord {
                cas_no: row.get(0)?,
                hit_count: row.get(1)?,
                last_source: row.get(2)?,
                sample_hint: row.get(3)?,
                status: row.get(4)?,
                first_seen_at: row.get(5)?,
                last_seen_at: row.get(6)?,
                resolved_at: row.get(7)?,
            })
        })?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

/// Enriches a slice of CAS search hits with controlled regulation counts & sample names from `compliance.db`.
pub fn enrich_hits_with_controlled_counts(
    compliance_conn: &Connection,
    hits: &mut [CasNameSearchHit],
) -> DbResult<()> {
    if hits.is_empty() {
        return Ok(());
    }
    let cas_list: Vec<String> = hits.iter().map(|h| h.cas_no.clone()).collect();
    let unique = dedupe_cas(&cas_list);
    if unique.is_empty() {
        return Ok(());
    }

    let mut reg_map: HashMap<String, Vec<String>> = HashMap::new();
    for chunk in unique.chunks(200) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT DISTINCT rr.cas_no, r.name_zh
             FROM regulation_rules rr
             JOIN regulations r ON r.id = rr.regulation_id
             WHERE rr.cas_no IN ({placeholders})
             ORDER BY r.name_zh ASC"
        );
        let values: Vec<Value> = chunk.iter().cloned().map(Value::Text).collect();
        let mut stmt = compliance_conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for r in rows {
            let (cas_no, reg_name) = r?;
            reg_map.entry(cas_no).or_default().push(reg_name);
        }
    }

    for hit in hits.iter_mut() {
        if let Some(names) = reg_map.get(&hit.cas_no) {
            hit.controlled_reg_count = names.len();
            hit.controlled_reg_names = names.iter().take(4).cloned().collect();
        }
    }
    Ok(())
}

fn score_name_match(
    q_lower: &str,
    cas_no: &str,
    name_zh: Option<&str>,
    name_en: Option<&str>,
    aliases_zh: Option<&str>,
) -> (u8, usize) {
    let zh = name_zh.unwrap_or("").trim();
    let en = name_en.unwrap_or("").trim();
    let al = aliases_zh.unwrap_or("").trim();
    let zh_l = zh.to_ascii_lowercase();
    let en_l = en.to_ascii_lowercase();

    if cas_no.eq_ignore_ascii_case(q_lower) || zh_l == q_lower || en_l == q_lower {
        return (0, zh.chars().count());
    }
    if !al.is_empty() {
        for tok in al.split([';', '；', '、', ',', '，']) {
            let t = tok.trim().to_ascii_lowercase();
            if t == q_lower {
                return (1, zh.chars().count());
            }
        }
    }
    if zh_l.starts_with(q_lower) || en_l.starts_with(q_lower) {
        return (2, zh.chars().count());
    }
    if !al.is_empty() {
        for tok in al.split([';', '；', '、', ',', '，']) {
            if tok.trim().to_ascii_lowercase().starts_with(q_lower) {
                return (3, zh.chars().count());
            }
        }
    }
    let len_metric = if !zh.is_empty() {
        zh.chars().count()
    } else {
        en.chars().count()
    };
    (4, len_metric)
}

fn escape_like_pattern(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    for ch in input.chars() {
        match ch {
            '%' | '_' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Offline ranked search by Chinese name, English name, industry abbreviation/alias, or CAS number.
pub fn search_cas_catalog_by_name(
    catalog_conn: &Connection,
    compliance_conn: Option<&Connection>,
    raw_query: &str,
    limit: usize,
) -> DbResult<Vec<CasNameSearchHit>> {
    let q = raw_query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let max_out = limit.clamp(1, 50);
    let q_lower = q.to_ascii_lowercase();
    let escaped = escape_like_pattern(q);
    let like_pat = format!("%{escaped}%");
    let fetch_cap = (max_out * 6).clamp(60, 240) as i64;

    let mut stmt = catalog_conn.prepare(
        "SELECT cas_no, name_zh, name_en, aliases_zh, source
         FROM cas_catalog
         WHERE cas_no = ?1
            OR LOWER(COALESCE(name_zh, '')) = ?2
            OR LOWER(COALESCE(name_en, '')) = ?2
            OR COALESCE(name_zh, '') LIKE ?3 ESCAPE '\\'
            OR COALESCE(aliases_zh, '') LIKE ?3 ESCAPE '\\'
            OR COALESCE(name_en, '') LIKE ?3 ESCAPE '\\'
         LIMIT ?4",
    )?;
    let rows = stmt.query_map(params![q, q_lower, like_pat, fetch_cap], |row| {
        Ok(CasNameSearchHit {
            cas_no: row.get(0)?,
            name_zh: row.get(1)?,
            name_en: row.get(2)?,
            aliases_zh: row.get(3)?,
            source: row.get(4)?,
            controlled_reg_count: 0,
            controlled_reg_names: Vec::new(),
        })
    })?;

    let mut scored: Vec<((u8, usize), CasNameSearchHit)> = Vec::new();
    for r in rows {
        let hit = r?;
        let score = score_name_match(
            &q_lower,
            &hit.cas_no,
            hit.name_zh.as_deref(),
            hit.name_en.as_deref(),
            hit.aliases_zh.as_deref(),
        );
        scored.push((score, hit));
    }

    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cas_no.cmp(&b.1.cas_no)));
    let mut hits: Vec<CasNameSearchHit> = scored.into_iter().take(max_out).map(|(_, h)| h).collect();

    if let Some(comp) = compliance_conn {
        enrich_hits_with_controlled_counts(comp, &mut hits)?;
    }

    Ok(hits)
}

/// Batch offline name-to-CAS search for a list of chemical names/abbreviations.
pub fn batch_search_cas_catalog_by_names(
    catalog_conn: &Connection,
    compliance_conn: Option<&Connection>,
    queries: &[String],
    per_query_limit: usize,
) -> DbResult<Vec<BatchCasNameSearchItem>> {
    let mut out = Vec::new();
    for raw in queries {
        let q = raw.trim();
        if q.is_empty() {
            continue;
        }
        let hits = search_cas_catalog_by_name(catalog_conn, compliance_conn, q, per_query_limit)?;
        out.push(BatchCasNameSearchItem {
            query: q.to_owned(),
            hits,
        });
    }
    Ok(out)
}

fn dedupe_cas(cas_list: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for raw in cas_list {
        if let Ok(canon) = normalize_cas(raw) {
            if seen.insert(canon.clone()) {
                out.push(canon);
            }
        }
    }
    out
}

fn contains_cjk(text: &str) -> bool {
    text.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::db::open_in_memory;
    use std::io::Write;

    #[test]
    fn seeds_tsv_looks_up_and_prioritizes_manual_override() {
        let compliance = open_in_memory().unwrap();
        crate::infra::db::init_schema(&compliance).unwrap();

        let mut catalog = open_in_memory().unwrap();
        init_catalog_schema(&catalog).unwrap();

        let tmp_dir = std::env::temp_dir();
        let tmp_tsv = tmp_dir.join(format!("test_iecsc_{}.tsv", std::process::id()));
        {
            let mut f = File::create(&tmp_tsv).unwrap();
            writeln!(f, "64742-95-6\t轻芳烃溶剂石脑油(石油)\tSolvent naphtha").unwrap();
            writeln!(f, "7732-18-5\t水\tWater").unwrap();
            writeln!(f, "108-01-0\t2-(二甲氨基)乙醇\t2-(Dimethylamine)ethanol\tN,N-二甲基乙醇胺；二甲基乙醇胺").unwrap();
        }

        let count = seed_catalog_from_tsv_if_empty(&mut catalog, &tmp_tsv).unwrap();
        let _ = std::fs::remove_file(&tmp_tsv);
        assert_eq!(count, 3);

        let idempotent = seed_catalog_from_tsv_if_empty(&mut catalog, Path::new("nonexistent.tsv")).unwrap();
        assert_eq!(idempotent, 0);

        upsert_catalog_entry(&catalog, "7732-18-5", Some("纯水（车间习惯）"), None, None, "MANUAL").unwrap();
        upsert_catalog_entry(&catalog, "108-01-0", Some("二甲基乙醇胺"), None, None, "MANUAL").unwrap();

        let resolved = resolve_cas_metadata_combined(
            &compliance,
            Some(&catalog),
            &["64742-95-6".into(), "7732-18-5".into(), "108-01-0".into()],
        )
        .unwrap();

        assert_eq!(
            resolved.get("64742-95-6").and_then(|m| m.name_zh.as_deref()),
            Some("轻芳烃溶剂石脑油(石油)")
        );
        assert_eq!(resolved.get("64742-95-6").map(|m| m.source.as_str()), Some("IECSC"));
        assert_eq!(
            resolved.get("7732-18-5").and_then(|m| m.name_zh.as_deref()),
            Some("纯水（车间习惯）")
        );
        assert_eq!(resolved.get("7732-18-5").map(|m| m.source.as_str()), Some("MANUAL"));
        assert_eq!(
            resolved.get("108-01-0").and_then(|m| m.aliases_zh.as_deref()),
            Some("N,N-二甲基乙醇胺；二甲基乙醇胺")
        );
    }

    #[test]
    fn migrates_legacy_catalog_without_aliases_and_preserves_manual() {
        let mut catalog = open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE cas_catalog (
                    cas_no TEXT PRIMARY KEY NOT NULL,
                    name_zh TEXT,
                    name_en TEXT,
                    source TEXT NOT NULL
                );
                INSERT INTO cas_catalog (cas_no, name_zh, name_en, source)
                VALUES ('108-01-0', '2-(二甲氨基)乙醇', '2-(Dimethylamine)ethanol', 'IECSC'),
                       ('872-50-4', '我的NMP', 'N-methyl-2-pyrrolidone', 'MANUAL');",
            )
            .unwrap();
        init_catalog_schema(&catalog).unwrap();

        let tmp_tsv = std::env::temp_dir().join(format!("test_migrate_{}.tsv", std::process::id()));
        {
            let mut f = File::create(&tmp_tsv).unwrap();
            writeln!(f, "108-01-0\t2-(二甲氨基)乙醇\t2-(Dimethylamine)ethanol\tN,N-二甲基乙醇胺；二甲基乙醇胺").unwrap();
            writeln!(f, "872-50-4\t1-甲基-2-吡咯烷酮\tN-methyl-2-pyrrolidone\tNMP；N-甲基吡咯烷酮").unwrap();
        }
        let updated = seed_catalog_from_tsv_if_empty(&mut catalog, &tmp_tsv).unwrap();
        let _ = std::fs::remove_file(&tmp_tsv);
        assert_eq!(updated, 2);

        let batch = lookup_catalog_batch(&catalog, &["108-01-0".into(), "872-50-4".into()]).unwrap();
        assert_eq!(
            batch.get("108-01-0").and_then(|m| m.aliases_zh.as_deref()),
            Some("N,N-二甲基乙醇胺；二甲基乙醇胺")
        );
        assert_eq!(batch.get("872-50-4").and_then(|m| m.name_zh.as_deref()), Some("我的NMP"));
        assert_eq!(batch.get("872-50-4").and_then(|m| m.aliases_zh.as_deref()), Some("NMP；N-甲基吡咯烷酮"));
    }

    #[test]
    fn sync_catalog_from_tsv_str_adds_new_entries_while_preserving_manual() {
        let mut catalog = open_in_memory().unwrap();
        init_catalog_schema(&catalog).unwrap();
        upsert_catalog_entry(&catalog, "7439-92-1", Some("我的自定义铅"), Some("Lead"), Some("铅块"), "MANUAL").unwrap();

        let tsv = "7439-92-1\t铅\tLead\t铅粉\tIECSC\n95-54-5\t邻苯二胺\t1,2-Diaminobenzene\tOPD\tIECSC\n";
        sync_catalog_from_tsv_str(&mut catalog, tsv).unwrap();

        let batch = lookup_catalog_batch(&catalog, &["7439-92-1".into(), "95-54-5".into()]).unwrap();
        assert_eq!(batch.get("7439-92-1").and_then(|m| m.name_zh.as_deref()), Some("我的自定义铅"));
        assert_eq!(batch.get("7439-92-1").and_then(|m| m.aliases_zh.as_deref()), Some("铅块"));
        assert_eq!(batch.get("7439-92-1").map(|m| m.source.as_str()), Some("MANUAL"));
        assert_eq!(batch.get("95-54-5").and_then(|m| m.name_zh.as_deref()), Some("邻苯二胺"));
        assert_eq!(batch.get("95-54-5").and_then(|m| m.aliases_zh.as_deref()), Some("OPD"));
    }

    #[test]
    fn records_missing_cas_names_dedupes_rejects_invalid_and_auto_resolves() {
        let mut catalog = open_in_memory().unwrap();
        init_catalog_schema(&catalog).unwrap();
        upsert_catalog_entry(&catalog, "7732-18-5", Some("水"), Some("Water"), None, "MANUAL")
            .unwrap();

        // 9009-54-5 is missing; 7732-18-5 already has Chinese name; "invalid-cas" is malformed.
        let n1 = record_missing_cas_names(
            &catalog,
            &[
                ("9009-54-5".into(), Some("聚氨酯分散体".into())),
                ("7732-18-5".into(), Some("去离子水".into())),
                ("invalid-cas".into(), None),
            ],
            "INPUT_LOOKUP",
        )
        .unwrap();
        assert_eq!(n1, 1);

        // Second hit increments hit_count and updates source without duplicating rows.
        let n2 = record_missing_cas_names(
            &catalog,
            &[("9009-54-5".into(), None)],
            "COMPLIANCE_CHECK",
        )
        .unwrap();
        assert_eq!(n2, 1);

        let pending = list_missing_cas_names(&catalog, Some("PENDING")).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].cas_no, "9009-54-5");
        assert_eq!(pending[0].hit_count, 2);
        assert_eq!(pending[0].sample_hint.as_deref(), Some("聚氨酯分散体"));
        assert_eq!(pending[0].last_source, "COMPLIANCE_CHECK");

        // Syncing or manually adding a Chinese name auto-resolves the missing entry.
        sync_catalog_from_tsv_str(&mut catalog, "9009-54-5\t聚氨酯\tPolyurethane\tPUD\tIECSC\n")
            .unwrap();
        assert!(list_missing_cas_names(&catalog, Some("PENDING"))
            .unwrap()
            .is_empty());
        let resolved = list_missing_cas_names(&catalog, Some("RESOLVED")).unwrap();
        assert_eq!(resolved.len(), 1);
        assert!(resolved[0].resolved_at.is_some());
    }

    #[test]
    fn searches_cas_by_name_alias_and_enriches_controlled_counts() {
        let compliance = open_in_memory().unwrap();
        crate::infra::db::init_schema(&compliance).unwrap();

        let mut catalog = open_in_memory().unwrap();
        init_catalog_schema(&catalog).unwrap();
        let tsv = concat!(
            "7732-18-5\t水\tWater\t去离子水;纯水\tIECSC\n",
            "111-76-2\t2-丁氧基乙醇\t2-Butoxyethanol\tBCS;乙二醇丁醚;防白水\tIECSC\n",
            "919-30-2\t3-氨丙基三乙氧基硅烷\t3-Aminopropyltriethoxysilane\tKH-550;硅烷偶联剂\tIECSC\n",
            "100-99-2\t三异丁基铝水溶液\tTriisobutylaluminum water\t\tIECSC\n"
        );
        sync_catalog_from_tsv_str(&mut catalog, tsv).unwrap();

        // Exact match "水" must rank before longer compound containing "水"
        let water_hits = search_cas_catalog_by_name(&catalog, Some(&compliance), "水", 10).unwrap();
        assert!(!water_hits.is_empty());
        assert_eq!(water_hits[0].cas_no, "7732-18-5");

        // Industry abbreviation "KH-550" and "BCS" must resolve directly to rank #1
        let kh_hits = search_cas_catalog_by_name(&catalog, Some(&compliance), "KH-550", 5).unwrap();
        assert_eq!(kh_hits.len(), 1);
        assert_eq!(kh_hits[0].cas_no, "919-30-2");

        let batch = batch_search_cas_catalog_by_names(
            &catalog,
            Some(&compliance),
            &["BCS".into(), "不存在的化学品XYZ".into()],
            5,
        )
        .unwrap();
        assert_eq!(batch.len(), 2);
        assert_eq!(batch[0].hits[0].cas_no, "111-76-2");
        assert!(batch[1].hits.is_empty());
    }
}
