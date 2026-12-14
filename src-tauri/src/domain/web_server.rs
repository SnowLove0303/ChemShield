//! Shared HTTP REST compliance screening & static Web SPA server (`L3`).
//! Reused identically by `chemshield_api serve` CLI and Desktop Settings Web launcher.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::core::cas::{validate_cas_batch_with_tokens, CasInputRow};
use crate::domain::report_service::{
    execute_compliance_check_request, list_available_regulations_with_facets, ComplianceCheckRequest,
};
use crate::domain::undisclosed_tokens::get_undisclosed_cas_tokens;
use crate::infra::db::{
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
pub struct WebServerPaths {
    pub db_path: PathBuf,
    pub catalog_db_path: Option<PathBuf>,
    pub web_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebServerStatus {
    pub running: bool,
    pub host: String,
    pub port: u16,
    pub allow_lan: bool,
    pub local_url: Option<String>,
    pub lan_url: Option<String>,
    pub web_dir_ready: bool,
    pub web_dir_path: Option<String>,
    pub data_dir: String,
    pub last_error: Option<String>,
}

struct RunningWebInstance {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
    host: String,
    port: u16,
    allow_lan: bool,
    local_url: String,
    lan_url: Option<String>,
}

impl RunningWebInstance {
    fn shutdown(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

pub struct WebServerController {
    running: Option<RunningWebInstance>,
    preferred_port: u16,
    preferred_allow_lan: bool,
    last_error: Option<String>,
}

impl Default for WebServerController {
    fn default() -> Self {
        Self {
            running: None,
            preferred_port: 18080,
            preferred_allow_lan: true,
            last_error: None,
        }
    }
}

impl Drop for WebServerController {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

impl WebServerController {
    fn stop_inner(&mut self) {
        if let Some(mut instance) = self.running.take() {
            instance.shutdown();
        }
    }

    pub fn stop(&mut self, web_dir: Option<&Path>, data_dir: &Path) -> WebServerStatus {
        self.stop_inner();
        self.last_error = None;
        self.status(web_dir, data_dir)
    }

    pub fn status(&self, web_dir: Option<&Path>, data_dir: &Path) -> WebServerStatus {
        let web_dir_ready = web_dir.is_some_and(|p| p.join("index.html").is_file());
        let web_dir_path = web_dir.map(|p| p.to_string_lossy().into_owned());
        if let Some(inst) = &self.running {
            WebServerStatus {
                running: true,
                host: inst.host.clone(),
                port: inst.port,
                allow_lan: inst.allow_lan,
                local_url: Some(inst.local_url.clone()),
                lan_url: inst.lan_url.clone(),
                web_dir_ready,
                web_dir_path,
                data_dir: data_dir.to_string_lossy().into_owned(),
                last_error: None,
            }
        } else {
            let host = if self.preferred_allow_lan {
                "0.0.0.0".to_owned()
            } else {
                "127.0.0.1".to_owned()
            };
            WebServerStatus {
                running: false,
                host,
                port: self.preferred_port,
                allow_lan: self.preferred_allow_lan,
                local_url: None,
                lan_url: None,
                web_dir_ready,
                web_dir_path,
                data_dir: data_dir.to_string_lossy().into_owned(),
                last_error: self.last_error.clone(),
            }
        }
    }

    pub fn start(
        &mut self,
        port: u16,
        allow_lan: bool,
        mut paths: WebServerPaths,
        data_dir: &Path,
    ) -> Result<WebServerStatus, String> {
        if port != 0 && port < 1024 {
            let msg = "请使用 1024 至 65535 之间的端口号".to_owned();
            self.last_error = Some(msg.clone());
            return Err(msg);
        }
        let Some(web_dir_raw) = paths.web_dir.as_ref().filter(|d| d.join("index.html").is_file())
        else {
            let msg = "未找到 Web 前端静态资源目录（web/ 或 dist-web/），请确认程序文件完整".to_owned();
            self.last_error = Some(msg.clone());
            return Err(msg);
        };
        let web_dir_copy = fs::canonicalize(web_dir_raw).unwrap_or_else(|_| web_dir_raw.clone());
        paths.web_dir = Some(web_dir_copy.clone());

        self.stop_inner();
        self.preferred_port = if port == 0 { 18080 } else { port };
        self.preferred_allow_lan = allow_lan;

        let bind_host = if allow_lan { "0.0.0.0" } else { "127.0.0.1" };
        let listener = TcpListener::bind((bind_host, port)).map_err(|err| {
            let msg = format!("端口 {port} 绑定失败（可能已被其他程序占用）：{err}");
            self.last_error = Some(msg.clone());
            msg
        })?;
        listener.set_nonblocking(true).map_err(|err| {
            let msg = format!("设置服务监听非阻塞模式失败: {err}");
            self.last_error = Some(msg.clone());
            msg
        })?;
        let actual_port = listener
            .local_addr()
            .map_err(|err| format!("读取监听端口失败: {err}"))?
            .port();

        let local_url = format!("http://127.0.0.1:{actual_port}");
        let lan_url = if allow_lan {
            detect_lan_ipv4().map(|ip| format!("http://{ip}:{actual_port}"))
        } else {
            None
        };

        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_worker = Arc::clone(&stop_flag);
        let shared_paths = Arc::new(paths);

        let join_handle = thread::Builder::new()
            .name("chemshield-web-server".to_owned())
            .spawn(move || {
                while !stop_worker.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = stream.set_nonblocking(false);
                            let req_paths = Arc::clone(&shared_paths);
                            thread::spawn(move || {
                                let _ = handle_http_connection(stream, &req_paths);
                            });
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(40));
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|err| format!("启动 Web 服务线程失败: {err}"))?;

        self.last_error = None;
        self.running = Some(RunningWebInstance {
            stop_flag,
            join_handle: Some(join_handle),
            host: bind_host.to_owned(),
            port: actual_port,
            allow_lan,
            local_url,
            lan_url,
        });
        Ok(self.status(Some(&web_dir_copy), data_dir))
    }
}

/// Discovers static Web SPA directory (`index.html`) across resource, exe, and workspace roots.
pub fn resolve_web_dist_dir(extra_roots: &[PathBuf]) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = extra_roots.to_vec();
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(exe_dir.join("web"));
            candidates.push(exe_dir.join("dist-web"));
            if let Some(parent) = exe_dir.parent() {
                candidates.push(parent.join("web"));
                candidates.push(parent.join("dist-web"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("dist-web"));
        candidates.push(cwd.join("web"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("dist-web"));
            candidates.push(parent.join("web"));
        }
    }

    for dir in candidates {
        if dir.join("index.html").is_file() {
            if let Ok(canon) = fs::canonicalize(&dir) {
                return Some(canon);
            }
        }
    }
    None
}

/// Non-packet UDP socket probe returning the active local IPv4 address for LAN sharing.
pub fn detect_lan_ipv4() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if !v4.is_loopback() && !v4.is_unspecified() && !v4.is_link_local() => {
            Some(v4.to_string())
        }
        _ => None,
    }
}

pub fn serve_blocking(
    host: &str,
    port: u16,
    paths: Arc<WebServerPaths>,
    on_listening: impl FnOnce(SocketAddr),
) -> Result<(), String> {
    let listener = TcpListener::bind((host, port))
        .map_err(|e| format!("绑定 HTTP 端口 {host}:{port} 失败: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("获取监听地址失败: {e}"))?;
    on_listening(local_addr);

    for stream_res in listener.incoming() {
        match stream_res {
            Ok(stream) => {
                let shared = Arc::clone(&paths);
                thread::spawn(move || {
                    let _ = handle_http_connection(stream, &shared);
                });
            }
            Err(err) => {
                eprintln!("HTTP accept error: {err}");
            }
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct ApiErrorBody<'a> {
    ok: bool,
    error: &'a str,
}

#[derive(Debug, Deserialize)]
struct ValidateCasRequest {
    rows: Vec<CasInputRow>,
}

#[derive(Debug, Deserialize)]
struct ResolveCasNamesRequest {
    cas_numbers: Vec<String>,
}

pub fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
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

fn respond_json<T: Serialize>(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    payload: &T,
) -> io::Result<()> {
    match serde_json::to_vec(payload) {
        Ok(body) => write_http_response(stream, status, reason, &body),
        Err(_) => write_http_response(
            stream,
            500,
            "Internal Server Error",
            r#"{"ok":false,"error":"JSON 序列化失败"}"#.as_bytes(),
        ),
    }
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

    let Ok(canonical_web_dir) = fs::canonicalize(web_dir) else {
        return Ok(false);
    };
    let rel_path = if trimmed.is_empty() { "index.html" } else { trimmed };
    let candidate = canonical_web_dir.join(rel_path);
    let target = match fs::canonicalize(&candidate) {
        Ok(canon) if canon.starts_with(&canonical_web_dir) && canon.is_file() => canon,
        _ => {
            let has_extension = Path::new(rel_path).extension().is_some();
            if has_extension {
                respond_error(stream, 404, "Not Found", "静态资源不存在")?;
                return Ok(true);
            }
            let fallback = canonical_web_dir.join("index.html");
            match fs::canonicalize(&fallback) {
                Ok(canon) if canon.starts_with(&canonical_web_dir) && canon.is_file() => canon,
                _ => return Ok(false),
            }
        }
    };

    let bytes = match fs::read(&target) {
        Ok(b) => b,
        Err(err) => {
            respond_error(
                stream,
                500,
                "Internal Server Error",
                &format!("读取静态资源失败: {err}"),
            )?;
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

pub fn handle_http_connection(mut stream: TcpStream, paths: &WebServerPaths) -> io::Result<()> {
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
