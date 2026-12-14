use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use serde::{Deserialize, Serialize};

use universal_compliance_shell_lib::core::cas::{validate_cas_batch_with_tokens, CasInputRow};
use universal_compliance_shell_lib::domain::bootstrap::ensure_general_databases_seeded;
use universal_compliance_shell_lib::domain::report_service::{
    execute_compliance_check_request, list_available_regulations,
    list_available_regulations_with_facets, ComplianceCheckRequest,
};
use universal_compliance_shell_lib::domain::undisclosed_tokens::get_undisclosed_cas_tokens;
use universal_compliance_shell_lib::infra::db::{
    catalog::{open_and_init_catalog, resolve_cas_metadata_combined},
    open_and_init,
    repo::{get_regulation_source_docs_by_code, search_regulation_source_docs},
};

const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;
const API_VERSION: &str = env!("CARGO_PKG_VERSION");

const STATIC_MIME_TYPES: &[(&str, &str)] = &[
    ("html", "text/html; charset=utf-8"),
    ("js", "application/javascript; charset=utf-8"),
    ("mjs", "application/javascript; charset=utf-8"),
    ("css", "text/css; charset=utf-8"),
    ("json", "application/json; charset=utf-8"),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("ico", "image/x-icon"),
    ("woff", "font/woff"),
    ("woff2", "font/woff2"),
    ("wasm", "application/wasm"),
    ("txt", "text/plain; charset=utf-8"),
];

#[derive(Debug, Clone)]
struct DbPaths {
    db_path: PathBuf,
    catalog_db_path: Option<PathBuf>,
    web_dir: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct ValidateCasRequest {
    rows: Vec<CasInputRow>,
}

#[derive(Debug, Deserialize)]
struct ResolveCasNamesRequest {
    cas_numbers: Vec<String>,
}

#[derive(Serialize)]
struct ApiErrorBody<'a> {
    ok: bool,
    error: &'a str,
}

fn discover_db_paths(
    explicit_db: Option<PathBuf>,
    explicit_catalog: Option<PathBuf>,
) -> Result<DbPaths, String> {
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

    Ok(DbPaths {
        db_path,
        catalog_db_path,
        web_dir: None,
    })
}

fn resolve_serve_paths(
    explicit_db: Option<PathBuf>,
    explicit_catalog: Option<PathBuf>,
    explicit_data_dir: Option<PathBuf>,
    explicit_web_dir: Option<PathBuf>,
) -> Result<DbPaths, String> {
    let data_dir = explicit_data_dir
        .or_else(|| env::var_os("CHEMSHIELD_WEB_DATA_DIR").map(PathBuf::from));

    let mut resolved = if let Some(dir) = data_dir.filter(|_| explicit_db.is_none()) {
        let (db_path, catalog_db_path) = ensure_general_databases_seeded(&dir, &[])?;
        DbPaths {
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
        DbPaths {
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
        if !raw_web.is_dir() {
            return Err(format!("指定的 Web 静态目录不存在: {}", raw_web.display()));
        }
        let canon = fs::canonicalize(&raw_web)
            .map_err(|e| format!("无法规范化 Web 静态目录 {}: {e}", raw_web.display()))?;
        resolved.web_dir = Some(canon);
    }

    Ok(resolved)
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

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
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
    let listener = TcpListener::bind((host.as_str(), port))
        .map_err(|e| format!("绑定 HTTP 端口 {host}:{port} 失败: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("获取监听地址失败: {e}"))?;

    let ready = serde_json::json!({
        "ok": true,
        "listening": format!("http://{local_addr}"),
        "db": paths.db_path,
        "catalog_db": paths.catalog_db_path,
        "web_dir": paths.web_dir,
    });
    println!("{ready}");
    let _ = io::stdout().flush();

    for stream_res in listener.incoming() {
        match stream_res {
            Ok(stream) => {
                let shared = Arc::clone(&paths);
                thread::spawn(move || {
                    let _ = handle_connection(stream, &shared);
                });
            }
            Err(err) => {
                eprintln!("HTTP accept error: {err}");
            }
        }
    }
    Ok(())
}

fn write_http_bytes_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    cache_control: &str,
    body: &[u8],
) -> io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Cache-Control: {cache_control}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    body: &[u8],
) -> io::Result<()> {
    write_http_bytes_response(
        stream,
        status,
        reason,
        "application/json; charset=utf-8",
        "no-store",
        body,
    )
}

fn content_type_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    STATIC_MIME_TYPES
        .iter()
        .find(|(k, _)| *k == ext)
        .map(|(_, mime)| *mime)
        .unwrap_or("application/octet-stream")
}

fn try_serve_static_asset(
    stream: &mut TcpStream,
    web_dir: &Path,
    request_path: &str,
) -> io::Result<bool> {
    if request_path.starts_with("/api/") || request_path == "/api" {
        return Ok(false);
    }
    let decoded = decode_query_component(request_path);
    let trimmed = decoded.trim_start_matches('/');
    if trimmed.contains('\\') || trimmed.split('/').any(|seg| seg == "..") {
        respond_error(stream, 403, "Forbidden", "非法静态资源路径")?;
        return Ok(true);
    }

    let rel_path = if trimmed.is_empty() { "index.html" } else { trimmed };
    let candidate = web_dir.join(rel_path);
    let target = match fs::canonicalize(&candidate) {
        Ok(canon) if canon.starts_with(web_dir) && canon.is_file() => canon,
        _ => {
            // Extensionless SPA route fallback to index.html; missing static asset returns 404
            let has_extension = Path::new(rel_path).extension().is_some();
            if has_extension {
                respond_error(stream, 404, "Not Found", "静态资源不存在")?;
                return Ok(true);
            }
            let fallback = web_dir.join("index.html");
            match fs::canonicalize(&fallback) {
                Ok(canon) if canon.starts_with(web_dir) && canon.is_file() => canon,
                _ => return Ok(false),
            }
        }
    };

    let bytes = match fs::read(&target) {
        Ok(b) => b,
        Err(err) => {
            respond_error(stream, 500, "Internal Server Error", &format!("读取静态资源失败: {err}"))?;
            return Ok(true);
        }
    };
    let mime = content_type_for_path(&target);
    let cache_ctrl = if rel_path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    write_http_bytes_response(stream, 200, "OK", mime, cache_ctrl, &bytes)?;
    Ok(true)
}

fn respond_json<T: Serialize>(stream: &mut TcpStream, status: u16, reason: &str, payload: &T) -> io::Result<()> {
    let body = serde_json::to_vec(payload).unwrap_or_else(|_| b"{\"ok\":false}".to_vec());
    write_http_response(stream, status, reason, &body)
}

fn respond_error(stream: &mut TcpStream, status: u16, reason: &str, msg: &str) -> io::Result<()> {
    respond_json(
        stream,
        status,
        reason,
        &ApiErrorBody {
            ok: false,
            error: msg,
        },
    )
}

fn decode_query_component(raw: &str) -> String {
    let plus_fixed = raw.replace('+', " ");
    let bytes = plus_fixed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query_params(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let mut parts = pair.splitn(2, '=');
            let k = decode_query_component(parts.next().unwrap_or(""));
            let v = decode_query_component(parts.next().unwrap_or(""));
            (k, v)
        })
        .collect()
}

fn handle_connection(mut stream: TcpStream, paths: &DbPaths) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return respond_error(&mut stream, 400, "Bad Request", "无效的 HTTP 请求行");
    }
    let method = parts[0];
    let target = parts[1];

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > MAX_HTTP_BODY_BYTES {
        return respond_error(&mut stream, 413, "Payload Too Large", "请求体超过 4 MiB 上限");
    }

    let mut body_buf = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body_buf)?;
    }

    if method == "OPTIONS" {
        return write_http_response(&mut stream, 204, "No Content", &[]);
    }

    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match (method, path) {
        ("GET", "/api/health") => respond_json(
            &mut stream,
            200,
            "OK",
            &serde_json::json!({
                "ok": true,
                "service": "chemshield_api",
                "version": API_VERSION,
            }),
        ),
        ("GET", "/api/regulations") => {
            let params = parse_query_params(query);
            let mut countries = Vec::new();
            let mut industries = Vec::new();
            let mut keyword: Option<String> = None;
            for (k, v) in params {
                match k.as_str() {
                    "country" => countries.extend(split_csv(&v)),
                    "industry" => industries.extend(split_csv(&v)),
                    "q" | "keyword" if !v.trim().is_empty() => keyword = Some(v),
                    _ => {}
                }
            }
            let c_refs: Vec<&str> = countries.iter().map(String::as_str).collect();
            let i_refs: Vec<&str> = industries.iter().map(String::as_str).collect();
            match list_available_regulations_with_facets(
                &paths.db_path,
                &c_refs,
                &i_refs,
                keyword.as_deref(),
            ) {
                Ok((regs, facets)) => respond_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({
                        "ok": true,
                        "count": regs.len(),
                        "regulations": regs,
                        "facets": facets,
                    }),
                ),
                Err(err) => respond_error(&mut stream, 500, "Internal Server Error", &err),
            }
        }
        ("POST", "/api/cas/validate") => {
            let body_str = match std::str::from_utf8(&body_buf) {
                Ok(s) => s,
                Err(_) => return respond_error(&mut stream, 400, "Bad Request", "请求体必须为 UTF-8"),
            };
            let req: ValidateCasRequest = match serde_json::from_str(body_str) {
                Ok(r) => r,
                Err(e) => {
                    return respond_error(
                        &mut stream,
                        400,
                        "Bad Request",
                        &format!("请求 JSON 格式错误: {e}"),
                    )
                }
            };
            let validation =
                validate_cas_batch_with_tokens(&req.rows, get_undisclosed_cas_tokens());
            respond_json(
                &mut stream,
                200,
                "OK",
                &serde_json::json!({
                    "ok": true,
                    "validation": validation,
                }),
            )
        }
        ("POST", "/api/cas/resolve-names") => {
            let body_str = match std::str::from_utf8(&body_buf) {
                Ok(s) => s,
                Err(_) => return respond_error(&mut stream, 400, "Bad Request", "请求体必须为 UTF-8"),
            };
            let req: ResolveCasNamesRequest = match serde_json::from_str(body_str) {
                Ok(r) => r,
                Err(e) => {
                    return respond_error(
                        &mut stream,
                        400,
                        "Bad Request",
                        &format!("请求 JSON 格式错误: {e}"),
                    )
                }
            };
            let conn = match open_and_init(&paths.db_path) {
                Ok(c) => c,
                Err(err) => {
                    return respond_error(&mut stream, 500, "Internal Server Error", &err.to_string())
                }
            };
            let cat_conn = paths
                .catalog_db_path
                .as_deref()
                .filter(|p| p.is_file())
                .and_then(|p| open_and_init_catalog(p).ok());
            match resolve_cas_metadata_combined(&conn, cat_conn.as_ref(), &req.cas_numbers) {
                Ok(names) => respond_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({
                        "ok": true,
                        "names": names,
                    }),
                ),
                Err(err) => respond_error(&mut stream, 500, "Internal Server Error", &err.to_string()),
            }
        }
        ("GET", "/api/source-docs") => {
            let params = parse_query_params(query);
            let code = params
                .into_iter()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v)
                .unwrap_or_default();
            if code.trim().is_empty() {
                return respond_error(&mut stream, 400, "Bad Request", "缺少 query 参数 code");
            }
            match open_and_init(&paths.db_path)
                .and_then(|conn| get_regulation_source_docs_by_code(&conn, &code))
            {
                Ok(docs) => respond_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({
                        "ok": true,
                        "code": code,
                        "count": docs.len(),
                        "source_documents": docs,
                    }),
                ),
                Err(err) => respond_error(&mut stream, 500, "Internal Server Error", &err.to_string()),
            }
        }
        ("GET", "/api/source-docs/search") => {
            let params = parse_query_params(query);
            let mut q = String::new();
            let mut code: Option<String> = None;
            let mut limit: usize = 10;
            for (k, v) in params {
                match k.as_str() {
                    "q" | "query" => q = v,
                    "code" if !v.trim().is_empty() => code = Some(v),
                    "limit" => {
                        if let Ok(parsed) = v.parse::<usize>() {
                            limit = parsed.clamp(1, 50);
                        }
                    }
                    _ => {}
                }
            }
            if q.trim().is_empty() {
                return respond_error(&mut stream, 400, "Bad Request", "缺少 query 参数 q");
            }
            match open_and_init(&paths.db_path)
                .and_then(|conn| search_regulation_source_docs(&conn, &q, code.as_deref(), limit))
            {
                Ok(hits) => respond_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({
                        "ok": true,
                        "query": q,
                        "count": hits.len(),
                        "hits": hits,
                    }),
                ),
                Err(err) => respond_error(&mut stream, 500, "Internal Server Error", &err.to_string()),
            }
        }
        ("POST", "/api/check") => {
            let body_str = match std::str::from_utf8(&body_buf) {
                Ok(s) => s,
                Err(_) => return respond_error(&mut stream, 400, "Bad Request", "请求体必须为 UTF-8"),
            };
            let req: ComplianceCheckRequest = match serde_json::from_str(body_str) {
                Ok(r) => r,
                Err(e) => {
                    return respond_error(
                        &mut stream,
                        400,
                        "Bad Request",
                        &format!("请求 JSON 格式错误: {e}"),
                    )
                }
            };
            match execute_compliance_check_request(
                &paths.db_path,
                paths.catalog_db_path.as_deref(),
                &req,
            ) {
                Ok(report) => respond_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({
                        "ok": true,
                        "report": report,
                    }),
                ),
                Err(err) => respond_error(&mut stream, 400, "Bad Request", &err),
            }
        }
        _ => {
            if method == "GET" {
                if let Some(web_dir) = paths.web_dir.as_deref() {
                    if try_serve_static_asset(&mut stream, web_dir, path)? {
                        return Ok(());
                    }
                }
            }
            respond_error(&mut stream, 404, "Not Found", "未知的 API 路径")
        }
    }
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
