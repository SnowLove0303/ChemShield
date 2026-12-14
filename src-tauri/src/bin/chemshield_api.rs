use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::Arc;

use universal_compliance_shell_lib::core::cas::CasInputRow;
use universal_compliance_shell_lib::domain::bootstrap::ensure_general_databases_seeded;
use universal_compliance_shell_lib::domain::report_service::{
    execute_compliance_check_request, list_available_regulations, ComplianceCheckRequest,
};
use universal_compliance_shell_lib::domain::web_server::{
    resolve_web_dist_dir, serve_blocking, split_csv, WebServerPaths,
};
use universal_compliance_shell_lib::infra::db::{
    open_and_init,
    repo::{get_regulation_source_docs_by_code, search_regulation_source_docs},
};

const API_VERSION: &str = env!("CARGO_PKG_VERSION");

fn discover_db_paths(
    explicit_db: Option<PathBuf>,
    explicit_catalog: Option<PathBuf>,
) -> Result<WebServerPaths, String> {
    let db_path = match explicit_db.or_else(|| env::var_os("CHEMSHIELD_DB").map(PathBuf::from)) {
        Some(p) => {
            if !p.is_file() {
                return Err(format!("指定的合规数据库不存在: {}", p.display()));
            }
            p
        }
        None => find_existing_db("compliance.db").ok_or_else(|| {
            "未自动定位到 compliance.db，请通过 --db <路径> 或 CHEMSHIELD_DB 环境变量指定"
                .to_owned()
        })?,
    };

    let catalog_db_path = explicit_catalog
        .or_else(|| env::var_os("CHEMSHIELD_CATALOG_DB").map(PathBuf::from))
        .filter(|p| p.is_file())
        .or_else(|| {
            let sibling = db_path.parent().map(|d| d.join("cas_catalog.db"));
            sibling.filter(|p| p.is_file())
        })
        .or_else(|| find_existing_db("cas_catalog.db"));

    Ok(WebServerPaths {
        db_path,
        catalog_db_path,
        web_dir: None,
    })
}

fn find_existing_db(file_name: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join(file_name));
        candidates.push(cwd.join("output").join(file_name));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("output").join(file_name));
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(file_name));
            candidates.push(dir.join("output").join(file_name));
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn resolve_serve_paths(
    explicit_db: Option<PathBuf>,
    explicit_catalog: Option<PathBuf>,
    explicit_data_dir: Option<PathBuf>,
    explicit_web_dir: Option<PathBuf>,
) -> Result<WebServerPaths, String> {
    let data_dir =
        explicit_data_dir.or_else(|| env::var_os("CHEMSHIELD_WEB_DATA_DIR").map(PathBuf::from));

    let mut resolved = if let Some(dir) = data_dir.filter(|_| explicit_db.is_none()) {
        let (db_path, catalog_db_path) = ensure_general_databases_seeded(&dir, &[])?;
        WebServerPaths {
            db_path,
            catalog_db_path: Some(catalog_db_path),
            web_dir: None,
        }
    } else if explicit_db.is_some() || find_existing_db("compliance.db").is_some() {
        discover_db_paths(explicit_db, explicit_catalog)?
    } else {
        let fallback_dir = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("web_data")))
            .unwrap_or_else(|| PathBuf::from("web_data"));
        let (db_path, catalog_db_path) = ensure_general_databases_seeded(&fallback_dir, &[])?;
        WebServerPaths {
            db_path,
            catalog_db_path: Some(catalog_db_path),
            web_dir: None,
        }
    };

    let web_dir_candidate = explicit_web_dir
        .or_else(|| env::var_os("CHEMSHIELD_WEB_DIR").map(PathBuf::from))
        .or_else(|| {
            env::current_exe().ok().and_then(|p| {
                let d = p.parent()?.join("web");
                d.join("index.html").is_file().then_some(d)
            })
        });

    if let Some(raw_web) = web_dir_candidate {
        let canon = resolve_web_dist_dir(std::slice::from_ref(&raw_web))
            .filter(|p| {
                fs::canonicalize(&raw_web)
                    .map(|expected| expected == *p)
                    .unwrap_or(false)
            })
            .ok_or_else(|| format!("指定的 Web 静态目录无效或缺少 index.html: {}", raw_web.display()))?;
        resolved.web_dir = Some(canon);
    }

    Ok(resolved)
}

fn print_usage() {
    eprintln!(
        "ChemShield Compliance API (v{API_VERSION})\n\
         Usage:\n\
         \tchemshield_api regulations [--db <path>] [--country <csv>] [--industry <csv>] [--keyword <q>]\n\
         \tchemshield_api source-docs --code <CODE> [--db <path>]\n\
         \tchemshield_api search-docs --query <q> [--code <CODE>] [--limit <N>] [--db <path>]\n\
         \tchemshield_api check [--db <path>] [--catalog-db <path>] [--all | --regs <codes_or_ids>] [--input <file.json> | --rows-json <json> | --stdin]\n\
         \tchemshield_api serve [--host 127.0.0.1] [--port 18080] [--db <path>] [--catalog-db <path>] [--data-dir <dir>] [--web-dir <dir>]"
    );
}

fn next_flag_value<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("参数 {flag} 缺少值"))
}

fn parse_check_payload(
    raw_json: &str,
    cli_all: bool,
    cli_regs: &[String],
) -> Result<ComplianceCheckRequest, String> {
    let trimmed = raw_json.trim();
    if trimmed.is_empty() {
        return Err("输入 JSON 为空".to_owned());
    }
    let val: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("解析输入 JSON 失败: {e}"))?;

    if val.is_array() {
        let rows: Vec<CasInputRow> =
            serde_json::from_value(val).map_err(|e| format!("解析 CAS 行数组失败: {e}"))?;
        return Ok(ComplianceCheckRequest {
            rows,
            regulations: cli_regs.to_vec(),
            all_regulations: cli_all,
            scenario_profile: None,
        });
    }

    let mut req: ComplianceCheckRequest =
        serde_json::from_value(val).map_err(|e| format!("解析检测请求对象失败: {e}"))?;
    if cli_all {
        req.all_regulations = true;
    }
    if req.regulations.is_empty() && !cli_regs.is_empty() {
        req.regulations = cli_regs.to_vec();
    }
    Ok(req)
}

fn cmd_regulations(args: &[String]) -> Result<(), String> {
    let mut db: Option<PathBuf> = None;
    let mut countries: Vec<String> = Vec::new();
    let mut industries: Vec<String> = Vec::new();
    let mut keyword: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db = Some(PathBuf::from(next_flag_value(args, &mut i, "--db")?)),
            "--country" => countries.extend(split_csv(next_flag_value(args, &mut i, "--country")?)),
            "--industry" => {
                industries.extend(split_csv(next_flag_value(args, &mut i, "--industry")?))
            }
            "--keyword" | "-q" => keyword = Some(next_flag_value(args, &mut i, "--keyword")?.to_owned()),
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }

    let paths = discover_db_paths(db, None)?;
    let country_refs: Vec<&str> = countries.iter().map(String::as_str).collect();
    let industry_refs: Vec<&str> = industries.iter().map(String::as_str).collect();
    let regs = list_available_regulations(
        &paths.db_path,
        &country_refs,
        &industry_refs,
        keyword.as_deref(),
    )?;

    let out = serde_json::json!({
        "ok": true,
        "count": regs.len(),
        "regulations": regs,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn cmd_source_docs(args: &[String]) -> Result<(), String> {
    let mut db: Option<PathBuf> = None;
    let mut code: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db = Some(PathBuf::from(next_flag_value(args, &mut i, "--db")?)),
            "--code" => code = Some(next_flag_value(args, &mut i, "--code")?.to_owned()),
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }

    let reg_code = code.ok_or_else(|| "请通过 --code <法规编码> 指定法规".to_owned())?;
    let paths = discover_db_paths(db, None)?;
    let conn = open_and_init(&paths.db_path).map_err(|e| e.to_string())?;
    let docs = get_regulation_source_docs_by_code(&conn, &reg_code).map_err(|e| e.to_string())?;
    let out = serde_json::json!({
        "ok": true,
        "code": reg_code,
        "count": docs.len(),
        "source_documents": docs,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn cmd_search_docs(args: &[String]) -> Result<(), String> {
    let mut db: Option<PathBuf> = None;
    let mut code: Option<String> = None;
    let mut query: Option<String> = None;
    let mut limit: usize = 10;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db = Some(PathBuf::from(next_flag_value(args, &mut i, "--db")?)),
            "--code" => code = Some(next_flag_value(args, &mut i, "--code")?.to_owned()),
            "--query" | "-q" => query = Some(next_flag_value(args, &mut i, "--query")?.to_owned()),
            "--limit" => {
                let raw = next_flag_value(args, &mut i, "--limit")?;
                limit = raw.parse::<usize>().map_err(|_| format!("无效 limit: {raw}"))?.clamp(1, 50);
            }
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }

    let q = query.ok_or_else(|| "请通过 --query <关键词> 提供检索词".to_owned())?;
    let paths = discover_db_paths(db, None)?;
    let conn = open_and_init(&paths.db_path).map_err(|e| e.to_string())?;
    let hits = search_regulation_source_docs(&conn, &q, code.as_deref(), limit)
        .map_err(|e| e.to_string())?;
    let out = serde_json::json!({
        "ok": true,
        "query": q,
        "count": hits.len(),
        "hits": hits,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn cmd_check(args: &[String]) -> Result<(), String> {
    let mut db: Option<PathBuf> = None;
    let mut catalog_db: Option<PathBuf> = None;
    let mut cli_all = false;
    let mut cli_regs: Vec<String> = Vec::new();
    let mut input_file: Option<PathBuf> = None;
    let mut rows_json: Option<String> = None;
    let mut use_stdin = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db = Some(PathBuf::from(next_flag_value(args, &mut i, "--db")?)),
            "--catalog-db" => {
                catalog_db = Some(PathBuf::from(next_flag_value(args, &mut i, "--catalog-db")?))
            }
            "--all" => cli_all = true,
            "--regs" | "--regulations" => {
                cli_regs.extend(split_csv(next_flag_value(args, &mut i, "--regs")?))
            }
            "--input" => input_file = Some(PathBuf::from(next_flag_value(args, &mut i, "--input")?)),
            "--rows-json" => rows_json = Some(next_flag_value(args, &mut i, "--rows-json")?.to_owned()),
            "--stdin" => use_stdin = true,
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }

    let raw_payload = if let Some(inline) = rows_json {
        inline
    } else if let Some(path) = input_file {
        fs::read_to_string(&path).map_err(|e| format!("读取输入文件 '{}' 失败: {e}", path.display()))?
    } else if use_stdin {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("读取标准输入失败: {e}"))?;
        buf
    } else {
        return Err("请通过 --rows-json、--input 或 --stdin 提供检测输入".to_owned());
    };

    let req = parse_check_payload(&raw_payload, cli_all, &cli_regs)?;
    let paths = discover_db_paths(db, catalog_db)?;
    let report =
        execute_compliance_check_request(&paths.db_path, paths.catalog_db_path.as_deref(), &req)?;

    let out = serde_json::json!({
        "ok": true,
        "report": report,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn cmd_serve(args: &[String]) -> Result<(), String> {
    let mut host = "127.0.0.1".to_owned();
    let mut port: u16 = 18080;
    let mut db: Option<PathBuf> = None;
    let mut catalog_db: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut web_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => host = next_flag_value(args, &mut i, "--host")?.to_owned(),
            "--port" => {
                let raw = next_flag_value(args, &mut i, "--port")?;
                port = raw
                    .parse::<u16>()
                    .map_err(|_| format!("无效端口号: {raw}"))?;
            }
            "--db" => db = Some(PathBuf::from(next_flag_value(args, &mut i, "--db")?)),
            "--catalog-db" => {
                catalog_db = Some(PathBuf::from(next_flag_value(args, &mut i, "--catalog-db")?))
            }
            "--data-dir" => {
                data_dir = Some(PathBuf::from(next_flag_value(args, &mut i, "--data-dir")?))
            }
            "--web-dir" => {
                web_dir = Some(PathBuf::from(next_flag_value(args, &mut i, "--web-dir")?))
            }
            other => return Err(format!("未知参数: {other}")),
        }
        i += 1;
    }

    let paths = Arc::new(resolve_serve_paths(db, catalog_db, data_dir, web_dir)?);
    let ready_paths = Arc::clone(&paths);
    serve_blocking(&host, port, paths, move |local_addr| {
        let ready = serde_json::json!({
            "ok": true,
            "listening": format!("http://{local_addr}"),
            "db": ready_paths.db_path,
            "catalog_db": ready_paths.catalog_db_path,
            "web_dir": ready_paths.web_dir,
        });
        println!("{ready}");
        let _ = io::stdout().flush();
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "--help" | "-h" | "help") {
        print_usage();
        std::process::exit(if args.is_empty() { 2 } else { 0 });
    }

    let res = match args[0].as_str() {
        "regulations" => cmd_regulations(&args[1..]),
        "source-docs" => cmd_source_docs(&args[1..]),
        "search-docs" => cmd_search_docs(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "serve" => cmd_serve(&args[1..]),
        other => Err(format!(
            "未知子命令 '{other}'，请使用 regulations / source-docs / search-docs / check / serve"
        )),
    };

    if let Err(err) = res {
        let payload = serde_json::json!({ "ok": false, "error": err });
        println!("{payload}");
        std::process::exit(1);
    }
}
