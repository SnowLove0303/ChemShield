//! Workspace-isolated enterprise non-CAS compliance document repository (`L3`).
//! Stores conflict minerals declarations, guarantee letters, customer specs, and other
//! non-CAS regulatory documents privately inside `<workspace_data_dir>/enterprise_docs/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use serde::{Deserialize, Serialize};

const INDEX_FILE_NAME: &str = "index.json";
const ATTACHMENTS_DIR_NAME: &str = "attachments";
const PREVIEW_CACHE_DIR_NAME: &str = ".preview_cache";
const MAX_IMPORT_BYTES: usize = 30 * 1024 * 1024; // 30 MiB per attachment
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static ID_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnterpriseDocRecord {
    pub id: String,
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub customer_or_market: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub effective_date: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub content_markdown: String,
    #[serde(default)]
    pub attachment_name: Option<String>,
    #[serde(default)]
    pub attachment_rel_path: Option<String>,
    #[serde(default)]
    pub attachment_size_bytes: Option<u64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnterpriseDocSummary {
    pub id: String,
    pub title: String,
    pub category: String,
    pub customer_or_market: Option<String>,
    pub version: Option<String>,
    pub effective_date: Option<String>,
    pub summary: Option<String>,
    pub attachment_name: Option<String>,
    pub attachment_size_bytes: Option<u64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnterpriseDocListResponse {
    pub items: Vec<EnterpriseDocSummary>,
    pub categories: Vec<String>,
    pub total_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveEnterpriseDocInput {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub customer_or_market: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub effective_date: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub content_markdown: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnterpriseDocAttachmentPayload {
    pub doc_id: String,
    pub file_name: String,
    pub effective_format: String,
    pub converted_from_doc: bool,
    pub mime_type: String,
    pub size_bytes: u64,
    pub content_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEnterpriseDocAttachmentInput {
    pub doc_id: String,
    pub content_base64: String,
    #[serde(default)]
    pub content_markdown: Option<String>,
    #[serde(default)]
    pub target_file_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportEnterpriseDocFileInput {
    pub file_name: String,
    pub content_base64: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub customer_or_market: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct EnterpriseDocIndex {
    #[serde(default = "default_schema_version")]
    schema_version: String,
    #[serde(default)]
    docs: Vec<EnterpriseDocRecord>,
}

fn default_schema_version() -> String {
    "1.0".to_owned()
}

fn docs_root(data_dir: &Path) -> PathBuf {
    data_dir.join("enterprise_docs")
}

fn index_path(data_dir: &Path) -> PathBuf {
    docs_root(data_dir).join(INDEX_FILE_NAME)
}

fn attachments_dir(data_dir: &Path) -> PathBuf {
    docs_root(data_dir).join(ATTACHMENTS_DIR_NAME)
}

fn now_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Convert UTC epoch seconds to simple YYYY-MM-DD HH:MM:SS (UTC+8 local-friendly display)
    let local_secs = secs + 8 * 3600;
    let days = (local_secs / 86400) as i64;
    let rem = local_secs % 86400;
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

fn next_doc_id() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("edoc-{ms}-{seq}")
}

fn normalize_opt(raw: &Option<String>) -> Option<String> {
    raw.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn sanitize_filename(raw: &str) -> String {
    let base = Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("document.bin")
        .trim();
    let cleaned: String = base
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "document.bin".to_owned()
    } else {
        cleaned
    }
}

fn load_index(data_dir: &Path) -> Result<EnterpriseDocIndex, String> {
    let path = index_path(data_dir);
    if !path.is_file() {
        return Ok(EnterpriseDocIndex {
            schema_version: default_schema_version(),
            docs: Vec::new(),
        });
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("读取企业法规库索引失败: {e}"))?;
    serde_json::from_str::<EnterpriseDocIndex>(&raw)
        .map_err(|e| format!("解析企业法规库索引失败: {e}"))
}

fn save_index(data_dir: &Path, idx: &EnterpriseDocIndex) -> Result<(), String> {
    let root = docs_root(data_dir);
    fs::create_dir_all(&root).map_err(|e| format!("创建企业法规库目录失败: {e}"))?;
    let path = index_path(data_dir);
    let tmp = root.join("index.json.tmp");
    let json = serde_json::to_string_pretty(idx)
        .map_err(|e| format!("序列化企业法规库索引失败: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("写入企业法规库临时索引失败: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("更新企业法规库索引失败: {e}"))?;
    Ok(())
}

fn to_summary(doc: &EnterpriseDocRecord) -> EnterpriseDocSummary {
    EnterpriseDocSummary {
        id: doc.id.clone(),
        title: doc.title.clone(),
        category: doc.category.clone(),
        customer_or_market: doc.customer_or_market.clone(),
        version: doc.version.clone(),
        effective_date: doc.effective_date.clone(),
        summary: doc.summary.clone(),
        attachment_name: doc.attachment_name.clone(),
        attachment_size_bytes: doc.attachment_size_bytes,
        updated_at: doc.updated_at.clone(),
    }
}

pub fn list_enterprise_docs(
    data_dir: &Path,
    category: Option<&str>,
    keyword: Option<&str>,
) -> Result<EnterpriseDocListResponse, String> {
    let idx = load_index(data_dir)?;
    let total_count = idx.docs.len();

    let mut categories: Vec<String> = Vec::new();
    for doc in &idx.docs {
        if !categories.iter().any(|c| c == &doc.category) {
            categories.push(doc.category.clone());
        }
    }
    categories.sort();

    let cat_filter = category.map(str::trim).filter(|s| !s.is_empty());
    let kw_filter = keyword
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);

    let mut items: Vec<EnterpriseDocSummary> = idx
        .docs
        .iter()
        .filter(|doc| {
            if let Some(cat) = cat_filter {
                if doc.category != cat {
                    return false;
                }
            }
            if let Some(ref kw) = kw_filter {
                let hay = format!(
                    "{}\n{}\n{}\n{}\n{}\n{}",
                    doc.title,
                    doc.category,
                    doc.customer_or_market.as_deref().unwrap_or(""),
                    doc.summary.as_deref().unwrap_or(""),
                    doc.attachment_name.as_deref().unwrap_or(""),
                    doc.content_markdown
                )
                .to_ascii_lowercase();
                if !hay.contains(kw) {
                    return false;
                }
            }
            true
        })
        .map(to_summary)
        .collect();

    items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.title.cmp(&b.title)));

    Ok(EnterpriseDocListResponse {
        items,
        categories,
        total_count,
    })
}

pub fn get_enterprise_doc(
    data_dir: &Path,
    doc_id: &str,
) -> Result<Option<EnterpriseDocRecord>, String> {
    let idx = load_index(data_dir)?;
    Ok(idx.docs.into_iter().find(|d| d.id == doc_id.trim()))
}

pub fn save_enterprise_doc(
    data_dir: &Path,
    input: SaveEnterpriseDocInput,
) -> Result<EnterpriseDocRecord, String> {
    let title = input.title.trim().to_owned();
    if title.is_empty() {
        return Err("文档标题不能为空".to_owned());
    }
    let category = input.category.trim().to_owned();
    let category = if category.is_empty() {
        "其他合规文件".to_owned()
    } else {
        category
    };

    let mut idx = load_index(data_dir)?;
    let now = now_timestamp();
    let target_id = normalize_opt(&input.id);

    if let Some(existing_id) = target_id {
        if let Some(doc) = idx.docs.iter_mut().find(|d| d.id == existing_id) {
            doc.title = title;
            doc.category = category;
            doc.customer_or_market = normalize_opt(&input.customer_or_market);
            doc.version = normalize_opt(&input.version);
            doc.effective_date = normalize_opt(&input.effective_date);
            doc.summary = normalize_opt(&input.summary);
            doc.content_markdown = input.content_markdown;
            doc.updated_at = now;
            let updated = doc.clone();
            save_index(data_dir, &idx)?;
            return Ok(updated);
        }
    }

    let created = EnterpriseDocRecord {
        id: next_doc_id(),
        title,
        category,
        customer_or_market: normalize_opt(&input.customer_or_market),
        version: normalize_opt(&input.version),
        effective_date: normalize_opt(&input.effective_date),
        summary: normalize_opt(&input.summary),
        content_markdown: input.content_markdown,
        attachment_name: None,
        attachment_rel_path: None,
        attachment_size_bytes: None,
        created_at: now.clone(),
        updated_at: now,
    };
    idx.docs.push(created.clone());
    save_index(data_dir, &idx)?;
    Ok(created)
}

pub fn import_enterprise_doc_file(
    data_dir: &Path,
    input: ImportEnterpriseDocFileInput,
) -> Result<EnterpriseDocRecord, String> {
    let safe_name = sanitize_filename(&input.file_name);
    let bytes = decode_base64(&input.content_base64)?;
    if bytes.is_empty() {
        return Err("导入的文件内容为空".to_owned());
    }
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err("单个附件不能超过 30 MB".to_owned());
    }

    let doc_id = next_doc_id();
    let att_dir = attachments_dir(data_dir);
    fs::create_dir_all(&att_dir).map_err(|e| format!("创建附件存储目录失败: {e}"))?;

    let stored_file_name = format!("{doc_id}_{safe_name}");
    let rel_path = format!("{ATTACHMENTS_DIR_NAME}/{stored_file_name}");
    let full_path = att_dir.join(&stored_file_name);
    fs::write(&full_path, &bytes).map_err(|e| format!("保存附件文件失败: {e}"))?;

    let title = Path::new(&safe_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&safe_name)
        .to_owned();

    let ext = Path::new(&safe_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let extracted_text = if matches!(ext.as_str(), "md" | "txt" | "csv" | "tsv" | "json") {
        String::from_utf8(bytes.clone()).unwrap_or_default()
    } else {
        String::new()
    };

    let category = normalize_opt(&input.category).unwrap_or_else(|| "其他合规文件".to_owned());
    let now = now_timestamp();
    let record = EnterpriseDocRecord {
        id: doc_id,
        title,
        category,
        customer_or_market: normalize_opt(&input.customer_or_market),
        version: normalize_opt(&input.version),
        effective_date: None,
        summary: Some(format!("已归档原件：{safe_name}")),
        content_markdown: extracted_text,
        attachment_name: Some(safe_name),
        attachment_rel_path: Some(rel_path),
        attachment_size_bytes: Some(bytes.len() as u64),
        created_at: now.clone(),
        updated_at: now,
    };

    let mut idx = load_index(data_dir)?;
    idx.docs.push(record.clone());
    save_index(data_dir, &idx)?;
    Ok(record)
}

pub fn delete_enterprise_doc(data_dir: &Path, doc_id: &str) -> Result<bool, String> {
    let mut idx = load_index(data_dir)?;
    let target = doc_id.trim();
    let Some(pos) = idx.docs.iter().position(|d| d.id == target) else {
        return Ok(false);
    };
    let removed = idx.docs.remove(pos);
    if let Some(rel) = removed.attachment_rel_path.as_deref() {
        let candidate = docs_root(data_dir).join(rel);
        if candidate.is_file() {
            let _ = fs::remove_file(&candidate);
        }
    }
    save_index(data_dir, &idx)?;
    Ok(true)
}

pub fn resolve_enterprise_doc_attachment_path(
    data_dir: &Path,
    doc_id: &str,
) -> Result<PathBuf, String> {
    let Some(doc) = get_enterprise_doc(data_dir, doc_id)? else {
        return Err("未找到指定企业法规文档".to_owned());
    };
    let Some(rel) = doc.attachment_rel_path.as_deref() else {
        return Err("该文档未绑定原始附件文件".to_owned());
    };
    if rel.contains("..") {
        return Err("非法附件路径".to_owned());
    }
    let full = docs_root(data_dir).join(rel);
    if !full.is_file() {
        return Err("附件文件不存在或已被移除".to_owned());
    }
    Ok(full)
}

fn infer_mime_type(file_name: &str) -> &'static str {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "doc" => "application/msword",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xls" => "application/vnd.ms-excel",
        "zip" => "application/zip",
        "md" => "text/markdown; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn infer_effective_format(file_name: &str) -> &'static str {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => "pdf",
        "docx" => "docx",
        "doc" => "doc",
        "xlsx" | "xls" | "csv" => "excel",
        "zip" => "zip",
        "md" | "txt" | "json" | "tsv" => "text",
        _ => "other",
    }
}

fn preview_cache_dir(data_dir: &Path) -> PathBuf {
    docs_root(data_dir).join(PREVIEW_CACHE_DIR_NAME)
}

fn clear_preview_cache_for_doc(data_dir: &Path, doc_id: &str) {
    let cache_dir = preview_cache_dir(data_dir);
    let prefix = format!("{doc_id}_");
    if let Ok(entries) = fs::read_dir(&cache_dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with(&prefix) {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }
}

fn run_hidden_command(program: &str, args: &[&str]) -> bool {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output().map(|out| out.status.success()).unwrap_or(false)
}

fn try_convert_legacy_doc_to_docx(src: &Path, cache_dst: &Path) -> Option<Vec<u8>> {
    if let Some(parent) = cache_dst.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp_dir = std::env::temp_dir().join(format!("chemshield-doc-conv-{}", next_doc_id()));
    if fs::create_dir_all(&tmp_dir).is_err() {
        return None;
    }

    // Tier 1a: LibreOffice headless conversion (fast, zero UI popups)
    let src_str = src.to_string_lossy().to_string();
    let tmp_str = tmp_dir.to_string_lossy().to_string();
    if run_hidden_command(
        "soffice",
        &["--headless", "--convert-to", "docx", "--outdir", &tmp_str, &src_str],
    ) {
        if let Ok(entries) = fs::read_dir(&tmp_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("docx"))
                    == Some(true)
                {
                    if let Ok(bytes) = fs::read(&p) {
                        if !bytes.is_empty() {
                            let _ = fs::write(cache_dst, &bytes);
                            let _ = fs::remove_dir_all(&tmp_dir);
                            return Some(bytes);
                        }
                    }
                }
            }
        }
    }

    // Tier 1b: Windows COM automation (Microsoft Word / WPS Writer)
    #[cfg(target_os = "windows")]
    {
        let out_docx = tmp_dir.join("converted.docx");
        let ps_src = src_str.replace('\'', "''");
        let ps_dst = out_docx.to_string_lossy().replace('\'', "''");
        let ps_script = format!(
            "$ErrorActionPreference='Stop'; \
             $src='{ps_src}'; $dst='{ps_dst}'; \
             foreach ($prog in @('Word.Application','KWPS.Application')) {{ \
               $app = $null; $doc = $null; \
               try {{ \
                 $app = New-Object -ComObject $prog; \
                 $app.Visible = $false; \
                 try {{ $app.DisplayAlerts = 0 }} catch {{}}; \
                 $doc = $app.Documents.Open($src, $false, $true); \
                 $doc.SaveAs2($dst, 16); \
                 $doc.Close($false); $app.Quit(); \
                 if (Test-Path $dst) {{ exit 0 }} \
               }} catch {{ \
                 if ($doc) {{ try {{ $doc.Close($false) }} catch {{}} }}; \
                 if ($app) {{ try {{ $app.Quit() }} catch {{}} }} \
               }} \
             }}; exit 1"
        );
        if run_hidden_command(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps_script],
        ) {
            if let Ok(bytes) = fs::read(&out_docx) {
                if !bytes.is_empty() {
                    let _ = fs::write(cache_dst, &bytes);
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return Some(bytes);
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&tmp_dir);
    None
}

fn extract_legacy_doc_fallback_text(bytes: &[u8]) -> String {
    // 1. RTF disguised as .doc
    if bytes.starts_with(b"{\\rtf") {
        let raw = String::from_utf8_lossy(bytes);
        let mut out = String::new();
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' | '}' => {}
                '\\' => {
                    if let Some(&next) = chars.peek() {
                        if next == '\'' {
                            let _ = chars.next();
                            let _ = chars.next();
                            let _ = chars.next();
                        } else if next == '\n' || next == '\r' {
                            let _ = chars.next();
                            out.push('\n');
                        } else {
                            let mut word = String::new();
                            while let Some(&ch) = chars.peek() {
                                if ch.is_ascii_alphabetic() {
                                    word.push(ch);
                                    chars.next();
                                } else {
                                    break;
                                }
                            }
                            while let Some(&ch) = chars.peek() {
                                if ch.is_ascii_digit() || ch == '-' {
                                    chars.next();
                                } else {
                                    break;
                                }
                            }
                            if chars.peek() == Some(&' ') {
                                chars.next();
                            }
                            if word == "par" || word == "line" {
                                out.push('\n');
                            }
                        }
                    }
                }
                _ => out.push(c),
            }
        }
        let trimmed = out.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }

    // 2. HTML disguised as .doc
    let sample_head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    if sample_head.contains("<html") || sample_head.contains("<body") || sample_head.contains("<!doctype") {
        let raw = String::from_utf8_lossy(bytes);
        let mut out = String::new();
        let mut in_tag = false;
        for ch in raw.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => {
                    in_tag = false;
                    out.push(' ');
                }
                _ if !in_tag => out.push(ch),
                _ => {}
            }
        }
        let cleaned = out
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !cleaned.is_empty() {
            return cleaned;
        }
    }

    // 3. OLE2 binary Word 97-2003: scan UTF-16LE readable runs (CJK + printable ASCII)
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i + 1 < bytes.len() {
        let code = u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let ch_opt = char::from_u32(u32::from(code));
        let is_good = match ch_opt {
            Some(c) if ('\u{4E00}'..='\u{9FFF}').contains(&c) => true,
            Some(c) if ('\u{3000}'..='\u{303F}').contains(&c) || ('\u{FF00}'..='\u{FFEF}').contains(&c) => true,
            Some(c) if c.is_ascii_graphic() || c == ' ' || c == '\t' => true,
            _ => false,
        };
        if is_good {
            if let Some(c) = ch_opt {
                current.push(c);
            }
        } else {
            let trimmed = current.trim();
            if trimmed.chars().count() >= 4
                && trimmed.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c) || c.is_ascii_alphabetic())
            {
                lines.push(trimmed.to_owned());
            }
            current.clear();
        }
        i += 2;
    }
    let trimmed = current.trim();
    if trimmed.chars().count() >= 4 {
        lines.push(trimmed.to_owned());
    }

    if lines.is_empty() {
        "未能提取旧版 .doc 文本，请点击右上角「打开原件」查阅。".to_owned()
    } else {
        lines.join("\n")
    }
}

pub fn read_enterprise_doc_attachment_base64(
    data_dir: &Path,
    doc_id: &str,
) -> Result<EnterpriseDocAttachmentPayload, String> {
    let Some(doc) = get_enterprise_doc(data_dir, doc_id)? else {
        return Err("未找到指定企业法规文档".to_owned());
    };
    let full = resolve_enterprise_doc_attachment_path(data_dir, doc_id)?;
    let bytes = fs::read(&full).map_err(|e| format!("读取附件内容失败: {e}"))?;
    let file_name = doc
        .attachment_name
        .unwrap_or_else(|| "document.bin".to_owned());
    let fmt = infer_effective_format(&file_name);

    if fmt == "doc" {
        // Tier 0: ZIP-backed .docx saved with .doc extension
        if bytes.starts_with(b"PK\x03\x04") {
            return Ok(EnterpriseDocAttachmentPayload {
                doc_id: doc.id,
                file_name,
                effective_format: "docx".to_owned(),
                converted_from_doc: true,
                mime_type: infer_mime_type("converted.docx").to_owned(),
                size_bytes: bytes.len() as u64,
                content_base64: encode_base64(&bytes),
            });
        }

        // Tier 1: Cached silent headless conversion (.doc -> .docx)
        let mtime_secs = fs::metadata(&full)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let cache_path = preview_cache_dir(data_dir)
            .join(format!("{}_{}_{}.docx", doc.id, bytes.len(), mtime_secs));
        if cache_path.is_file() {
            if let Ok(cached) = fs::read(&cache_path) {
                if !cached.is_empty() {
                    return Ok(EnterpriseDocAttachmentPayload {
                        doc_id: doc.id,
                        file_name,
                        effective_format: "docx".to_owned(),
                        converted_from_doc: true,
                        mime_type: infer_mime_type("converted.docx").to_owned(),
                        size_bytes: bytes.len() as u64,
                        content_base64: encode_base64(&cached),
                    });
                }
            }
        }
        if let Some(converted) = try_convert_legacy_doc_to_docx(&full, &cache_path) {
            return Ok(EnterpriseDocAttachmentPayload {
                doc_id: doc.id,
                file_name,
                effective_format: "docx".to_owned(),
                converted_from_doc: true,
                mime_type: infer_mime_type("converted.docx").to_owned(),
                size_bytes: bytes.len() as u64,
                content_base64: encode_base64(&converted),
            });
        }

        // Tier 2: Pure-Rust offline text extraction fallback (zero external dependencies)
        let extracted = extract_legacy_doc_fallback_text(&bytes);
        let text_bytes = extracted.into_bytes();
        return Ok(EnterpriseDocAttachmentPayload {
            doc_id: doc.id,
            file_name,
            effective_format: "text".to_owned(),
            converted_from_doc: true,
            mime_type: "text/plain; charset=utf-8".to_owned(),
            size_bytes: bytes.len() as u64,
            content_base64: encode_base64(&text_bytes),
        });
    }

    Ok(EnterpriseDocAttachmentPayload {
        doc_id: doc.id,
        effective_format: fmt.to_owned(),
        converted_from_doc: false,
        mime_type: infer_mime_type(&file_name).to_owned(),
        file_name,
        size_bytes: bytes.len() as u64,
        content_base64: encode_base64(&bytes),
    })
}

pub fn update_enterprise_doc_attachment_base64(
    data_dir: &Path,
    input: UpdateEnterpriseDocAttachmentInput,
) -> Result<EnterpriseDocRecord, String> {
    let bytes = decode_base64(&input.content_base64)?;
    if bytes.is_empty() {
        return Err("保存的附件内容不能为空".to_owned());
    }
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err("保存的附件不能超过 30 MB".to_owned());
    }

    let old_full = resolve_enterprise_doc_attachment_path(data_dir, &input.doc_id)?;
    let mut idx = load_index(data_dir)?;
    let target = input.doc_id.trim();
    let Some(doc) = idx.docs.iter_mut().find(|d| d.id == target) else {
        return Err("未找到指定企业法规文档索引".to_owned());
    };

    let desired_name = input
        .target_file_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(sanitize_filename);

    if let Some(new_name) = desired_name {
        if doc.attachment_name.as_deref() != Some(new_name.as_str()) {
            let att_dir = attachments_dir(data_dir);
            fs::create_dir_all(&att_dir).map_err(|e| format!("创建附件存储目录失败: {e}"))?;
            let stored_file_name = format!("{}_{}", doc.id, new_name);
            let new_full = att_dir.join(&stored_file_name);
            let tmp = new_full.with_extension("tmp_write");
            fs::write(&tmp, &bytes).map_err(|e| format!("写入附件临时文件失败: {e}"))?;
            fs::rename(&tmp, &new_full).map_err(|e| format!("升级写入附件原件失败: {e}"))?;
            if old_full != new_full && old_full.is_file() {
                let _ = fs::remove_file(&old_full);
            }
            doc.attachment_name = Some(new_name.clone());
            doc.attachment_rel_path = Some(format!("{ATTACHMENTS_DIR_NAME}/{stored_file_name}"));
            if doc
                .summary
                .as_deref()
                .map(|s| s.starts_with("已归档原件："))
                .unwrap_or(false)
            {
                doc.summary = None;
            }
        } else {
            let tmp = old_full.with_extension("tmp_write");
            fs::write(&tmp, &bytes).map_err(|e| format!("写入附件临时文件失败: {e}"))?;
            fs::rename(&tmp, &old_full).map_err(|e| format!("更新附件原件失败: {e}"))?;
        }
    } else {
        let tmp = old_full.with_extension("tmp_write");
        fs::write(&tmp, &bytes).map_err(|e| format!("写入附件临时文件失败: {e}"))?;
        fs::rename(&tmp, &old_full).map_err(|e| format!("更新附件原件失败: {e}"))?;
    }

    clear_preview_cache_for_doc(data_dir, &doc.id);
    doc.attachment_size_bytes = Some(bytes.len() as u64);
    if let Some(md) = input.content_markdown {
        doc.content_markdown = md;
    }
    doc.updated_at = now_timestamp();
    let updated = doc.clone();
    save_index(data_dir, &idx)?;
    Ok(updated)
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        let n = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < bytes.len() {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for b in input.bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("附件 Base64 编码包含非法字符".to_owned()),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enterprise_docs_crud_import_filter_and_delete_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("chemshield-edoc-test-{}", next_doc_id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).expect("mkdir");

        // 1. Create text document
        let doc = save_enterprise_doc(
            &tmp,
            SaveEnterpriseDocInput {
                id: None,
                title: "无冲突矿产保证书（2026）".into(),
                category: "冲突矿产".into(),
                customer_or_market: Some("全球电子供应链".into()),
                version: Some("2026 版".into()),
                effective_date: Some("2026-01-01".into()),
                summary: Some("声明产品不含刚果金冲突地区 3TG 矿产".into()),
                content_markdown: "本公司承诺不使用冲突地区来源的锡、钽、钨、金。".into(),
            },
        )
        .expect("create doc");

        // 2. Import markdown file via base64
        let imported = import_enterprise_doc_file(
            &tmp,
            ImportEnterpriseDocFileInput {
                file_name: "不含有害物质保证书.md".into(),
                content_base64: "5LiN5ZCr5pyJ5a6z54mp6LSo5L+d6K+B5Lmm".into(), // "不含有害物质保证书"
                category: Some("保证书与声明".into()),
                customer_or_market: Some("通用客户".into()),
                version: Some("v1.0".into()),
            },
        )
        .expect("import file");
        assert_eq!(imported.content_markdown, "不含有害物质保证书");
        let att_path = resolve_enterprise_doc_attachment_path(&tmp, &imported.id).expect("att");
        assert!(att_path.is_file());

        // 2b. Read & write-back attachment base64 roundtrip
        let read_back = read_enterprise_doc_attachment_base64(&tmp, &imported.id).expect("read b64");
        assert_eq!(read_back.file_name, "不含有害物质保证书.md");
        assert_eq!(decode_base64(&read_back.content_base64).expect("dec"), "不含有害物质保证书".as_bytes());
        let updated_att = update_enterprise_doc_attachment_base64(
            &tmp,
            UpdateEnterpriseDocAttachmentInput {
                doc_id: imported.id.clone(),
                content_base64: encode_base64("修订版保证书".as_bytes()),
                content_markdown: Some("修订版保证书".into()),
                target_file_name: None,
            },
        )
        .expect("update att");
        assert_eq!(updated_att.content_markdown, "修订版保证书");

        // 2c. Legacy .doc fallback extraction (RTF + binary) & upgrade to .docx on save
        let rtf_doc = import_enterprise_doc_file(
            &tmp,
            ImportEnterpriseDocFileInput {
                file_name: "旧版声明.doc".into(),
                content_base64: encode_base64(b"{\\rtf1\\ansi Hello Compliance\\par Line 2}"),
                category: Some("保证书与声明".into()),
                customer_or_market: None,
                version: None,
            },
        )
        .expect("import legacy doc");
        let rtf_preview = read_enterprise_doc_attachment_base64(&tmp, &rtf_doc.id).expect("preview doc");
        assert!(rtf_preview.converted_from_doc);
        assert!(matches!(rtf_preview.effective_format.as_str(), "docx" | "text"));
        let upgraded = update_enterprise_doc_attachment_base64(
            &tmp,
            UpdateEnterpriseDocAttachmentInput {
                doc_id: rtf_doc.id.clone(),
                content_base64: encode_base64(b"PK\x03\x04upgraded-docx-bytes"),
                content_markdown: Some("升级后的正文".into()),
                target_file_name: Some("旧版声明.docx".into()),
            },
        )
        .expect("upgrade doc");
        assert_eq!(upgraded.attachment_name.as_deref(), Some("旧版声明.docx"));
        assert!(delete_enterprise_doc(&tmp, &rtf_doc.id).expect("delete rtf doc"));

        // 3. Filter by category & keyword
        let list_all = list_enterprise_docs(&tmp, None, None).expect("list all");
        assert_eq!(list_all.total_count, 2);
        assert_eq!(list_all.categories.len(), 2);

        let list_3tg = list_enterprise_docs(&tmp, Some("冲突矿产"), Some("锡、钽")).expect("filter");
        assert_eq!(list_3tg.items.len(), 1);
        assert_eq!(list_3tg.items[0].id, doc.id);

        // 4. Update existing doc
        let updated = save_enterprise_doc(
            &tmp,
            SaveEnterpriseDocInput {
                id: Some(doc.id.clone()),
                title: "无冲突矿产保证书（2026修订）".into(),
                category: "冲突矿产".into(),
                customer_or_market: Some("全球电子供应链".into()),
                version: Some("2026.2".into()),
                effective_date: Some("2026-06-01".into()),
                summary: None,
                content_markdown: "更新后的 3TG 承诺条款".into(),
            },
        )
        .expect("update doc");
        assert_eq!(updated.id, doc.id);
        assert_eq!(updated.version.as_deref(), Some("2026.2"));

        // 5. Delete imported doc & verify attachment removed
        assert!(delete_enterprise_doc(&tmp, &imported.id).expect("delete"));
        assert!(!att_path.exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
