use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::domain::regulation_pack::import_regulation_pack_str;
use crate::infra::db::catalog::sync_catalog_from_tsv_str;
use crate::infra::db::repo::query_regulation_summaries;

const DEFAULT_SOURCES_JSON: &str = include_str!("../../../schemas/update-sources.json");
const BUNDLED_MANIFEST_JSON: &str = include_str!("../../../schemas/manifest.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSourcesConfig {
    pub schema_version: String,
    pub manifest_path: String,
    pub manifest_base_urls: Vec<String>,
    pub updater_endpoints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedPackState {
    pub version: String,
    pub sha256: String,
    pub rule_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub schema_version: String,
    #[serde(default)]
    pub last_checked_at: Option<String>,
    #[serde(default)]
    pub last_synced_at: Option<String>,
    #[serde(default = "default_auto_sync")]
    pub auto_sync_rules: bool,
    #[serde(default)]
    pub custom_source_base_url: Option<String>,
    #[serde(default)]
    pub applied_packs: BTreeMap<String, AppliedPackState>,
    #[serde(default)]
    pub catalog_sha256: Option<String>,
}

fn default_auto_sync() -> bool {
    true
}

impl Default for SyncState {
    fn default() -> Self {
        Self {
            schema_version: "1.0".to_owned(),
            last_checked_at: None,
            last_synced_at: None,
            auto_sync_rules: true,
            custom_source_base_url: None,
            applied_packs: BTreeMap::new(),
            catalog_sha256: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteCatalogEntry {
    pub path: String,
    pub sha256: String,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteRegulationEntry {
    pub code: String,
    pub name_zh: String,
    pub version: String,
    pub rule_count: usize,
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteManifest {
    pub schema_version: String,
    pub generated_at: String,
    pub catalog: RemoteCatalogEntry,
    pub regulations: Vec<RemoteRegulationEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingRegulationUpdate {
    pub code: String,
    pub name_zh: String,
    pub current_version: Option<String>,
    pub remote_version: String,
    pub current_rule_count: Option<usize>,
    pub remote_rule_count: usize,
    pub update_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatusSummary {
    pub app_version: String,
    pub runtime_mode: String,
    pub data_dir: String,
    pub last_checked_at: Option<String>,
    pub last_synced_at: Option<String>,
    pub auto_sync_rules: bool,
    pub custom_source_base_url: Option<String>,
    pub default_sources: Vec<String>,
    pub updater_endpoints: Vec<String>,
    pub local_pack_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleUpdateCheckResult {
    pub reachable: bool,
    pub active_source: Option<String>,
    pub offline_reason: Option<String>,
    pub checked_at: String,
    pub up_to_date: bool,
    pub pending_regulations: Vec<PendingRegulationUpdate>,
    pub catalog_update_available: bool,
    pub remote_manifest_generated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleUpdateApplyResult {
    pub applied_regulations: Vec<String>,
    pub catalog_rows_synced: usize,
    pub active_source: String,
    pub synced_at: String,
    pub status: SyncStatusSummary,
}

pub fn load_default_sources() -> UpdateSourcesConfig {
    serde_json::from_str(DEFAULT_SOURCES_JSON).unwrap_or(UpdateSourcesConfig {
        schema_version: "1.0".to_owned(),
        manifest_path: "schemas/manifest.json".to_owned(),
        manifest_base_urls: Vec::new(),
        updater_endpoints: Vec::new(),
    })
}

pub fn load_bundled_manifest() -> Option<RemoteManifest> {
    serde_json::from_str(BUNDLED_MANIFEST_JSON).ok()
}

pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

pub fn unix_timestamp_iso_like() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // Deterministic compact UTC epoch-seconds marker formatted as YYYY-MM-DD HH:MM:SS UTC via sqlite or pure calendar math.
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{min:02}:{sec:02} UTC")
}

// Howard Hinnant civil-from-days algorithm (L0 calendar math).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

pub fn load_sync_state(path: &Path) -> SyncState {
    match std::fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => SyncState::default(),
    }
}

pub fn save_sync_state(path: &Path, state: &SyncState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建同步目录失败: {e}"))?;
    }
    let payload = serde_json::to_string_pretty(state)
        .map_err(|e| format!("序列化同步状态失败: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, payload).map_err(|e| format!("写入同步临时文件失败: {e}"))?;
    std::fs::rename(&tmp_path, path).map_err(|e| format!("更新同步状态文件失败: {e}"))?;
    Ok(())
}

/// Seeds `applied_packs` and `catalog_sha256` from the bundled `schemas/manifest.json`
/// when `sync_state.json` does not yet track an already-populated local database.
pub fn reconcile_sync_state_with_bundled_manifest(
    compliance_conn: &Connection,
    sync_state: &mut SyncState,
    bundled: Option<&RemoteManifest>,
) -> bool {
    let Some(manifest) = bundled else {
        return false;
    };
    let Ok(local_regs) = query_regulation_summaries(compliance_conn, &[], &[], None) else {
        return false;
    };
    let local_map: HashMap<String, (String, usize)> = local_regs
        .into_iter()
        .map(|r| (r.code, (r.version, r.rule_count)))
        .collect();

    let mut mutated = false;
    for remote in &manifest.regulations {
        if let Some((ver, cnt)) = local_map.get(&remote.code) {
            if ver == &remote.version && *cnt == remote.rule_count && !sync_state.applied_packs.contains_key(&remote.code) {
                sync_state.applied_packs.insert(
                    remote.code.clone(),
                    AppliedPackState {
                        version: remote.version.clone(),
                        sha256: remote.sha256.clone(),
                        rule_count: remote.rule_count,
                    },
                );
                mutated = true;
            }
        }
    }
    if sync_state.catalog_sha256.is_none() && !local_map.is_empty() {
        sync_state.catalog_sha256 = Some(manifest.catalog.sha256.clone());
        mutated = true;
    }
    mutated
}

pub fn normalize_custom_base_url(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches('/').to_owned())
}

pub fn build_candidate_base_urls(
    custom_base_url: Option<&str>,
    sources: &UpdateSourcesConfig,
) -> Vec<String> {
    let mut urls = Vec::new();
    if let Some(custom) = normalize_custom_base_url(custom_base_url) {
        urls.push(custom);
    }
    for base in &sources.manifest_base_urls {
        let trimmed = base.trim().trim_end_matches('/').to_owned();
        if !trimmed.is_empty() && !urls.contains(&trimmed) {
            urls.push(trimmed);
        }
    }
    urls
}

pub fn build_updater_endpoints(
    custom_base_url: Option<&str>,
    sources: &UpdateSourcesConfig,
) -> Vec<String> {
    let mut endpoints = Vec::new();
    if let Some(custom) = normalize_custom_base_url(custom_base_url) {
        if custom.ends_with(".json") {
            endpoints.push(custom);
        } else {
            endpoints.push(format!("{custom}/latest.json"));
        }
    }
    for ep in &sources.updater_endpoints {
        let trimmed = ep.trim().to_owned();
        if !trimmed.is_empty() && !endpoints.contains(&trimmed) {
            endpoints.push(trimmed);
        }
    }
    endpoints
}

/// Derives ordered download URLs for a release installer artifact from L1 `updater_endpoints`
/// proxy prefixes and any user-configured custom mirror URL.
pub fn build_download_candidates(
    raw_url: &str,
    custom_base_url: Option<&str>,
    sources: &UpdateSourcesConfig,
) -> Vec<String> {
    let raw = raw_url.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let file_name = raw.rsplit('/').next().unwrap_or("");

    if let Some(custom) = normalize_custom_base_url(custom_base_url) {
        if let Some(prefix_idx) = custom.find("/https://").or_else(|| custom.find("/http://")) {
            let prefix = &custom[..=prefix_idx];
            let candidate = format!("{prefix}{raw}");
            if !out.contains(&candidate) {
                out.push(candidate);
            }
        } else if !custom.ends_with(".json") && !file_name.is_empty() {
            let candidate = format!("{custom}/{file_name}");
            if !out.contains(&candidate) {
                out.push(candidate);
            }
        }
    }

    let raw_owned = raw.to_owned();
    if !out.contains(&raw_owned) {
        out.push(raw_owned);
    }

    for ep in &sources.updater_endpoints {
        let trimmed = ep.trim();
        if let Some(prefix_idx) = trimmed.find("/https://").or_else(|| trimmed.find("/http://")) {
            let prefix = &trimmed[..=prefix_idx];
            let candidate = format!("{prefix}{raw}");
            if !out.contains(&candidate) {
                out.push(candidate);
            }
        }
    }
    out
}

pub fn build_streaming_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("ChemShield/1.0")
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

pub fn build_resource_url(base_url: &str, rel_path: &str) -> String {
    let base = base_url.trim_end_matches('/');
    let rel = rel_path.trim_start_matches('/');
    format!("{base}/{rel}")
}

pub fn diff_manifest_against_local(
    compliance_conn: &Connection,
    sync_state: &SyncState,
    manifest: &RemoteManifest,
) -> Result<(Vec<PendingRegulationUpdate>, bool), String> {
    let local_regs = query_regulation_summaries(compliance_conn, &[], &[], None)
        .map_err(|e| e.to_string())?;
    let local_map: HashMap<String, (String, usize)> = local_regs
        .into_iter()
        .map(|r| (r.code, (r.version, r.rule_count)))
        .collect();

    let mut pending = Vec::new();
    for remote in &manifest.regulations {
        let local_info = local_map.get(&remote.code);
        let applied = sync_state.applied_packs.get(&remote.code);
        let needs_update = match (local_info, applied) {
            (None, _) => true,
            (Some((ver, cnt)), Some(state)) => {
                state.sha256 != remote.sha256
                    || ver != &remote.version
                    || *cnt != remote.rule_count
            }
            (Some((ver, cnt)), None) => ver != &remote.version || *cnt != remote.rule_count,
        };
        if needs_update {
            pending.push(PendingRegulationUpdate {
                code: remote.code.clone(),
                name_zh: remote.name_zh.clone(),
                current_version: local_info.map(|(v, _)| v.clone()),
                remote_version: remote.version.clone(),
                current_rule_count: local_info.map(|(_, c)| *c),
                remote_rule_count: remote.rule_count,
                update_kind: if local_info.is_none() {
                    "NEW".to_owned()
                } else {
                    "UPDATE".to_owned()
                },
            });
        }
    }

    let catalog_update_available = sync_state
        .catalog_sha256
        .as_deref()
        .map(|s| s != manifest.catalog.sha256)
        .unwrap_or(true);

    Ok((pending, catalog_update_available))
}

pub fn verify_and_apply_downloaded_payload(
    compliance_conn: &mut Connection,
    catalog_conn: &mut Connection,
    sync_state: &mut SyncState,
    manifest: &RemoteManifest,
    downloaded_packs: &[(RemoteRegulationEntry, Vec<u8>)],
    downloaded_catalog: Option<&[u8]>,
) -> Result<(Vec<String>, usize), String> {
    // Stage 1: Verify every SHA-256 checksum & UTF-8 decoding BEFORE touching SQLite.
    let mut decoded_packs = Vec::with_capacity(downloaded_packs.len());
    for (entry, bytes) in downloaded_packs {
        let actual_sha = compute_sha256_hex(bytes);
        if actual_sha != entry.sha256 {
            return Err(format!(
                "法规包 {} SHA-256 校验失败（期望 {}，实际 {}），已中止写入",
                entry.code, entry.sha256, actual_sha
            ));
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|e| format!("法规包 {} UTF-8 解码失败: {e}", entry.code))?;
        decoded_packs.push((entry, text));
    }

    let decoded_catalog = if let Some(cat_bytes) = downloaded_catalog {
        let actual_sha = compute_sha256_hex(cat_bytes);
        if actual_sha != manifest.catalog.sha256 {
            return Err(format!(
                "CAS 词库 SHA-256 校验失败（期望 {}，实际 {}），已中止写入",
                manifest.catalog.sha256, actual_sha
            ));
        }
        let text = std::str::from_utf8(cat_bytes)
            .map_err(|e| format!("CAS 词库 UTF-8 解码失败: {e}"))?;
        Some(text)
    } else {
        None
    };

    // Stage 2: Import verified packs atomically via L3 importer & update state.
    let mut applied_codes = Vec::with_capacity(decoded_packs.len());
    for (entry, pack_json) in decoded_packs {
        import_regulation_pack_str(compliance_conn, pack_json)
            .map_err(|e| format!("导入法规 {} 失败: {e}", entry.code))?;
        sync_state.applied_packs.insert(
            entry.code.clone(),
            AppliedPackState {
                version: entry.version.clone(),
                sha256: entry.sha256.clone(),
                rule_count: entry.rule_count,
            },
        );
        applied_codes.push(entry.code.clone());
    }

    let catalog_rows_synced = if let Some(tsv_text) = decoded_catalog {
        let rows = sync_catalog_from_tsv_str(catalog_conn, tsv_text)
            .map_err(|e| format!("同步 CAS 词库失败: {e}"))?;
        sync_state.catalog_sha256 = Some(manifest.catalog.sha256.clone());
        rows
    } else {
        0
    };

    Ok((applied_codes, catalog_rows_synced))
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .user_agent("ChemShield/1.0")
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

async fn fetch_bytes_with_fallback(
    client: &reqwest::Client,
    bases: &[String],
    rel_path: &str,
) -> Result<(String, Vec<u8>), String> {
    let mut errors = Vec::new();
    for base in bases {
        let url = build_resource_url(base, rel_path);
        match client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(bytes) => return Ok((base.clone(), bytes.to_vec())),
                Err(e) => errors.push(format!("{base}: 读取响应体失败 ({e})")),
            },
            Ok(resp) => errors.push(format!("{base}: HTTP {}", resp.status())),
            Err(e) => errors.push(format!("{base}: {e}")),
        }
    }
    Err(errors.join("；"))
}

pub async fn fetch_remote_manifest(
    custom_base_url: Option<&str>,
    sources: &UpdateSourcesConfig,
) -> Result<(String, RemoteManifest), String> {
    let client = build_http_client()?;
    let candidates = build_candidate_base_urls(custom_base_url, sources);
    if candidates.is_empty() {
        return Err("未配置任何可用更新源".to_owned());
    }

    let mut errors = Vec::new();
    for base in candidates {
        let manifest_url = if base.ends_with(".json") {
            base.clone()
        } else {
            build_resource_url(&base, &sources.manifest_path)
        };
        match client.get(&manifest_url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(bytes) => match serde_json::from_slice::<RemoteManifest>(&bytes) {
                    Ok(manifest) => {
                        let resolved_base = if base.ends_with(".json") {
                            base.rsplit_once('/')
                                .map(|(dir, _)| dir.trim_end_matches("/schemas").to_owned())
                                .unwrap_or(base)
                        } else {
                            base
                        };
                        return Ok((resolved_base, manifest));
                    }
                    Err(e) => errors.push(format!("{base}: manifest 解析失败 ({e})")),
                },
                Err(e) => errors.push(format!("{base}: 读取响应体失败 ({e})")),
            },
            Ok(resp) => errors.push(format!("{base}: HTTP {}", resp.status())),
            Err(e) => errors.push(format!("{base}: {e}")),
        }
    }
    Err(errors.join("；"))
}

pub async fn download_pending_assets(
    active_source: &str,
    custom_base_url: Option<&str>,
    sources: &UpdateSourcesConfig,
    manifest: &RemoteManifest,
    pending_codes: &[String],
    include_catalog: bool,
) -> Result<(String, Vec<(RemoteRegulationEntry, Vec<u8>)>, Option<Vec<u8>>), String> {
    let client = build_http_client()?;
    let mut bases = vec![active_source.trim_end_matches('/').to_owned()];
    for candidate in build_candidate_base_urls(custom_base_url, sources) {
        if !bases.contains(&candidate) {
            bases.push(candidate);
        }
    }

    let mut winning_source = active_source.to_owned();
    let mut packs = Vec::new();
    for reg in &manifest.regulations {
        if !pending_codes.contains(&reg.code) {
            continue;
        }
        let (src, bytes) = fetch_bytes_with_fallback(&client, &bases, &reg.path).await?;
        winning_source = src;
        packs.push((reg.clone(), bytes));
    }

    let catalog = if include_catalog {
        let (src, bytes) = fetch_bytes_with_fallback(&client, &bases, &manifest.catalog.path).await?;
        winning_source = src;
        Some(bytes)
    } else {
        None
    };

    Ok((winning_source, packs, catalog))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::db::catalog::{lookup_catalog_batch, open_and_init_catalog, upsert_catalog_entry};
    use crate::infra::db::repo::{
        insert_evaluation_result, list_evaluation_results, upsert_project, EvaluationResultRecord,
        ProjectRecord,
    };
    use crate::infra::db::{init_schema, open_in_memory};

    #[test]
    fn builds_candidate_sources_with_custom_priority_and_clean_urls() {
        let sources = load_default_sources();
        assert!(!sources.manifest_base_urls.is_empty());
        let list = build_candidate_base_urls(Some(" https://mirror.example.com/chem/ "), &sources);
        assert_eq!(list[0], "https://mirror.example.com/chem");
        assert_eq!(
            build_resource_url(&list[0], "/schemas/manifest.json"),
            "https://mirror.example.com/chem/schemas/manifest.json"
        );
        let endpoints = build_updater_endpoints(Some("https://mirror.example.com/chem/"), &sources);
        assert_eq!(endpoints[0], "https://mirror.example.com/chem/latest.json");
        assert!(SyncState::default().auto_sync_rules);

        let dl = build_download_candidates(
            "https://github.com/SnowLove0303/ChemShield/releases/download/v1.0.6/ChemShield_1.0.6_x64-setup.exe",
            Some("https://custom.example.com/chem"),
            &sources,
        );
        assert_eq!(
            dl[0],
            "https://custom.example.com/chem/ChemShield_1.0.6_x64-setup.exe"
        );
        assert_eq!(
            dl[1],
            "https://github.com/SnowLove0303/ChemShield/releases/download/v1.0.6/ChemShield_1.0.6_x64-setup.exe"
        );
        assert!(dl.iter().any(|u| u.starts_with("https://gh-proxy.com/https://github.com/")));
    }

    #[test]
    fn rejects_sha256_mismatch_before_mutating_sqlite_and_preserves_user_data() {
        let mut compliance = open_in_memory().unwrap();
        init_schema(&compliance).unwrap();
        let mut catalog = open_in_memory().unwrap();
        crate::infra::db::catalog::init_catalog_schema(&catalog).unwrap();

        upsert_project(
            &compliance,
            &ProjectRecord {
                id: "p1".into(),
                name: "客户配方档案".into(),
                customer_name: Some("Customer A".into()),
            },
        )
        .unwrap();
        insert_evaluation_result(
            &compliance,
            &EvaluationResultRecord {
                id: "r1".into(),
                project_id: "p1".into(),
                model_code: "M100".into(),
                country_region: Some("EU".into()),
                industry: Some("通用".into()),
                result_json: r#"{"verdict":"PASS"}"#.into(),
                evaluated_at: "2026-12-08T09:00:00Z".into(),
            },
        )
        .unwrap();
        upsert_catalog_entry(&catalog, "7439-92-1", Some("厂内特指铅"), None, None, "MANUAL").unwrap();

        let pack_bytes = r#"{
          "schema_version": "1.0",
          "regulation": {
            "code": "TEST_SYNC_REG",
            "name_zh": "同步测试法规",
            "country_region": "GLOBAL",
            "industry": "通用",
            "version": "1.0"
          },
          "groups": [],
          "rules": [
            { "cas_no": "95-54-5", "substance_name": "邻苯二胺", "rule_mode": "BLACKLIST", "limit_value": 150.0, "limit_unit": "ppm" }
          ]
        }"#
        .as_bytes()
        .to_vec();
        let cat_bytes = b"7439-92-1\t\xe9\x93\x85\tLead\t\tIECSC\n95-54-5\t\xe9\x82\xbb\xe8\x8b\xaf\xe4\xba\x8c\xe8\x83\xba\t1,2-Diaminobenzene\tOPD\tIECSC\n";

        let valid_pack_sha = compute_sha256_hex(&pack_bytes);
        let valid_cat_sha = compute_sha256_hex(cat_bytes);

        let bad_manifest = RemoteManifest {
            schema_version: "1.0".into(),
            generated_at: "2026-12-08T00:00:00Z".into(),
            catalog: RemoteCatalogEntry {
                path: "schemas/catalogs/iecsc_cas_catalog.tsv".into(),
                sha256: valid_cat_sha.clone(),
                line_count: 2,
            },
            regulations: vec![RemoteRegulationEntry {
                code: "TEST_SYNC_REG".into(),
                name_zh: "同步测试法规".into(),
                version: "1.0".into(),
                rule_count: 1,
                path: "schemas/regulations/test.json".into(),
                sha256: "0000deadbeef".into(),
            }],
        };

        let mut state = SyncState::default();
        let err = verify_and_apply_downloaded_payload(
            &mut compliance,
            &mut catalog,
            &mut state,
            &bad_manifest,
            &[(bad_manifest.regulations[0].clone(), pack_bytes.clone())],
            Some(cat_bytes),
        )
        .unwrap_err();
        assert!(err.contains("SHA-256"));
        assert!(query_regulation_summaries(&compliance, &[], &[], None).unwrap().is_empty());

        let good_manifest = RemoteManifest {
            regulations: vec![RemoteRegulationEntry {
                sha256: valid_pack_sha,
                ..bad_manifest.regulations[0].clone()
            }],
            ..bad_manifest
        };
        let (applied, cat_count) = verify_and_apply_downloaded_payload(
            &mut compliance,
            &mut catalog,
            &mut state,
            &good_manifest,
            &[(good_manifest.regulations[0].clone(), pack_bytes)],
            Some(cat_bytes),
        )
        .unwrap();
        assert_eq!(applied, vec!["TEST_SYNC_REG"]);
        assert_eq!(cat_count, 2);

        // User projects, results, and MANUAL overrides must remain 100% intact.
        let results = list_evaluation_results(&compliance, Some("p1"), None).unwrap();
        assert_eq!(results.len(), 1);
        let names = lookup_catalog_batch(&catalog, &["7439-92-1".into(), "95-54-5".into()]).unwrap();
        assert_eq!(names.get("7439-92-1").and_then(|m| m.name_zh.as_deref()), Some("厂内特指铅"));
        assert_eq!(names.get("95-54-5").and_then(|m| m.name_zh.as_deref()), Some("邻苯二胺"));

        let (pending, cat_update) = diff_manifest_against_local(&compliance, &state, &good_manifest).unwrap();
        assert!(pending.is_empty());
        assert!(!cat_update);

        let _ = open_and_init_catalog;
    }
}
