use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::core::cas::{validate_rule_subject, CasError};
use crate::infra::db::{
    repo::{
        get_substance_group_by_code, replace_rules_for_regulation, set_regulation_source_docs,
        upsert_regulation_by_code, upsert_substance_group_by_code, RegulationProfile,
        RegulationRecord, RegulationRuleRecord, RegulationSourceDoc, SubstanceGroupRecord,
    },
    DbError,
};

const ALLOWED_GROUP_KINDS: &[&str] = &["GROUP", "ELEMENT"];
const ALLOWED_RULE_MODES: &[&str] = &["BLACKLIST", "GROUP_SUM", "WHITELIST", "CONDITIONAL"];
const ALLOWED_CONTROL_TYPES: &[&str] = &[
    "LIMIT",
    "BAN",
    "SCENARIO_BAN",
    "EXPOSURE_LABEL",
    "TIERED_LIMIT",
    "CUSTOMER_LIST",
    "PERMIT_AND_FILING",
    "OCCUPATIONAL_CONTROL",
    "LABEL_AND_USE",
    "TRAINING_OR_PROCESS",
];
const ALLOWED_SOURCE_DOC_TYPES: &[&str] = &[
    "OFFICIAL_TEXT",
    "EXEMPTION_SCHEDULE",
    "GUIDANCE",
    "TEST_STANDARD",
    "ENTERPRISE_SPEC",
];

#[derive(Debug, Error)]
pub enum PackError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid JSON pack: {0}")]
    Json(#[from] serde_json::Error),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("CAS error at rule #{index}: {source}")]
    Cas { index: usize, source: CasError },
    #[error("database error: {0}")]
    Db(#[from] DbError),
    #[error("sqlite transaction error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegulationPack {
    pub schema_version: String,
    pub regulation: PackRegulation,
    #[serde(default)]
    pub groups: Vec<PackGroup>,
    pub rules: Vec<PackRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackRegulation {
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub country_region: String,
    pub industry: String,
    pub version: String,
    #[serde(default)]
    pub profile: Option<RegulationProfile>,
    #[serde(default)]
    pub source_documents: Option<Vec<RegulationSourceDoc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackGroup {
    pub code: String,
    pub name_zh: String,
    pub name_en: Option<String>,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackRule {
    pub group_code: Option<String>,
    pub cas_no: String,
    pub substance_name: Option<String>,
    pub rule_mode: String,
    pub limit_value: Option<f64>,
    pub limit_unit: Option<String>,
    #[serde(default)]
    pub limit_text: Option<String>,
    pub scope: Option<String>,
    #[serde(default)]
    pub control_type: Option<String>,
    #[serde(default)]
    pub applicable_tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub regulation_code: String,
    pub regulation_id: String,
    pub groups_upserted: usize,
    pub rules_written: usize,
}

pub fn import_regulation_pack_file(
    conn: &mut Connection,
    path: &Path,
) -> Result<ImportSummary, PackError> {
    let raw = std::fs::read_to_string(path)?;
    import_regulation_pack_str(conn, &raw)
}

pub fn import_regulation_pack_str(
    conn: &mut Connection,
    json_text: &str,
) -> Result<ImportSummary, PackError> {
    let pack: RegulationPack = serde_json::from_str(json_text)?;
    validate_pack_header(&pack)?;

    let mut declared_groups = HashSet::new();
    for (idx, grp) in pack.groups.iter().enumerate() {
        require_non_empty(&grp.code, &format!("groups[{idx}].code"))?;
        require_non_empty(&grp.name_zh, &format!("groups[{idx}].name_zh"))?;
        if !ALLOWED_GROUP_KINDS.contains(&grp.kind.trim()) {
            return Err(PackError::Validation(format!(
                "groups[{idx}].kind must be one of {ALLOWED_GROUP_KINDS:?}, got '{}'",
                grp.kind
            )));
        }
        if !declared_groups.insert(grp.code.trim().to_owned()) {
            return Err(PackError::Validation(format!(
                "duplicate group code '{}' in pack",
                grp.code
            )));
        }
    }

    let mut normalized_rules = Vec::with_capacity(pack.rules.len());
    let mut seen_rule_keys = HashSet::new();

    for (idx, rule) in pack.rules.iter().enumerate() {
        let canonical_cas = validate_rule_subject(&rule.cas_no)
            .map_err(|source| PackError::Cas { index: idx, source })?;
        let mode = rule.rule_mode.trim();
        if !ALLOWED_RULE_MODES.contains(&mode) {
            return Err(PackError::Validation(format!(
                "rules[{idx}].rule_mode must be one of {ALLOWED_RULE_MODES:?}, got '{mode}'"
            )));
        }

        let unit = rule
            .limit_unit
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .unwrap_or("ppm")
            .to_owned();

        let group_code = rule
            .group_code
            .as_deref()
            .map(str::trim)
            .filter(|g| !g.is_empty())
            .map(ToOwned::to_owned);

        let scope = rule
            .scope
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        let rule_key = format!(
            "{}:{}:{}:{}:{}",
            pack.regulation.code.trim(),
            group_code.as_deref().unwrap_or("_"),
            canonical_cas,
            mode,
            scope.as_deref().unwrap_or("_")
        );
        if !seen_rule_keys.insert(rule_key.clone()) {
            return Err(PackError::Validation(format!(
                "duplicate rule key '{rule_key}' at rules[{idx}]"
            )));
        }

        let control_type = rule
            .control_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_ascii_uppercase());
        if let Some(ct) = control_type.as_deref() {
            if !ALLOWED_CONTROL_TYPES.contains(&ct) {
                return Err(PackError::Validation(format!(
                    "rules[{idx}].control_type must be one of {ALLOWED_CONTROL_TYPES:?}, got '{ct}'"
                )));
            }
        }
        let mut applicable_tags = Vec::new();
        for raw_tag in rule.applicable_tags.as_deref().unwrap_or(&[]) {
            let trimmed = raw_tag.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((dim, val)) = trimmed.split_once(':') else {
                return Err(PackError::Validation(format!(
                    "rules[{idx}].applicable_tags entry '{trimmed}' must use 'dimension:value' format"
                )));
            };
            if dim.trim().is_empty() || val.trim().is_empty() {
                return Err(PackError::Validation(format!(
                    "rules[{idx}].applicable_tags entry '{trimmed}' must have non-empty dimension and value"
                )));
            }
            applicable_tags.push(format!("{}:{}", dim.trim().to_ascii_lowercase(), val.trim()));
        }

        normalized_rules.push((
            rule_key,
            group_code,
            canonical_cas,
            rule.substance_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            mode.to_owned(),
            rule.limit_value,
            unit,
            normalize_opt(&rule.limit_text),
            scope,
            control_type,
            applicable_tags,
        ));
    }

    let mut normalized_source_docs = Vec::new();
    for (idx, doc) in pack
        .regulation
        .source_documents
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        require_non_empty(&doc.doc_id, &format!("regulation.source_documents[{idx}].doc_id"))?;
        require_non_empty(&doc.title, &format!("regulation.source_documents[{idx}].title"))?;
        require_non_empty(
            &doc.content_markdown,
            &format!("regulation.source_documents[{idx}].content_markdown"),
        )?;
        let dtype = doc.doc_type.trim();
        if !ALLOWED_SOURCE_DOC_TYPES.contains(&dtype) {
            return Err(PackError::Validation(format!(
                "regulation.source_documents[{idx}].doc_type must be one of {ALLOWED_SOURCE_DOC_TYPES:?}, got '{dtype}'"
            )));
        }
        normalized_source_docs.push(RegulationSourceDoc {
            doc_id: doc.doc_id.trim().to_owned(),
            title: doc.title.trim().to_owned(),
            doc_type: dtype.to_owned(),
            language: normalize_opt(&doc.language),
            official_ref: normalize_opt(&doc.official_ref),
            source_url: normalize_opt(&doc.source_url),
            source_path: normalize_opt(&doc.source_path),
            content_markdown: doc.content_markdown.trim().to_owned(),
        });
    }

    let tx = conn.transaction()?;

    let reg_code = pack.regulation.code.trim().to_owned();
    let reg_id = upsert_regulation_by_code(
        &tx,
        &RegulationRecord {
            id: reg_code.clone(),
            code: reg_code.clone(),
            name_zh: pack.regulation.name_zh.trim().to_owned(),
            name_en: normalize_opt(&pack.regulation.name_en),
            country_region: pack.regulation.country_region.trim().to_owned(),
            industry: pack.regulation.industry.trim().to_owned(),
            version: pack.regulation.version.trim().to_owned(),
            profile: normalize_profile(pack.regulation.profile.as_ref()),
        },
    )?;
    if !normalized_source_docs.is_empty() {
        set_regulation_source_docs(&tx, &reg_id, &normalized_source_docs)?;
    }

    let mut group_id_by_code = HashMap::new();
    for grp in &pack.groups {
        let code = grp.code.trim().to_owned();
        let gid = upsert_substance_group_by_code(
            &tx,
            &SubstanceGroupRecord {
                id: code.clone(),
                code: code.clone(),
                name_zh: grp.name_zh.trim().to_owned(),
                name_en: normalize_opt(&grp.name_en),
                kind: grp.kind.trim().to_owned(),
            },
        )?;
        group_id_by_code.insert(code, gid);
    }

    let mut rule_records = Vec::with_capacity(normalized_rules.len());
    for (
        rule_id,
        group_code,
        cas_no,
        substance_name,
        rule_mode,
        limit_value,
        limit_unit,
        limit_text,
        scope,
        control_type,
        applicable_tags,
    ) in normalized_rules
    {
        let resolved_group_id = match group_code {
            Some(gc) => {
                if let Some(gid) = group_id_by_code.get(&gc) {
                    Some(gid.clone())
                } else if let Some(existing) = get_substance_group_by_code(&tx, &gc)? {
                    group_id_by_code.insert(gc, existing.id.clone());
                    Some(existing.id)
                } else {
                    return Err(PackError::Validation(format!(
                        "rule references unknown group_code '{gc}'"
                    )));
                }
            }
            None => None,
        };

        rule_records.push(RegulationRuleRecord {
            id: rule_id,
            regulation_id: reg_id.clone(),
            group_id: resolved_group_id,
            cas_no,
            substance_name,
            rule_mode,
            limit_value,
            limit_unit,
            limit_text,
            scope,
            control_type,
            applicable_tags,
        });
    }

    let rules_written = replace_rules_for_regulation(&tx, &reg_id, &rule_records)?;
    tx.commit()?;

    Ok(ImportSummary {
        regulation_code: reg_code,
        regulation_id: reg_id,
        groups_upserted: pack.groups.len(),
        rules_written,
    })
}

fn validate_pack_header(pack: &RegulationPack) -> Result<(), PackError> {
    require_non_empty(&pack.schema_version, "schema_version")?;
    require_non_empty(&pack.regulation.code, "regulation.code")?;
    require_non_empty(&pack.regulation.name_zh, "regulation.name_zh")?;
    require_non_empty(&pack.regulation.country_region, "regulation.country_region")?;
    require_non_empty(&pack.regulation.industry, "regulation.industry")?;
    require_non_empty(&pack.regulation.version, "regulation.version")?;
    Ok(())
}

fn require_non_empty(value: &str, field: &str) -> Result<(), PackError> {
    if value.trim().is_empty() {
        return Err(PackError::Validation(format!(
            "missing required non-empty field '{field}'"
        )));
    }
    Ok(())
}

fn normalize_opt(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn normalize_profile(raw: Option<&RegulationProfile>) -> Option<RegulationProfile> {
    let src = raw?;
    let normalized = RegulationProfile {
        authority: normalize_opt(&src.authority),
        status: normalize_opt(&src.status),
        effective_date: normalize_opt(&src.effective_date),
        source_ref: normalize_opt(&src.source_ref),
        applicable_scenarios: normalize_opt(&src.applicable_scenarios),
        controlled_objects: normalize_opt(&src.controlled_objects),
        core_requirements: normalize_opt(&src.core_requirements),
        exemption_rules: normalize_opt(&src.exemption_rules),
        calculation_method: normalize_opt(&src.calculation_method),
    };
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}
