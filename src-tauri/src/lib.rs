pub mod core;
pub mod domain;
pub mod infra;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::core::cas::{validate_cas_batch, CasBatchValidation, CasInputRow};
use crate::core::report::{
    evaluate_compliance_report_with_catalog, CasNameMetadata, ComplianceReport,
    ReportRegulationSpec, ReportRuleSpec,
};
use crate::domain::regulation_pack::import_regulation_pack_file;
use crate::domain::sync::{
    build_updater_endpoints, diff_manifest_against_local, download_pending_assets,
    fetch_remote_manifest, load_bundled_manifest, load_default_sources, load_sync_state,
    normalize_custom_base_url, reconcile_sync_state_with_bundled_manifest, save_sync_state,
    unix_timestamp_iso_like, verify_and_apply_downloaded_payload, RuleUpdateApplyResult,
    RuleUpdateCheckResult, SyncStatusSummary,
};
use crate::infra::db::catalog::{
    open_and_init_catalog, resolve_cas_metadata_combined, seed_catalog_from_tsv_if_empty,
    upsert_catalog_entry,
};
use crate::infra::db::open_and_init;
use crate::infra::db::repo::{
    list_regulation_facets, query_regulation_detail, query_regulation_summaries,
    RegulationDetailResult, RegulationFacets, RegulationSummaryRecord,
};

struct AppDbState {
    db_path: PathBuf,
    catalog_db_path: PathBuf,
    sync_state_path: PathBuf,
    runtime_mode: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegulationCatalogResponse {
    pub items: Vec<RegulationSummaryRecord>,
    pub facets: RegulationFacets,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppUpdateCheckResult {
    pub current_version: String,
    pub runtime_mode: String,
    pub available: bool,
    pub latest_version: Option<String>,
    pub notes: Option<String>,
    pub pub_date: Option<String>,
    pub offline_reason: Option<String>,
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

fn dir_and_file_writable(dir: &Path, existing_file: &Path) -> bool {
    let file_ok = std::fs::OpenOptions::new()
        .write(true)
        .open(existing_file)
        .is_ok();
    if !file_ok {
        return false;
    }
    let probe = dir.join(format!(".chemshield_probe_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn try_portable_db_candidate(
    candidate: PathBuf,
) -> Option<(PathBuf, PathBuf, PathBuf, String)> {
    if !candidate.is_file() {
        return None;
    }
    let dir = candidate.parent()?.to_path_buf();
    if !dir_and_file_writable(&dir, &candidate) {
        return None;
    }
    Some((
        candidate,
        dir.join("cas_catalog.db"),
        dir.join("sync_state.json"),
        "portable".to_owned(),
    ))
}

fn resolve_runtime_paths(
    app: &tauri::AppHandle,
) -> Result<(PathBuf, PathBuf, PathBuf, String), Box<dyn std::error::Error>> {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            if let Some(found) = try_portable_db_candidate(exe_dir.join("compliance.db")) {
                return Ok(found);
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        for candidate in [cwd.join("compliance.db"), cwd.join("output").join("compliance.db")] {
            if let Some(found) = try_portable_db_candidate(candidate) {
                return Ok(found);
            }
        }
        if let Some(parent) = cwd.parent() {
            if let Some(found) =
                try_portable_db_candidate(parent.join("output").join("compliance.db"))
            {
                return Ok(found);
            }
        }
    }

    let app_dir = app.path().app_local_data_dir()?;
    std::fs::create_dir_all(&app_dir)?;
    Ok((
        app_dir.join("compliance.db"),
        app_dir.join("cas_catalog.db"),
        app_dir.join("sync_state.json"),
        "installed".to_owned(),
    ))
}

fn push_schema_roots(app: &tauri::AppHandle, out: &mut Vec<PathBuf>) {
    if let Ok(res_dir) = app.path().resource_dir() {
        out.push(res_dir.join("schemas"));
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            out.push(exe_dir.join("schemas"));
            if let Some(parent) = exe_dir.parent() {
                out.push(parent.join("schemas"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.join("schemas"));
        if let Some(parent) = cwd.parent() {
            out.push(parent.join("schemas"));
        }
    }
}

fn find_regulation_pack_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut roots = Vec::new();
    push_schema_roots(app, &mut roots);
    roots
        .into_iter()
        .map(|root| root.join("regulations"))
        .find(|path| path.is_dir())
}

fn find_cas_catalog_tsv(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut roots = Vec::new();
    push_schema_roots(app, &mut roots);
    roots
        .into_iter()
        .map(|root| root.join("catalogs").join("iecsc_cas_catalog.tsv"))
        .find(|path| path.is_file())
}

fn seed_regulations_if_empty(
    app: &tauri::AppHandle,
    db_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = open_and_init(db_path)?;
    if !query_regulation_summaries(&conn, &[], &[], None)?.is_empty() {
        return Ok(());
    }

    if let Some(pack_dir) = find_regulation_pack_dir(app) {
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

fn seed_catalog_if_empty(
    app: &tauri::AppHandle,
    catalog_db_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = open_and_init_catalog(catalog_db_path)?;
    if let Some(tsv_path) = find_cas_catalog_tsv(app) {
        let _ = seed_catalog_from_tsv_if_empty(&mut conn, &tsv_path)?;
    }
    Ok(())
}

fn build_sync_status(app: &tauri::AppHandle, state: &AppDbState) -> Result<SyncStatusSummary, String> {
    let conn = open_and_init(&state.db_path).map_err(|err| err.to_string())?;
    let local_regs = query_regulation_summaries(&conn, &[], &[], None).map_err(|err| err.to_string())?;
    let mut sync_state = load_sync_state(&state.sync_state_path);
    if reconcile_sync_state_with_bundled_manifest(
        &conn,
        &mut sync_state,
        load_bundled_manifest().as_ref(),
    ) {
        let _ = save_sync_state(&state.sync_state_path, &sync_state);
    }

    let sources = load_default_sources();
    let updater_endpoints = build_updater_endpoints(sync_state.custom_source_base_url.as_deref(), &sources);
    let data_dir = state
        .db_path
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    Ok(SyncStatusSummary {
        app_version: app.package_info().version.to_string(),
        runtime_mode: state.runtime_mode.clone(),
        data_dir,
        last_checked_at: sync_state.last_checked_at,
        last_synced_at: sync_state.last_synced_at,
        auto_sync_rules: sync_state.auto_sync_rules,
        custom_source_base_url: sync_state.custom_source_base_url,
        default_sources: sources.manifest_base_urls,
        updater_endpoints,
        local_pack_count: local_regs.len(),
    })
}

#[tauri::command]
fn get_sync_status(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
) -> Result<SyncStatusSummary, String> {
    build_sync_status(&app, &state)
}

#[tauri::command]
fn save_sync_preferences(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
    auto_sync_rules: bool,
    custom_source_base_url: Option<String>,
) -> Result<SyncStatusSummary, String> {
    let normalized_url = normalize_custom_base_url(custom_source_base_url.as_deref());
    if let Some(url) = normalized_url.as_deref() {
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return Err("自定义更新源必须以 http:// 或 https:// 开头".to_owned());
        }
    }
    let mut sync_state = load_sync_state(&state.sync_state_path);
    sync_state.auto_sync_rules = auto_sync_rules;
    sync_state.custom_source_base_url = normalized_url;
    save_sync_state(&state.sync_state_path, &sync_state)?;
    build_sync_status(&app, &state)
}

#[tauri::command]
async fn check_rule_updates(
    state: tauri::State<'_, AppDbState>,
) -> Result<RuleUpdateCheckResult, String> {
    let db_path = state.db_path.clone();
    let sync_state_path = state.sync_state_path.clone();

    let mut sync_state = load_sync_state(&sync_state_path);
    if let Ok(conn) = open_and_init(&db_path) {
        if reconcile_sync_state_with_bundled_manifest(
            &conn,
            &mut sync_state,
            load_bundled_manifest().as_ref(),
        ) {
            let _ = save_sync_state(&sync_state_path, &sync_state);
        }
    }

    let sources = load_default_sources();
    let checked_at = unix_timestamp_iso_like();
    sync_state.last_checked_at = Some(checked_at.clone());
    let _ = save_sync_state(&sync_state_path, &sync_state);

    match fetch_remote_manifest(sync_state.custom_source_base_url.as_deref(), &sources).await {
        Ok((active_source, manifest)) => {
            let conn = open_and_init(&db_path).map_err(|err| err.to_string())?;
            let (pending_regulations, catalog_update_available) =
                diff_manifest_against_local(&conn, &sync_state, &manifest)?;
            let up_to_date = pending_regulations.is_empty() && !catalog_update_available;
            Ok(RuleUpdateCheckResult {
                reachable: true,
                active_source: Some(active_source),
                offline_reason: None,
                checked_at,
                up_to_date,
                pending_regulations,
                catalog_update_available,
                remote_manifest_generated_at: Some(manifest.generated_at),
            })
        }
        Err(reason) => Ok(RuleUpdateCheckResult {
            reachable: false,
            active_source: None,
            offline_reason: Some(reason),
            checked_at,
            up_to_date: true,
            pending_regulations: Vec::new(),
            catalog_update_available: false,
            remote_manifest_generated_at: None,
        }),
    }
}

#[tauri::command]
async fn apply_rule_updates(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
) -> Result<RuleUpdateApplyResult, String> {
    let db_path = state.db_path.clone();
    let catalog_db_path = state.catalog_db_path.clone();
    let sync_state_path = state.sync_state_path.clone();

    let mut sync_state = load_sync_state(&sync_state_path);
    {
        let conn = open_and_init(&db_path).map_err(|err| err.to_string())?;
        reconcile_sync_state_with_bundled_manifest(
            &conn,
            &mut sync_state,
            load_bundled_manifest().as_ref(),
        );
    }

    let sources = load_default_sources();
    let (active_source, manifest) =
        fetch_remote_manifest(sync_state.custom_source_base_url.as_deref(), &sources)
            .await
            .map_err(|err| format!("无法连接更新源: {err}"))?;

    let (pending, include_catalog) = {
        let conn = open_and_init(&db_path).map_err(|err| err.to_string())?;
        diff_manifest_against_local(&conn, &sync_state, &manifest)?
    };

    let pending_codes: Vec<String> = pending.into_iter().map(|p| p.code).collect();
    if pending_codes.is_empty() && !include_catalog {
        let now = unix_timestamp_iso_like();
        sync_state.last_checked_at = Some(now.clone());
        save_sync_state(&sync_state_path, &sync_state)?;
        let status = build_sync_status(&app, &state)?;
        return Ok(RuleUpdateApplyResult {
            applied_regulations: Vec::new(),
            catalog_rows_synced: 0,
            active_source,
            synced_at: now,
            status,
        });
    }

    let (winning_source, downloaded_packs, downloaded_catalog) = download_pending_assets(
        &active_source,
        sync_state.custom_source_base_url.as_deref(),
        &sources,
        &manifest,
        &pending_codes,
        include_catalog,
    )
    .await?;

    let mut compliance_conn = open_and_init(&db_path).map_err(|err| err.to_string())?;
    let mut catalog_conn = open_and_init_catalog(&catalog_db_path).map_err(|err| err.to_string())?;
    let (applied_regulations, catalog_rows_synced) = verify_and_apply_downloaded_payload(
        &mut compliance_conn,
        &mut catalog_conn,
        &mut sync_state,
        &manifest,
        &downloaded_packs,
        downloaded_catalog.as_deref(),
    )?;

    let synced_at = unix_timestamp_iso_like();
    sync_state.last_checked_at = Some(synced_at.clone());
    sync_state.last_synced_at = Some(synced_at.clone());
    save_sync_state(&sync_state_path, &sync_state)?;

    let status = build_sync_status(&app, &state)?;
    Ok(RuleUpdateApplyResult {
        applied_regulations,
        catalog_rows_synced,
        active_source: winning_source,
        synced_at,
        status,
    })
}

fn parse_updater_urls(
    sync_state_path: &Path,
) -> Result<Vec<tauri::Url>, String> {
    let sync_state = load_sync_state(sync_state_path);
    let sources = load_default_sources();
    let raw_urls = build_updater_endpoints(sync_state.custom_source_base_url.as_deref(), &sources);
    let mut parsed = Vec::new();
    for raw in raw_urls {
        if let Ok(url) = tauri::Url::parse(&raw) {
            parsed.push(url);
        }
    }
    if parsed.is_empty() {
        return Err("未配置有效的软件更新端点".to_owned());
    }
    Ok(parsed)
}

#[tauri::command]
async fn check_app_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
) -> Result<AppUpdateCheckResult, String> {
    let current_version = app.package_info().version.to_string();
    let urls = parse_updater_urls(&state.sync_state_path)?;
    let updater = match app.updater_builder().endpoints(urls) {
        Ok(builder) => match builder.build() {
            Ok(up) => up,
            Err(err) => {
                return Ok(AppUpdateCheckResult {
                    current_version,
                    runtime_mode: state.runtime_mode.clone(),
                    available: false,
                    latest_version: None,
                    notes: None,
                    pub_date: None,
                    offline_reason: Some(err.to_string()),
                });
            }
        },
        Err(err) => {
            return Ok(AppUpdateCheckResult {
                current_version,
                runtime_mode: state.runtime_mode.clone(),
                available: false,
                latest_version: None,
                notes: None,
                pub_date: None,
                offline_reason: Some(err.to_string()),
            });
        }
    };

    match updater.check().await {
        Ok(Some(update)) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: state.runtime_mode.clone(),
            available: true,
            latest_version: Some(update.version),
            notes: update.body,
            pub_date: update.date.map(|d| d.to_string()),
            offline_reason: None,
        }),
        Ok(None) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: state.runtime_mode.clone(),
            available: false,
            latest_version: None,
            notes: None,
            pub_date: None,
            offline_reason: None,
        }),
        Err(err) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: state.runtime_mode.clone(),
            available: false,
            latest_version: None,
            notes: None,
            pub_date: None,
            offline_reason: Some(err.to_string()),
        }),
    }
}

#[tauri::command]
async fn install_app_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
) -> Result<bool, String> {
    let urls = parse_updater_urls(&state.sync_state_path)?;
    let updater = app
        .updater_builder()
        .endpoints(urls)
        .map_err(|err| err.to_string())?
        .build()
        .map_err(|err| err.to_string())?;

    let Some(update) = updater.check().await.map_err(|err| err.to_string())? else {
        return Ok(false);
    };

    let app_handle = app.clone();
    let mut downloaded = 0u64;
    update
        .download_and_install(
            move |chunk_length, content_length| {
                downloaded += chunk_length as u64;
                let _ = app_handle.emit(
                    "app-update-progress",
                    serde_json::json!({
                        "downloaded": downloaded,
                        "total": content_length,
                    }),
                );
            },
            || {},
        )
        .await
        .map_err(|err| err.to_string())?;

    app.restart();
}

#[tauri::command]
fn validate_cas_inputs(rows: Vec<CasInputRow>) -> CasBatchValidation {
    validate_cas_batch(&rows)
}

#[tauri::command]
fn resolve_cas_names(
    state: tauri::State<'_, AppDbState>,
    cas_numbers: Vec<String>,
) -> Result<HashMap<String, CasNameMetadata>, String> {
    let compliance_conn = open_and_init(&state.db_path).map_err(|err| err.to_string())?;
    let catalog_conn = open_and_init_catalog(&state.catalog_db_path).ok();
    resolve_cas_metadata_combined(&compliance_conn, catalog_conn.as_ref(), &cas_numbers)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn save_cas_catalog_entry(
    state: tauri::State<'_, AppDbState>,
    cas_no: String,
    name_zh: Option<String>,
    name_en: Option<String>,
    #[allow(non_snake_case)]
    aliases_zh: Option<String>,
    source: String,
) -> Result<CasNameMetadata, String> {
    let catalog_conn =
        open_and_init_catalog(&state.catalog_db_path).map_err(|err| err.to_string())?;
    upsert_catalog_entry(
        &catalog_conn,
        &cas_no,
        name_zh.as_deref(),
        name_en.as_deref(),
        aliases_zh.as_deref(),
        &source,
    )
}

#[tauri::command]
fn generate_compliance_report(
    state: tauri::State<'_, AppDbState>,
    rows: Vec<CasInputRow>,
    regulation_ids: Vec<String>,
) -> Result<ComplianceReport, String> {
    let mut seen = HashSet::new();
    let ordered_ids: Vec<String> = regulation_ids
        .into_iter()
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty() && seen.insert(id.clone()))
        .collect();

    if ordered_ids.is_empty() {
        return Err("请至少选择 1 部比对法律法规".to_owned());
    }

    let conn = open_and_init(&state.db_path).map_err(|err| err.to_string())?;
    let mut specs = Vec::with_capacity(ordered_ids.len());

    for reg_id in ordered_ids {
        let detail = query_regulation_detail(&conn, &reg_id, None, None, None)
            .map_err(|err| err.to_string())?
            .ok_or_else(|| format!("未找到编号为 '{reg_id}' 的法律法规"))?;

        let group_kinds: std::collections::HashMap<String, String> = detail
            .groups
            .iter()
            .map(|g| (g.code.clone(), g.kind.clone()))
            .collect();

        specs.push(ReportRegulationSpec {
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
                        scope: r.scope,
                    }
                })
                .collect(),
        });
    }

    let cas_list: Vec<String> = rows.iter().map(|r| r.cas_no.clone()).collect();
    let catalog_conn = open_and_init_catalog(&state.catalog_db_path).ok();
    let catalog_map = resolve_cas_metadata_combined(&conn, catalog_conn.as_ref(), &cas_list)
        .map_err(|err| err.to_string())?;

    evaluate_compliance_report_with_catalog(&rows, &specs, &catalog_map)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let (db_path, catalog_db_path, sync_state_path, runtime_mode) =
                resolve_runtime_paths(app.handle())?;
            seed_regulations_if_empty(app.handle(), &db_path)?;
            seed_catalog_if_empty(app.handle(), &catalog_db_path)?;
            if let Ok(conn) = open_and_init(&db_path) {
                let mut sync_state = load_sync_state(&sync_state_path);
                if reconcile_sync_state_with_bundled_manifest(
                    &conn,
                    &mut sync_state,
                    load_bundled_manifest().as_ref(),
                ) {
                    let _ = save_sync_state(&sync_state_path, &sync_state);
                }
            }
            app.manage(AppDbState {
                db_path,
                catalog_db_path,
                sync_state_path,
                runtime_mode,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_regulations,
            get_regulation_detail,
            validate_cas_inputs,
            resolve_cas_names,
            save_cas_catalog_entry,
            generate_compliance_report,
            get_sync_status,
            save_sync_preferences,
            check_rule_updates,
            apply_rule_updates,
            check_app_update,
            install_app_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
