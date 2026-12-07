pub mod core;
pub mod domain;
pub mod infra;

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::Manager;

use crate::core::cas::{validate_cas_batch, CasBatchValidation, CasInputRow};
use crate::domain::regulation_pack::import_regulation_pack_file;
use crate::infra::db::open_and_init;
use crate::infra::db::repo::{
    list_regulation_facets, query_regulation_detail, query_regulation_summaries,
    RegulationDetailResult, RegulationFacets, RegulationSummaryRecord,
};

struct AppDbState {
    db_path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegulationCatalogResponse {
    pub items: Vec<RegulationSummaryRecord>,
    pub facets: RegulationFacets,
}

#[tauri::command]
fn list_regulations(
    state: tauri::State<'_, AppDbState>,
    country: Option<String>,
    industry: Option<String>,
    keyword: Option<String>,
) -> Result<RegulationCatalogResponse, String> {
    let conn = open_and_init(&state.db_path).map_err(|err| err.to_string())?;
    let country_tokens = parse_optional_tokens(country.as_deref());
    let industry_tokens = parse_optional_tokens(industry.as_deref());
    let country_refs: Vec<&str> = country_tokens.iter().map(String::as_str).collect();
    let industry_refs: Vec<&str> = industry_tokens.iter().map(String::as_str).collect();

    let items = query_regulation_summaries(
        &conn,
        &country_refs,
        &industry_refs,
        keyword.as_deref(),
    )
    .map_err(|err| err.to_string())?;
    let facets = list_regulation_facets(&conn).map_err(|err| err.to_string())?;

    Ok(RegulationCatalogResponse { items, facets })
}

#[tauri::command]
fn get_regulation_detail(
    state: tauri::State<'_, AppDbState>,
    regulation_id: String,
    group_code: Option<String>,
    rule_mode: Option<String>,
    keyword: Option<String>,
) -> Result<RegulationDetailResult, String> {
    let conn = open_and_init(&state.db_path).map_err(|err| err.to_string())?;
    query_regulation_detail(
        &conn,
        regulation_id.trim(),
        group_code.as_deref(),
        rule_mode.as_deref(),
        keyword.as_deref(),
    )
    .map_err(|err| err.to_string())?
    .ok_or_else(|| format!("regulation '{regulation_id}' not found"))
}

fn parse_optional_tokens(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn resolve_db_path(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let sibling_db = exe_dir.join("compliance.db");
            if sibling_db.exists() {
                return Ok(sibling_db);
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        for candidate in [cwd.join("compliance.db"), cwd.join("output").join("compliance.db")] {
            if candidate.exists() {
                return Ok(candidate);
            }
        }
        if let Some(parent) = cwd.parent() {
            let parent_output_db = parent.join("output").join("compliance.db");
            if parent_output_db.exists() {
                return Ok(parent_output_db);
            }
        }
    }

    let app_dir = app.path().app_local_data_dir()?;
    Ok(app_dir.join("compliance.db"))
}

fn seed_regulations_if_empty(db_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = open_and_init(db_path)?;
    if !query_regulation_summaries(&conn, &[], &[], None)?.is_empty() {
        return Ok(());
    }

    if let Some(pack_dir) = find_regulation_pack_dir() {
        let mut json_paths: Vec<PathBuf> = std::fs::read_dir(pack_dir)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
            .collect();
        json_paths.sort();

        for path in json_paths {
            let _ = import_regulation_pack_file(&mut conn, &path)?;
        }
    }
    Ok(())
}

fn find_regulation_pack_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(exe_dir.join("schemas").join("regulations"));
            if let Some(parent) = exe_dir.parent() {
                candidates.push(parent.join("schemas").join("regulations"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("schemas").join("regulations"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("schemas").join("regulations"));
        }
    }
    candidates.into_iter().find(|path| path.is_dir())
}

#[tauri::command]
fn validate_cas_inputs(rows: Vec<CasInputRow>) -> CasBatchValidation {
    validate_cas_batch(&rows)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = resolve_db_path(app.handle())?;
            seed_regulations_if_empty(&db_path)?;
            app.manage(AppDbState { db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_regulations,
            get_regulation_detail,
            validate_cas_inputs
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
