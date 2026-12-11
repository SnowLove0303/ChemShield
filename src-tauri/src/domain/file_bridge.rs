//! L3/L4 desktop file bridge for reading dropped SDS/BOM files and writing exported
//! Excel (.xlsx) and headless-rendered A4 PDF (.pdf) compliance reports.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::domain::enterprise_docs::{decode_base64, encode_base64};

const MAX_READ_BYTES: usize = 30 * 1024 * 1024;
const MAX_BATCH_FILES: usize = 20;
const ALLOWED_DROP_EXTENSIONS: &[&str] = &[
    "pdf", "xlsx", "xls", "csv", "tsv", "docx", "doc", "txt", "md",
];

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DroppedFilePayload {
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub content_base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadDroppedFilesResult {
    pub files: Vec<DroppedFilePayload>,
    pub rejected: Vec<String>,
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn next_temp_dir(prefix: &str) -> Result<TempDirGuard, String> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("{prefix}-{ts}-{seq}"));
    fs::create_dir_all(&dir).map_err(|e| format!("创建临时导出目录失败: {e}"))?;
    Ok(TempDirGuard(dir))
}

fn is_supported_drop_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ALLOWED_DROP_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn read_local_files_for_cas_parse(
    paths: &[String],
) -> Result<ReadDroppedFilesResult, String> {
    if paths.is_empty() {
        return Err("未接收到待识别的本地文件".to_owned());
    }
    let mut files = Vec::new();
    let mut rejected = Vec::new();

    for raw_path in paths.iter().take(MAX_BATCH_FILES) {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() {
            continue;
        }
        let path = PathBuf::from(trimmed);
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(trimmed)
            .to_owned();

        if !path.is_file() {
            rejected.push(format!("{file_name}（非有效文件或为文件夹）"));
            continue;
        }
        if !is_supported_drop_ext(&path) {
            rejected.push(format!("{file_name}（不支持的文件类型）"));
            continue;
        }
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                rejected.push(format!("{file_name}（读取属性失败: {e}）"));
                continue;
            }
        };
        if meta.len() == 0 {
            rejected.push(format!("{file_name}（文件内容为空）"));
            continue;
        }
        if meta.len() > MAX_READ_BYTES as u64 {
            rejected.push(format!("{file_name}（超过 30 MB 限制）"));
            continue;
        }
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                rejected.push(format!("{file_name}（读取失败: {e}）"));
                continue;
            }
        };
        files.push(DroppedFilePayload {
            file_name,
            path: path.to_string_lossy().into_owned(),
            size_bytes: bytes.len() as u64,
            content_base64: encode_base64(&bytes),
        });
    }

    if paths.len() > MAX_BATCH_FILES {
        rejected.push(format!(
            "单次最多同时导入 {MAX_BATCH_FILES} 个文件，超出部分已忽略"
        ));
    }

    Ok(ReadDroppedFilesResult { files, rejected })
}

fn atomic_write_bytes(target_path: &Path, bytes: &[u8]) -> Result<String, String> {
    if let Some(parent) = target_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("创建导出目录失败: {e}"))?;
        }
    }
    let tmp_name = format!(
        ".{}.tmp_{}",
        target_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("export"),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let tmp_path = target_path.with_file_name(tmp_name);
    if let Err(e) = fs::write(&tmp_path, bytes) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("写入导出临时文件失败: {e}"));
    }
    if let Err(e) = fs::rename(&tmp_path, target_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("保存导出文件失败: {e}"));
    }
    Ok(target_path.to_string_lossy().into_owned())
}

pub fn write_binary_export_file(target_path: &str, content_base64: &str) -> Result<String, String> {
    let trimmed = target_path.trim();
    if trimmed.is_empty() {
        return Err("导出路径不能为空".to_owned());
    }
    let bytes = decode_base64(content_base64)?;
    if bytes.is_empty() {
        return Err("导出文件内容不能为空".to_owned());
    }
    atomic_write_bytes(Path::new(trimmed), &bytes)
}

fn encode_file_uri_path(raw_path: &str) -> String {
    let mut out = String::with_capacity(raw_path.len() + 16);
    for byte in raw_path.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                out.push(*byte as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

pub fn path_to_file_uri(path: &Path) -> String {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = abs.to_string_lossy().replace('\\', "/");
    if let Some(unc) = raw.strip_prefix("//?/UNC/") {
        return format!("file://{}", encode_file_uri_path(unc));
    }
    let trimmed = raw.strip_prefix("//?/").unwrap_or(&raw);
    let encoded = encode_file_uri_path(trimmed);
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn find_headless_chromium_binary() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for env_key in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(env_key) {
            let root = PathBuf::from(base);
            candidates.push(root.join("Microsoft/Edge/Application/msedge.exe"));
            candidates.push(root.join("Google/Chrome/Application/chrome.exe"));
        }
    }
    for bin_name in ["msedge", "chrome", "chromium", "google-chrome"] {
        if let Some(found) = candidates.iter().find(|p| p.is_file()) {
            return Some(found.clone());
        }
        #[cfg(target_os = "windows")]
        let probe = {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            Command::new("where")
                .arg(bin_name)
                .creation_flags(CREATE_NO_WINDOW)
                .output()
        };
        #[cfg(not(target_os = "windows"))]
        let probe = Command::new("which").arg(bin_name).output();
        if let Ok(out) = probe {
            if out.status.success() {
                if let Some(first_line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                    let p = PathBuf::from(first_line.trim());
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub fn export_html_to_pdf_file(html_content: &str, target_path: &str) -> Result<String, String> {
    let trimmed = target_path.trim();
    if trimmed.is_empty() {
        return Err("PDF 导出路径不能为空".to_owned());
    }
    if html_content.trim().is_empty() {
        return Err("待导出的 PDF HTML 内容不能为空".to_owned());
    }

    let Some(browser) = find_headless_chromium_binary() else {
        return Err("NO_HEADLESS_BROWSER_AVAILABLE".to_owned());
    };

    let guard = next_temp_dir("chemshield-pdf")?;
    let html_path = guard.0.join("report.html");
    let pdf_tmp_path = guard.0.join("report.pdf");
    let profile_dir = guard.0.join("profile");
    fs::create_dir_all(&profile_dir).map_err(|e| format!("创建临时渲染目录失败: {e}"))?;
    fs::write(&html_path, html_content.as_bytes())
        .map_err(|e| format!("写入 PDF 临时 HTML 失败: {e}"))?;

    let file_uri = path_to_file_uri(&html_path);
    let mut cmd = Command::new(&browser);
    cmd.args([
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        "--allow-file-access-from-files",
        "--no-pdf-header-footer",
        &format!("--user-data-dir={}", profile_dir.to_string_lossy()),
        &format!("--print-to-pdf={}", pdf_tmp_path.to_string_lossy()),
        &file_uri,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("调用本机 PDF 渲染引擎失败: {e}"))?;

    // Explicitly wipe confidential temp HTML before checking output or dropping profile dir
    let _ = fs::remove_file(&html_path);

    if !output.status.success() || !pdf_tmp_path.is_file() {
        let _ = fs::remove_file(&pdf_tmp_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "PDF 生成失败（退出码 {:?}）{}",
            output.status.code(),
            if stderr.trim().is_empty() {
                String::new()
            } else {
                format!(": {}", stderr.trim())
            }
        ));
    }

    let pdf_bytes = fs::read(&pdf_tmp_path).map_err(|e| format!("读取生成的 PDF 失败: {e}"))?;
    let _ = fs::remove_file(&pdf_tmp_path);
    if !pdf_bytes.starts_with(b"%PDF-") {
        return Err("生成的 PDF 文件头无效".to_owned());
    }

    atomic_write_bytes(Path::new(trimmed), &pdf_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_supported_dropped_files_and_rejects_unsupported_or_dirs() {
        let guard = next_temp_dir("chemshield-drop-test").expect("temp dir");
        let good_csv = guard.0.join("bom.csv");
        let bad_png = guard.0.join("image.png");
        let sub_dir = guard.0.join("nested");
        fs::create_dir_all(&sub_dir).expect("mkdir");
        fs::write(&good_csv, b"CAS,Content\n7732-18-5,60%\n").expect("write csv");
        fs::write(&bad_png, b"\x89PNG\r\n").expect("write png");

        let res = read_local_files_for_cas_parse(&[
            good_csv.to_string_lossy().into_owned(),
            bad_png.to_string_lossy().into_owned(),
            sub_dir.to_string_lossy().into_owned(),
        ])
        .expect("read dropped files");

        assert_eq!(res.files.len(), 1);
        assert_eq!(res.files[0].file_name, "bom.csv");
        assert_eq!(res.rejected.len(), 2);

        let decoded = decode_base64(&res.files[0].content_base64).expect("decode");
        assert_eq!(decoded, b"CAS,Content\n7732-18-5,60%\n");
    }

    #[test]
    fn writes_binary_export_file_atomically() {
        let guard = next_temp_dir("chemshield-export-test").expect("temp dir");
        let out_xlsx = guard.0.join("nested").join("report.xlsx");
        let payload = encode_base64(b"PK\x03\x04mock-xlsx-payload");
        let saved = write_binary_export_file(&out_xlsx.to_string_lossy(), &payload)
            .expect("write export file");

        assert_eq!(PathBuf::from(&saved), out_xlsx);
        assert_eq!(
            fs::read(&out_xlsx).expect("read back"),
            b"PK\x03\x04mock-xlsx-payload"
        );
    }

    #[test]
    fn formats_windows_and_unix_paths_as_clean_file_uri() {
        let uri = path_to_file_uri(Path::new("C:/Users/Test #1/report final.html"));
        assert!(uri.starts_with("file:///C:/Users/Test%20%231/report%20final.html"));
        assert!(!uri.contains("\\\\?\\"));
    }

    #[test]
    fn exports_chinese_html_to_real_pdf_when_headless_browser_present() {
        if find_headless_chromium_binary().is_none() {
            return;
        }
        let guard = next_temp_dir("chemshield-pdf-test").expect("temp dir");
        let out_pdf = guard.0.join("report.pdf");
        let html = "<!DOCTYPE html><html lang='zh-CN'><meta charset='utf-8'><body><h1>ChemShield 合规测试报告</h1><p>CAS 7439-92-1 超标</p></body></html>";
        let saved = export_html_to_pdf_file(html, &out_pdf.to_string_lossy()).expect("export pdf");
        assert_eq!(PathBuf::from(&saved), out_pdf);
        let bytes = fs::read(&out_pdf).expect("read pdf");
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.len() > 1000);
    }
}
