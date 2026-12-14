pub mod core;
pub mod domain;
pub mod infra;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

use serde::Serialize;
use tauri::{Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::core::cas::{
    normalize_cas, validate_cas_batch_with_tokens, CasBatchValidation, CasInputRow,
};
use crate::domain::undisclosed_tokens::get_undisclosed_cas_tokens;
use crate::core::report::{CasNameMetadata, ComplianceReport, ScenarioProfile};
use crate::domain::file_bridge::{
    export_html_to_pdf_file, read_local_files_for_cas_parse, write_binary_export_file,
    ReadDroppedFilesResult,
};
use crate::domain::enterprise_docs::{
    delete_enterprise_doc, get_enterprise_doc, import_enterprise_doc_file, list_enterprise_docs,
    read_enterprise_doc_attachment_base64, resolve_enterprise_doc_attachment_path,
    save_enterprise_doc, update_enterprise_doc_attachment_base64, EnterpriseDocAttachmentPayload,
    EnterpriseDocListResponse, EnterpriseDocRecord, ImportEnterpriseDocFileInput,
    SaveEnterpriseDocInput, UpdateEnterpriseDocAttachmentInput,
};
use crate::domain::project_service::{
    archive_compliance_evaluation_with_options, clear_all_user_project_records,
    compare_evaluation_history, create_project, get_evaluation_history_detail,
    get_project_records_detail, list_project_overviews, list_workspace_state,
    load_user_preferences, register_user_workspace, remove_evaluation_history, remove_project,
    remove_user_workspace, resolve_active_workspace_paths, resolve_workspace_by_id,
    save_user_preferences, set_active_workspace_id, update_project, ClearProjectsResult,
    EvaluationHistoryDetail, EvaluationHistoryItem, ProjectRecordsDetail, SnapshotDiffResult,
    WorkspaceStateSummary,
};
use crate::domain::bootstrap::{
    collect_schema_roots, ensure_general_databases_seeded, seed_catalog_if_empty_from_roots,
    seed_regulations_if_empty_from_roots,
};
use crate::domain::web_server::{
    resolve_web_dist_dir, WebServerController, WebServerPaths, WebServerStatus,
};
use crate::domain::report_service::{
    execute_compliance_check_with_scenario, list_available_regulations_with_facets,
    RegulationSelection,
};
use crate::domain::sync::{
    build_download_candidates, build_streaming_http_client, build_updater_endpoints,
    diff_manifest_against_local, download_pending_assets, fetch_remote_manifest,
    load_bundled_manifest, load_default_sources, load_sync_state, normalize_custom_base_url,
    reconcile_sync_state_with_bundled_manifest, save_sync_state, unix_timestamp_iso_like,
    verify_and_apply_downloaded_payload, RuleUpdateApplyResult, RuleUpdateCheckResult,
    SyncStatusSummary,
};
use crate::infra::db::catalog::{
    batch_search_cas_catalog_by_names, enrich_hits_with_controlled_counts, list_missing_cas_names,
    open_and_init_catalog, record_missing_cas_names, resolve_cas_metadata_combined,
    search_cas_catalog_by_name, upsert_catalog_entry, BatchCasNameSearchItem, CasNameSearchHit,
    MissingCasNameRecord,
};
use crate::infra::db::open_and_init;
use crate::infra::db::repo::{
    get_regulation_source_docs_by_code, query_regulation_detail, query_regulation_summaries,
    search_regulation_source_docs, ProjectRecord, ProjectSummaryRecord, RegulationDetailResult,
    RegulationFacets, RegulationSourceDoc, RegulationSummaryRecord, SourceDocSearchHit,
};

#[derive(Clone)]
struct ActivePaths {
    workspace_id: String,
    workspace_label: String,
    base_data_dir: PathBuf,
    data_dir: PathBuf,
    db_path: PathBuf,
    catalog_db_path: PathBuf,
    sync_state_path: PathBuf,
    prefs_path: PathBuf,
    runtime_mode: String,
}

struct AppDbState {
    active: RwLock<ActivePaths>,
}

struct WebServerState {
    controller: Mutex<WebServerController>,
}

fn active_paths(state: &AppDbState) -> Result<ActivePaths, String> {
    state
        .active
        .read()
        .map(|guard| guard.clone())
        .map_err(|_| "本地数据路径状态读取失败".to_owned())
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
    pub download_url: Option<String>,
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
    let paths = active_paths(&state)?;
    let country_tokens = parse_optional_tokens(country.as_deref());
    let industry_tokens = parse_optional_tokens(industry.as_deref());
    let country_refs: Vec<&str> = country_tokens.iter().map(String::as_str).collect();
    let industry_refs: Vec<&str> = industry_tokens.iter().map(String::as_str).collect();

    let (items, facets) = list_available_regulations_with_facets(
        &paths.db_path,
        &country_refs,
        &industry_refs,
        keyword.as_deref(),
    )?;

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
    let paths = active_paths(&state)?;
    let conn = open_and_init(&paths.db_path).map_err(|err| err.to_string())?;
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

fn detect_install_runtime_mode() -> String {
    #[cfg(debug_assertions)]
    {
        "portable".to_owned()
    }
    #[cfg(not(debug_assertions))]
    {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if exe_dir.join("uninstall.exe").is_file() {
                    return "installed".to_owned();
                }
            }
        }
        "portable".to_owned()
    }
}

fn resolve_base_data_dir(
    app: &tauri::AppHandle,
) -> Result<(PathBuf, String), Box<dyn std::error::Error>> {
    let runtime_mode = detect_install_runtime_mode();
    if let Some(custom_dir) = std::env::var_os("CHEMSHIELD_DATA_DIR") {
        let dir = PathBuf::from(custom_dir);
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(&dir)?;
            return Ok((dir, runtime_mode));
        }
    }

    #[cfg(debug_assertions)]
    if let Ok(cwd) = std::env::current_dir() {
        for candidate in [cwd.join("compliance.db"), cwd.join("output").join("compliance.db")] {
            if candidate.is_file() {
                if let Some(dir) = candidate.parent() {
                    return Ok((dir.to_path_buf(), runtime_mode.clone()));
                }
            }
        }
        if let Some(parent) = cwd.parent() {
            let dev_candidate = parent.join("output").join("compliance.db");
            if dev_candidate.is_file() {
                if let Some(dir) = dev_candidate.parent() {
                    return Ok((dir.to_path_buf(), runtime_mode.clone()));
                }
            }
        }
    }

    let app_dir = app.path().app_local_data_dir()?;
    std::fs::create_dir_all(&app_dir)?;
    Ok((app_dir, runtime_mode))
}

fn initialize_workspace_paths(
    app: &tauri::AppHandle,
    base_data_dir: PathBuf,
    workspace_id: String,
    workspace_label: String,
    data_dir: PathBuf,
    runtime_mode: String,
) -> Result<ActivePaths, String> {
    std::fs::create_dir_all(&data_dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    let db_path = data_dir.join("compliance.db");
    let catalog_db_path = data_dir.join("cas_catalog.db");
    let sync_state_path = data_dir.join("sync_state.json");
    let prefs_path = data_dir.join("user_preferences.json");

    seed_regulations_if_empty(app, &db_path).map_err(|e| e.to_string())?;
    seed_catalog_if_empty(app, &catalog_db_path).map_err(|e| e.to_string())?;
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

    Ok(ActivePaths {
        workspace_id,
        workspace_label,
        base_data_dir,
        data_dir,
        db_path,
        catalog_db_path,
        sync_state_path,
        prefs_path,
        runtime_mode,
    })
}

fn desktop_schema_roots(app: &tauri::AppHandle) -> Vec<PathBuf> {
    let mut extra = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        extra.push(res_dir.join("schemas"));
    }
    collect_schema_roots(&extra)
}

fn seed_regulations_if_empty(
    app: &tauri::AppHandle,
    db_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let roots = desktop_schema_roots(app);
    seed_regulations_if_empty_from_roots(db_path, &roots)
        .map(|_| ())
        .map_err(|e| e.into())
}

fn seed_catalog_if_empty(
    app: &tauri::AppHandle,
    catalog_db_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let roots = desktop_schema_roots(app);
    seed_catalog_if_empty_from_roots(catalog_db_path, &roots)
        .map(|_| ())
        .map_err(|e| e.into())
}

fn build_sync_status(app: &tauri::AppHandle, paths: &ActivePaths) -> Result<SyncStatusSummary, String> {
    let conn = open_and_init(&paths.db_path).map_err(|err| err.to_string())?;
    let local_regs = query_regulation_summaries(&conn, &[], &[], None).map_err(|err| err.to_string())?;
    let mut sync_state = load_sync_state(&paths.sync_state_path);
    if reconcile_sync_state_with_bundled_manifest(
        &conn,
        &mut sync_state,
        load_bundled_manifest().as_ref(),
    ) {
        let _ = save_sync_state(&paths.sync_state_path, &sync_state);
    }

    let sources = load_default_sources();
    let updater_endpoints = build_updater_endpoints(sync_state.custom_source_base_url.as_deref(), &sources);
    let data_dir = paths.data_dir.to_string_lossy().into_owned();

    Ok(SyncStatusSummary {
        app_version: app.package_info().version.to_string(),
        runtime_mode: paths.runtime_mode.clone(),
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
    let paths = active_paths(&state)?;
    build_sync_status(&app, &paths)
}

#[tauri::command]
fn save_sync_preferences(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
    auto_sync_rules: bool,
    custom_source_base_url: Option<String>,
) -> Result<SyncStatusSummary, String> {
    let paths = active_paths(&state)?;
    let normalized_url = normalize_custom_base_url(custom_source_base_url.as_deref());
    if let Some(url) = normalized_url.as_deref() {
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return Err("自定义更新源必须以 http:// 或 https:// 开头".to_owned());
        }
    }
    let mut sync_state = load_sync_state(&paths.sync_state_path);
    sync_state.auto_sync_rules = auto_sync_rules;
    sync_state.custom_source_base_url = normalized_url;
    save_sync_state(&paths.sync_state_path, &sync_state)?;
    build_sync_status(&app, &paths)
}

#[tauri::command]
async fn check_rule_updates(
    state: tauri::State<'_, AppDbState>,
) -> Result<RuleUpdateCheckResult, String> {
    let paths = active_paths(&state)?;
    let db_path = paths.db_path;
    let sync_state_path = paths.sync_state_path;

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
    let paths = active_paths(&state)?;
    let db_path = paths.db_path.clone();
    let catalog_db_path = paths.catalog_db_path.clone();
    let sync_state_path = paths.sync_state_path.clone();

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
        let status = build_sync_status(&app, &paths)?;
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

    let status = build_sync_status(&app, &paths)?;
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

async fn download_installer_bytes_with_fallback(
    app: &tauri::AppHandle,
    urls: &[String],
) -> Result<Vec<u8>, String> {
    let client = build_streaming_http_client(180)?;
    let mut errors = Vec::new();

    for url in urls {
        match client.get(url).send().await {
            Ok(mut resp) if resp.status().is_success() => {
                let total = resp.content_length();
                let mut downloaded: u64 = 0;
                let mut bytes = Vec::with_capacity(total.unwrap_or(16 * 1024 * 1024) as usize);
                let mut read_err = None;

                loop {
                    match resp.chunk().await {
                        Ok(Some(chunk)) => {
                            downloaded += chunk.len() as u64;
                            bytes.extend_from_slice(&chunk);
                            let _ = app.emit(
                                "app-update-progress",
                                serde_json::json!({
                                    "downloaded": downloaded,
                                    "total": total,
                                }),
                            );
                        }
                        Ok(None) => break,
                        Err(err) => {
                            read_err = Some(err.to_string());
                            break;
                        }
                    }
                }

                if let Some(err) = read_err {
                    errors.push(format!("{url}: 下载中断 ({err})"));
                } else {
                    return Ok(bytes);
                }
            }
            Ok(resp) => errors.push(format!("{url}: HTTP {}", resp.status())),
            Err(err) => errors.push(format!("{url}: {err}")),
        }
    }

    Err(format!("下载更新包失败: {}", errors.join("；")))
}

#[tauri::command]
async fn check_app_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
) -> Result<AppUpdateCheckResult, String> {
    let paths = active_paths(&state)?;
    let current_version = app.package_info().version.to_string();
    let urls = parse_updater_urls(&paths.sync_state_path)?;
    let updater = match app
        .updater_builder()
        .endpoints(urls)
        .and_then(|builder| builder.timeout(std::time::Duration::from_secs(10)).build())
    {
        Ok(up) => up,
        Err(err) => {
            return Ok(AppUpdateCheckResult {
                current_version,
                runtime_mode: paths.runtime_mode.clone(),
                available: false,
                latest_version: None,
                download_url: None,
                notes: None,
                pub_date: None,
                offline_reason: Some(err.to_string()),
            });
        }
    };

    match updater.check().await {
        Ok(Some(update)) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: paths.runtime_mode,
            available: true,
            latest_version: Some(update.version),
            download_url: Some(update.download_url.to_string()),
            notes: update.body,
            pub_date: update.date.map(|d| d.to_string()),
            offline_reason: None,
        }),
        Ok(None) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: paths.runtime_mode,
            available: false,
            latest_version: None,
            download_url: None,
            notes: None,
            pub_date: None,
            offline_reason: None,
        }),
        Err(err) => Ok(AppUpdateCheckResult {
            current_version,
            runtime_mode: paths.runtime_mode,
            available: false,
            latest_version: None,
            download_url: None,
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
    let paths = active_paths(&state)?;
    let urls = parse_updater_urls(&paths.sync_state_path)?;
    let updater = app
        .updater_builder()
        .endpoints(urls)
        .map_err(|err| err.to_string())?
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|err| err.to_string())?;

    let Some(update) = updater.check().await.map_err(|err| err.to_string())? else {
        return Ok(false);
    };

    let sync_state = load_sync_state(&paths.sync_state_path);
    let sources = load_default_sources();
    let download_urls = build_download_candidates(
        update.download_url.as_str(),
        sync_state.custom_source_base_url.as_deref(),
        &sources,
    );
    let bytes = download_installer_bytes_with_fallback(&app, &download_urls).await?;
    update
        .install(&bytes)
        .map_err(|err| format!("安装更新包失败（签名校验或执行错误）: {err}"))?;

    app.restart();
}

#[tauri::command]
fn validate_cas_inputs(rows: Vec<CasInputRow>) -> CasBatchValidation {
    validate_cas_batch_with_tokens(&rows, get_undisclosed_cas_tokens())
}

#[tauri::command]
fn resolve_cas_names(
    state: tauri::State<'_, AppDbState>,
    cas_numbers: Vec<String>,
) -> Result<HashMap<String, CasNameMetadata>, String> {
    let paths = active_paths(&state)?;
    let compliance_conn = open_and_init(&paths.db_path).map_err(|err| err.to_string())?;
    let catalog_conn = open_and_init_catalog(&paths.catalog_db_path).ok();
    let resolved =
        resolve_cas_metadata_combined(&compliance_conn, catalog_conn.as_ref(), &cas_numbers)
            .map_err(|err| err.to_string())?;

    // Silently record valid CAS numbers missing a Chinese name into the system ledger.
    if let Some(ref cat_conn) = catalog_conn {
        let missing: Vec<(String, Option<String>)> = cas_numbers
            .iter()
            .filter_map(|raw| normalize_cas(raw).ok())
            .filter(|canon| {
                resolved
                    .get(canon)
                    .and_then(|m| m.name_zh.as_deref())
                    .map(|s| s.trim().is_empty())
                    .unwrap_or(true)
            })
            .map(|canon| (canon, None))
            .collect();
        if !missing.is_empty() {
            let _ = record_missing_cas_names(cat_conn, &missing, "INPUT_LOOKUP");
        }
    }

    Ok(resolved)
}

#[tauri::command]
fn list_missing_cas_names_cmd(
    state: tauri::State<'_, AppDbState>,
    status: Option<String>,
) -> Result<Vec<MissingCasNameRecord>, String> {
    let paths = active_paths(&state)?;
    let catalog_conn =
        open_and_init_catalog(&paths.catalog_db_path).map_err(|err| err.to_string())?;
    list_missing_cas_names(&catalog_conn, status.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn search_cas_by_name_cmd(
    state: tauri::State<'_, AppDbState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<CasNameSearchHit>, String> {
    let paths = active_paths(&state)?;
    let catalog_conn =
        open_and_init_catalog(&paths.catalog_db_path).map_err(|err| err.to_string())?;
    let compliance_conn = open_and_init(&paths.db_path).ok();
    search_cas_catalog_by_name(&catalog_conn, compliance_conn.as_ref(), &query, limit.unwrap_or(25))
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn batch_search_cas_by_names_cmd(
    state: tauri::State<'_, AppDbState>,
    queries: Vec<String>,
    per_query_limit: Option<usize>,
) -> Result<Vec<BatchCasNameSearchItem>, String> {
    let paths = active_paths(&state)?;
    let catalog_conn =
        open_and_init_catalog(&paths.catalog_db_path).map_err(|err| err.to_string())?;
    let compliance_conn = open_and_init(&paths.db_path).ok();
    batch_search_cas_catalog_by_names(
        &catalog_conn,
        compliance_conn.as_ref(),
        &queries,
        per_query_limit.unwrap_or(6),
    )
    .map_err(|err| err.to_string())
}

fn percent_encode_uri(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[tauri::command]
async fn lookup_cas_online_by_name_cmd(
    state: tauri::State<'_, AppDbState>,
    query: String,
) -> Result<Vec<CasNameSearchHit>, String> {
    let q = query.trim().to_owned();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let db_path = active_paths(&state)?.db_path;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("ChemShield/1.0")
        .build()
        .map_err(|e| format!("初始化网络客户端失败: {e}"))?;

    let mut hits: Vec<CasNameSearchHit> = Vec::new();
    let mut seen_cas = std::collections::HashSet::<String>::new();

    // Source 1: PubChem PUG-REST (authoritative NIH database, no API key required)
    let encoded = percent_encode_uri(&q);
    let pubchem_url = format!(
        "https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/{encoded}/synonyms/JSON"
    );
    if let Ok(resp) = client.get(&pubchem_url).send().await {
        if resp.status().is_success() {
            if let Ok(body) = resp.text().await {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(infos) = val
                    .get("InformationList")
                    .and_then(|v| v.get("Information"))
                    .and_then(|v| v.as_array())
                {
                    for info in infos.iter().take(5) {
                        if let Some(syns) = info.get("Synonym").and_then(|v| v.as_array()) {
                            let mut found_cas: Option<String> = None;
                            let mut en_name: Option<String> = None;
                            for syn in syns {
                                let Some(s) = syn.as_str().map(str::trim) else {
                                    continue;
                                };
                                if found_cas.is_none() {
                                    if let Ok(canon) = normalize_cas(s) {
                                        found_cas = Some(canon);
                                        continue;
                                    }
                                }
                                if en_name.is_none() && !s.is_empty() && s.len() <= 80 && !s.starts_with("SCHEMBL") && !s.starts_with("DTXSID") {
                                    en_name = Some(s.to_owned());
                                }
                            }
                            if let Some(cas) = found_cas {
                                if seen_cas.insert(cas.clone()) {
                                    hits.push(CasNameSearchHit {
                                        cas_no: cas,
                                        name_zh: q.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)).then(|| q.clone()),
                                        name_en: en_name.or_else(|| Some(q.clone())),
                                        aliases_zh: None,
                                        source: "PUBCHEM".to_owned(),
                                        controlled_reg_count: 0,
                                        controlled_reg_names: Vec::new(),
                                    });
                                }
                            }
                        }
                    }
                }
                }
            }
        }
    }

    // Source 2: Wikidata chemical entity search -> P231 (CAS Registry Number)
    let wd_lang = if q.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)) {
        "zh"
    } else {
        "en"
    };
    let wd_search_url = format!(
        "https://www.wikidata.org/w/api.php?action=wbsearchentities&search={encoded}&language={wd_lang}&format=json&limit=5"
    );
    if let Ok(resp) = client.get(&wd_search_url).send().await {
        if resp.status().is_success() {
            if let Ok(body) = resp.text().await {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) {
                let ids: Vec<String> = val
                    .get("search")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|it| it.get("id").and_then(|s| s.as_str()).map(ToOwned::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                if !ids.is_empty() {
                    let ids_param = ids.join("|");
                    let ent_url = format!(
                        "https://www.wikidata.org/w/api.php?action=wbgetentities&ids={ids_param}&props=labels|claims&languages=zh|en&format=json"
                    );
                    if let Ok(ent_resp) = client.get(&ent_url).send().await {
                        if let Ok(ent_body) = ent_resp.text().await {
                            if let Ok(ent_val) = serde_json::from_str::<serde_json::Value>(&ent_body) {
                            if let Some(entities) = ent_val.get("entities").and_then(|v| v.as_object()) {
                                for ent in entities.values() {
                                    let cas_opt = ent
                                        .pointer("/claims/P231/0/mainsnak/datavalue/value")
                                        .and_then(|v| v.as_str())
                                        .and_then(|raw| normalize_cas(raw).ok());
                                    if let Some(cas) = cas_opt {
                                        if seen_cas.insert(cas.clone()) {
                                            let zh = ent
                                                .pointer("/labels/zh/value")
                                                .and_then(|v| v.as_str())
                                                .map(ToOwned::to_owned);
                                            let en = ent
                                                .pointer("/labels/en/value")
                                                .and_then(|v| v.as_str())
                                                .map(ToOwned::to_owned);
                                            hits.push(CasNameSearchHit {
                                                cas_no: cas,
                                                name_zh: zh,
                                                name_en: en,
                                                aliases_zh: None,
                                                source: "WIKIDATA".to_owned(),
                                                controlled_reg_count: 0,
                                                controlled_reg_names: Vec::new(),
                                            });
                                        }
                                    }
                                }
                            }
                            }
                        }
                    }
                }
                }
            }
        }
    }

    if !hits.is_empty() {
        if let Ok(comp_conn) = open_and_init(&db_path) {
            let _ = enrich_hits_with_controlled_counts(&comp_conn, &mut hits);
        }
    }

    Ok(hits)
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
    let paths = active_paths(&state)?;
    let catalog_conn =
        open_and_init_catalog(&paths.catalog_db_path).map_err(|err| err.to_string())?;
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
    scenario_profile: Option<ScenarioProfile>,
) -> Result<ComplianceReport, String> {
    let paths = active_paths(&state)?;
    let report = execute_compliance_check_with_scenario(
        &paths.db_path,
        Some(&paths.catalog_db_path),
        &rows,
        RegulationSelection::Refs(regulation_ids),
        scenario_profile.as_ref(),
    )?;

    // Silently record valid CAS numbers lacking a Chinese name with material_note hints only.
    if let Ok(cat_conn) = open_and_init_catalog(&paths.catalog_db_path) {
        let missing_hints: Vec<(String, Option<String>)> = rows
            .iter()
            .filter_map(|r| {
                let canon = normalize_cas(&r.cas_no).ok()?;
                Some((canon, r.material_note.clone()))
            })
            .collect();
        if !missing_hints.is_empty() {
            let _ = record_missing_cas_names(&cat_conn, &missing_hints, "COMPLIANCE_CHECK");
        }
    }

    Ok(report)
}

#[tauri::command]
fn list_project_records(
    state: tauri::State<'_, AppDbState>,
    keyword: Option<String>,
) -> Result<Vec<ProjectSummaryRecord>, String> {
    let paths = active_paths(&state)?;
    list_project_overviews(&paths.db_path, keyword.as_deref())
}

#[tauri::command]
fn create_project_record(
    state: tauri::State<'_, AppDbState>,
    name: String,
    customer_name: Option<String>,
) -> Result<ProjectRecord, String> {
    let paths = active_paths(&state)?;
    create_project(&paths.db_path, &name, customer_name.as_deref())
}

#[tauri::command]
fn update_project_record(
    state: tauri::State<'_, AppDbState>,
    project_id: String,
    name: String,
    customer_name: Option<String>,
) -> Result<ProjectRecord, String> {
    let paths = active_paths(&state)?;
    update_project(&paths.db_path, &project_id, &name, customer_name.as_deref())
}

#[tauri::command]
fn delete_project_record(
    state: tauri::State<'_, AppDbState>,
    project_id: String,
) -> Result<(), String> {
    let paths = active_paths(&state)?;
    remove_project(&paths.db_path, &project_id)
}

#[tauri::command]
fn get_project_detail_records(
    state: tauri::State<'_, AppDbState>,
    project_id: String,
) -> Result<ProjectRecordsDetail, String> {
    let paths = active_paths(&state)?;
    get_project_records_detail(&paths.db_path, &project_id)
}

#[tauri::command]
fn archive_project_evaluation(
    state: tauri::State<'_, AppDbState>,
    project_id: String,
    model_code: String,
    report: ComplianceReport,
    raw_rows: Option<Vec<CasInputRow>>,
) -> Result<EvaluationHistoryItem, String> {
    let paths = active_paths(&state)?;
    archive_compliance_evaluation_with_options(
        &paths.db_path,
        Some(&paths.prefs_path),
        &project_id,
        &model_code,
        raw_rows.as_deref(),
        &report,
    )
}

#[tauri::command]
fn get_project_evaluation_detail(
    state: tauri::State<'_, AppDbState>,
    evaluation_id: String,
) -> Result<EvaluationHistoryDetail, String> {
    let paths = active_paths(&state)?;
    get_evaluation_history_detail(&paths.db_path, &evaluation_id)
}

#[tauri::command]
fn delete_project_evaluation(
    state: tauri::State<'_, AppDbState>,
    evaluation_id: String,
) -> Result<(), String> {
    let paths = active_paths(&state)?;
    remove_evaluation_history(&paths.db_path, &evaluation_id)
}

#[tauri::command]
fn compare_project_evaluations(
    state: tauri::State<'_, AppDbState>,
    older_id: String,
    newer_id: String,
) -> Result<SnapshotDiffResult, String> {
    let paths = active_paths(&state)?;
    compare_evaluation_history(&paths.db_path, &older_id, &newer_id)
}

#[tauri::command]
fn clear_all_project_records_cmd(
    state: tauri::State<'_, AppDbState>,
) -> Result<ClearProjectsResult, String> {
    let paths = active_paths(&state)?;
    clear_all_user_project_records(&paths.db_path)
}

fn summarize_paths(paths: &ActivePaths) -> WorkspaceStateSummary {
    list_workspace_state(
        &paths.base_data_dir,
        &paths.workspace_id,
        &paths.workspace_label,
        &paths.data_dir,
        &paths.prefs_path,
        &paths.runtime_mode,
    )
}

#[tauri::command]
fn get_user_storage_status(
    state: tauri::State<'_, AppDbState>,
) -> Result<WorkspaceStateSummary, String> {
    let paths = active_paths(&state)?;
    Ok(summarize_paths(&paths))
}

#[tauri::command]
fn set_archive_enabled(
    state: tauri::State<'_, AppDbState>,
    enabled: bool,
) -> Result<WorkspaceStateSummary, String> {
    let paths = active_paths(&state)?;
    let mut prefs = load_user_preferences(&paths.prefs_path);
    prefs.archive_enabled = enabled;
    save_user_preferences(&paths.prefs_path, &prefs)?;
    Ok(summarize_paths(&paths))
}

#[tauri::command]
fn create_user_workspace(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
    label: String,
) -> Result<WorkspaceStateSummary, String> {
    let cur = active_paths(&state)?;
    let (id, clean_label, dir) = register_user_workspace(&cur.base_data_dir, &label)?;
    let next = initialize_workspace_paths(
        &app,
        cur.base_data_dir,
        id,
        clean_label,
        dir,
        cur.runtime_mode,
    )?;
    let summary = summarize_paths(&next);
    let mut guard = state
        .active
        .write()
        .map_err(|_| "更新当前工作区状态失败".to_owned())?;
    *guard = next;
    Ok(summary)
}

#[tauri::command]
fn switch_user_workspace(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
    workspace_id: String,
) -> Result<WorkspaceStateSummary, String> {
    let cur = active_paths(&state)?;
    let (id, label, dir) = resolve_workspace_by_id(&cur.base_data_dir, &workspace_id)?;
    set_active_workspace_id(&cur.base_data_dir, &id)?;
    let next = initialize_workspace_paths(
        &app,
        cur.base_data_dir,
        id,
        label,
        dir,
        cur.runtime_mode,
    )?;
    let summary = summarize_paths(&next);
    let mut guard = state
        .active
        .write()
        .map_err(|_| "更新当前工作区状态失败".to_owned())?;
    *guard = next;
    Ok(summary)
}

#[tauri::command]
fn delete_user_workspace(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppDbState>,
    workspace_id: String,
) -> Result<WorkspaceStateSummary, String> {
    let cur = active_paths(&state)?;
    let switched_default = remove_user_workspace(&cur.base_data_dir, &workspace_id)?;
    if switched_default || cur.workspace_id == workspace_id.trim() {
        let (id, label, dir) = resolve_active_workspace_paths(&cur.base_data_dir);
        let next = initialize_workspace_paths(
            &app,
            cur.base_data_dir,
            id,
            label,
            dir,
            cur.runtime_mode,
        )?;
        let summary = summarize_paths(&next);
        let mut guard = state
            .active
            .write()
            .map_err(|_| "更新当前工作区状态失败".to_owned())?;
        *guard = next;
        Ok(summary)
    } else {
        Ok(summarize_paths(&cur))
    }
}

#[tauri::command]
fn get_regulation_source_docs(
    state: tauri::State<'_, AppDbState>,
    regulation_code: String,
) -> Result<Vec<RegulationSourceDoc>, String> {
    let paths = active_paths(&state)?;
    let conn = open_and_init(&paths.db_path).map_err(|err| err.to_string())?;
    get_regulation_source_docs_by_code(&conn, &regulation_code).map_err(|err| err.to_string())
}

#[tauri::command]
fn search_regulation_source_docs_cmd(
    state: tauri::State<'_, AppDbState>,
    query: String,
    regulation_code: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<SourceDocSearchHit>, String> {
    let paths = active_paths(&state)?;
    let conn = open_and_init(&paths.db_path).map_err(|err| err.to_string())?;
    let capped = limit.unwrap_or(10).clamp(1, 50);
    search_regulation_source_docs(&conn, &query, regulation_code.as_deref(), capped)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn list_enterprise_docs_cmd(
    state: tauri::State<'_, AppDbState>,
    category: Option<String>,
    keyword: Option<String>,
) -> Result<EnterpriseDocListResponse, String> {
    let paths = active_paths(&state)?;
    list_enterprise_docs(&paths.data_dir, category.as_deref(), keyword.as_deref())
}

#[tauri::command]
fn get_enterprise_doc_cmd(
    state: tauri::State<'_, AppDbState>,
    doc_id: String,
) -> Result<Option<EnterpriseDocRecord>, String> {
    let paths = active_paths(&state)?;
    get_enterprise_doc(&paths.data_dir, &doc_id)
}

#[tauri::command]
fn save_enterprise_doc_cmd(
    state: tauri::State<'_, AppDbState>,
    input: SaveEnterpriseDocInput,
) -> Result<EnterpriseDocRecord, String> {
    let paths = active_paths(&state)?;
    save_enterprise_doc(&paths.data_dir, input)
}

#[tauri::command]
fn import_enterprise_doc_file_cmd(
    state: tauri::State<'_, AppDbState>,
    input: ImportEnterpriseDocFileInput,
) -> Result<EnterpriseDocRecord, String> {
    let paths = active_paths(&state)?;
    import_enterprise_doc_file(&paths.data_dir, input)
}

#[tauri::command]
fn delete_enterprise_doc_cmd(
    state: tauri::State<'_, AppDbState>,
    doc_id: String,
) -> Result<bool, String> {
    let paths = active_paths(&state)?;
    delete_enterprise_doc(&paths.data_dir, &doc_id)
}

#[tauri::command]
async fn read_enterprise_doc_attachment_base64_cmd(
    state: tauri::State<'_, AppDbState>,
    doc_id: String,
) -> Result<EnterpriseDocAttachmentPayload, String> {
    let data_dir = active_paths(&state)?.data_dir;
    tauri::async_runtime::spawn_blocking(move || {
        read_enterprise_doc_attachment_base64(&data_dir, &doc_id)
    })
    .await
    .map_err(|e| format!("读取附件任务异常: {e}"))?
}

#[tauri::command]
fn update_enterprise_doc_attachment_base64_cmd(
    state: tauri::State<'_, AppDbState>,
    input: UpdateEnterpriseDocAttachmentInput,
) -> Result<EnterpriseDocRecord, String> {
    let paths = active_paths(&state)?;
    update_enterprise_doc_attachment_base64(&paths.data_dir, input)
}

#[tauri::command]
fn open_enterprise_doc_attachment_cmd(
    state: tauri::State<'_, AppDbState>,
    doc_id: String,
) -> Result<(), String> {
    let paths = active_paths(&state)?;
    let full_path = resolve_enterprise_doc_attachment_path(&paths.data_dir, &doc_id)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &full_path.to_string_lossy()])
            .spawn()
            .map_err(|e| format!("打开原件失败: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&full_path)
            .spawn()
            .map_err(|e| format!("打开原件失败: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&full_path)
            .spawn()
            .map_err(|e| format!("打开原件失败: {e}"))?;
        Ok(())
    }
}

#[tauri::command]
async fn read_local_files_for_cas_parse_cmd(
    paths: Vec<String>,
) -> Result<ReadDroppedFilesResult, String> {
    tauri::async_runtime::spawn_blocking(move || read_local_files_for_cas_parse(&paths))
        .await
        .map_err(|e| format!("读取拖拽文件任务异常: {e}"))?
}

#[tauri::command]
async fn write_binary_export_file_cmd(
    target_path: String,
    content_base64: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || write_binary_export_file(&target_path, &content_base64))
        .await
        .map_err(|e| format!("写出导出文件任务异常: {e}"))?
}

#[tauri::command]
async fn export_html_to_pdf_file_cmd(
    html_content: String,
    target_path: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || export_html_to_pdf_file(&html_content, &target_path))
        .await
        .map_err(|e| format!("生成 PDF 报告任务异常: {e}"))?
}

fn desktop_web_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut extra = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        extra.push(res_dir.join("web"));
        extra.push(res_dir.join("dist-web"));
    }
    resolve_web_dist_dir(&extra)
}

fn desktop_web_data_dir(state: &AppDbState) -> Result<PathBuf, String> {
    Ok(active_paths(state)?.base_data_dir.join("web_portal_runtime"))
}

fn desktop_web_schema_roots(app: &tauri::AppHandle) -> Vec<PathBuf> {
    let mut extra = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        extra.push(res_dir.join("schemas"));
    }
    extra
}

#[tauri::command]
fn get_web_server_status(
    app: tauri::AppHandle,
    db_state: tauri::State<'_, AppDbState>,
    web_state: tauri::State<'_, WebServerState>,
) -> Result<WebServerStatus, String> {
    let data_dir = desktop_web_data_dir(&db_state)?;
    let web_dir = desktop_web_dir(&app);
    let guard = web_state
        .controller
        .lock()
        .map_err(|_| "Web 服务状态锁获取失败".to_owned())?;
    Ok(guard.status(web_dir.as_deref(), &data_dir))
}

#[tauri::command]
fn start_web_server(
    app: tauri::AppHandle,
    port: u16,
    allow_lan: bool,
    db_state: tauri::State<'_, AppDbState>,
    web_state: tauri::State<'_, WebServerState>,
) -> Result<WebServerStatus, String> {
    let data_dir = desktop_web_data_dir(&db_state)?;
    let extra_schema_roots = desktop_web_schema_roots(&app);
    let (db_path, catalog_db_path) =
        ensure_general_databases_seeded(&data_dir, &extra_schema_roots)?;
    let web_dir = desktop_web_dir(&app);
    let mut guard = web_state
        .controller
        .lock()
        .map_err(|_| "Web 服务状态锁获取失败".to_owned())?;
    guard.start(
        port,
        allow_lan,
        WebServerPaths {
            db_path,
            catalog_db_path: Some(catalog_db_path),
            web_dir,
        },
        &data_dir,
    )
}

#[tauri::command]
fn stop_web_server(
    app: tauri::AppHandle,
    db_state: tauri::State<'_, AppDbState>,
    web_state: tauri::State<'_, WebServerState>,
) -> Result<WebServerStatus, String> {
    let data_dir = desktop_web_data_dir(&db_state)?;
    let web_dir = desktop_web_dir(&app);
    let mut guard = web_state
        .controller
        .lock()
        .map_err(|_| "Web 服务状态锁获取失败".to_owned())?;
    Ok(guard.stop(web_dir.as_deref(), &data_dir))
}

fn validate_external_http_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.chars().any(|ch| {
            ch.is_control()
                || ch.is_whitespace()
                || ['"', '\'', '`', '$', '&', '|', '<', '>', '^', '%', '(', ')', ';', ',', '!']
                    .contains(&ch)
        })
    {
        return Err("仅支持打开合法的 http/https 访问地址".to_owned());
    }
    let parsed = tauri::Url::parse(trimmed)
        .map_err(|_| "仅支持打开合法的 http/https 访问地址".to_owned())?;
    if !matches!(parsed.scheme(), "http" | "https") || !parsed.has_host() {
        return Err("仅支持打开合法的 http/https 访问地址".to_owned());
    }
    Ok(parsed.as_str().to_owned())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let safe_url = validate_external_http_url(&url)?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &safe_url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("打开系统浏览器失败: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&safe_url)
            .spawn()
            .map_err(|e| format!("打开系统浏览器失败: {e}"))?;
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&safe_url)
            .spawn()
            .map_err(|e| format!("打开系统浏览器失败: {e}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let (base_data_dir, runtime_mode) = resolve_base_data_dir(app.handle())?;
            let (ws_id, ws_label, ws_dir) = resolve_active_workspace_paths(&base_data_dir);
            let paths = initialize_workspace_paths(
                app.handle(),
                base_data_dir,
                ws_id,
                ws_label,
                ws_dir,
                runtime_mode,
            )
            .map_err(std::io::Error::other)?;
            app.manage(AppDbState {
                active: RwLock::new(paths),
            });
            app.manage(WebServerState {
                controller: Mutex::new(WebServerController::default()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_regulations,
            get_regulation_detail,
            get_regulation_source_docs,
            search_regulation_source_docs_cmd,
            list_enterprise_docs_cmd,
            get_enterprise_doc_cmd,
            save_enterprise_doc_cmd,
            import_enterprise_doc_file_cmd,
            delete_enterprise_doc_cmd,
            read_enterprise_doc_attachment_base64_cmd,
            update_enterprise_doc_attachment_base64_cmd,
            open_enterprise_doc_attachment_cmd,
            read_local_files_for_cas_parse_cmd,
            write_binary_export_file_cmd,
            export_html_to_pdf_file_cmd,
            get_web_server_status,
            start_web_server,
            stop_web_server,
            open_external_url,
            validate_cas_inputs,
            resolve_cas_names,
            list_missing_cas_names_cmd,
            search_cas_by_name_cmd,
            batch_search_cas_by_names_cmd,
            lookup_cas_online_by_name_cmd,
            save_cas_catalog_entry,
            generate_compliance_report,
            list_project_records,
            create_project_record,
            update_project_record,
            delete_project_record,
            get_project_detail_records,
            archive_project_evaluation,
            get_project_evaluation_detail,
            delete_project_evaluation,
            compare_project_evaluations,
            clear_all_project_records_cmd,
            get_user_storage_status,
            set_archive_enabled,
            create_user_workspace,
            switch_user_workspace,
            delete_user_workspace,
            get_sync_status,
            save_sync_preferences,
            check_rule_updates,
            apply_rule_updates,
            check_app_update,
            install_app_update
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                if let (Some(web_state), Some(db_state)) = (
                    app_handle.try_state::<WebServerState>(),
                    app_handle.try_state::<AppDbState>(),
                ) {
                    if let (Ok(mut guard), Ok(data_dir)) =
                        (web_state.controller.lock(), desktop_web_data_dir(&db_state))
                    {
                        let web_dir = desktop_web_dir(app_handle);
                        let _ = guard.stop(web_dir.as_deref(), &data_dir);
                    }
                }
            }
        });
}
