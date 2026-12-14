//! Shared L1 general-layer schema discovery and clean database bootstrapping.
//! Reused identically by Desktop (`lib.rs`) and Web API server (`chemshield_api.rs`).

use std::path::{Path, PathBuf};

use crate::domain::regulation_pack::import_regulation_pack_file;
use crate::infra::db::{
    catalog::{open_and_init_catalog, seed_catalog_from_tsv_if_empty},
    open_and_init,
    repo::query_regulation_summaries,
};

/// Collects candidate `schemas/` roots ordered by caller priority, executable location, and cwd.
pub fn collect_schema_roots(extra_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = extra_roots.to_vec();
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            roots.push(exe_dir.join("schemas"));
            if let Some(parent) = exe_dir.parent() {
                roots.push(parent.join("schemas"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("schemas"));
        if let Some(parent) = cwd.parent() {
            roots.push(parent.join("schemas"));
        }
    }
    roots
}

pub fn find_regulation_pack_dir(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .map(|root| root.join("regulations"))
        .find(|path| path.is_dir())
}

pub fn find_cas_catalog_tsv(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .map(|root| root.join("catalogs").join("iecsc_cas_catalog.tsv"))
        .find(|path| path.is_file())
}

/// Seeds built-in general regulation packs into `db_path` only when the database has zero regulations.
pub fn seed_regulations_if_empty_from_roots(
    db_path: &Path,
    roots: &[PathBuf],
) -> Result<usize, String> {
    let mut conn = open_and_init(db_path).map_err(|e| e.to_string())?;
    if !query_regulation_summaries(&conn, &[], &[], None)
        .map_err(|e| e.to_string())?
        .is_empty()
    {
        return Ok(0);
    }

    let Some(pack_dir) = find_regulation_pack_dir(roots) else {
        return Ok(0);
    };
    let mut json_paths: Vec<PathBuf> = std::fs::read_dir(&pack_dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .collect();
    json_paths.sort();

    let mut imported = 0usize;
    for path in json_paths {
        let _ = import_regulation_pack_file(&mut conn, &path).map_err(|e| e.to_string())?;
        imported += 1;
    }
    Ok(imported)
}

/// Seeds the bundled CAS catalog TSV into `catalog_db_path` only when the catalog table is empty.
pub fn seed_catalog_if_empty_from_roots(
    catalog_db_path: &Path,
    roots: &[PathBuf],
) -> Result<usize, String> {
    let mut conn = open_and_init_catalog(catalog_db_path).map_err(|e| e.to_string())?;
    if let Some(tsv_path) = find_cas_catalog_tsv(roots) {
        return seed_catalog_from_tsv_if_empty(&mut conn, &tsv_path).map_err(|e| e.to_string());
    }
    Ok(0)
}

/// Ensures `data_dir/compliance.db` and `data_dir/cas_catalog.db` exist and contain general L1 seeds.
pub fn ensure_general_databases_seeded(
    data_dir: &Path,
    extra_roots: &[PathBuf],
) -> Result<(PathBuf, PathBuf), String> {
    std::fs::create_dir_all(data_dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    let db_path = data_dir.join("compliance.db");
    let catalog_db_path = data_dir.join("cas_catalog.db");
    let roots = collect_schema_roots(extra_roots);
    seed_regulations_if_empty_from_roots(&db_path, &roots)?;
    seed_catalog_if_empty_from_roots(&catalog_db_path, &roots)?;
    Ok((db_path, catalog_db_path))
}
