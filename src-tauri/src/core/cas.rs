/// Normalized subject identifier and batch input validation for L2 pure core.
/// Zero business literals and zero persistence imports.
use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

const MAX_PPM_SCALE: f64 = 1_000_000.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CasError {
    Empty,
    InvalidFormat(String),
    InvalidChecksum(String),
}

impl fmt::Display for CasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty identifier"),
            Self::InvalidFormat(s) => write!(f, "invalid CAS format: {s}"),
            Self::InvalidChecksum(s) => write!(f, "invalid CAS check digit: {s}"),
        }
    }
}

impl std::error::Error for CasError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssessmentMode {
    Qualitative,
    Quantitative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationSeverity {
    Empty,
    Valid,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasInputRow {
    pub row_id: String,
    pub cas_no: String,
    #[serde(default)]
    pub content_raw: Option<String>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub material_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidatedCasRow {
    pub row_id: String,
    pub row_number: usize,
    pub normalized_cas: Option<String>,
    pub normalized_ppm: Option<f64>,
    pub assessment_mode: Option<AssessmentMode>,
    pub status: ValidationSeverity,
    pub is_duplicate: bool,
    pub duplicate_rows: Vec<usize>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CasBatchValidation {
    pub total_rows: usize,
    pub valid_count: usize,
    pub warning_count: usize,
    pub error_count: usize,
    pub duplicate_count: usize,
    pub can_run_check: bool,
    pub rows: Vec<ValidatedCasRow>,
}

/// Normalizes full-width digits/hyphens and validates standard CAS format and check digit.
pub fn normalize_cas(raw: &str) -> Result<String, CasError> {
    let ascii: String = raw
        .trim()
        .chars()
        .map(|c| match c {
            '０'..='９' => char::from_u32(('0' as u32) + (c as u32 - '０' as u32)).unwrap_or(c),
            '－' | '—' | '–' | '−' => '-',
            other => other,
        })
        .collect();

    if ascii.is_empty() {
        return Err(CasError::Empty);
    }

    let parts: Vec<&str> = ascii.split('-').collect();
    if parts.len() != 3 {
        return Err(CasError::InvalidFormat(ascii));
    }

    let (p1, p2, p3) = (parts[0], parts[1], parts[2]);
    if !(2..=7).contains(&p1.len())
        || p1.starts_with('0')
        || p2.len() != 2
        || p3.len() != 1
        || !p1.bytes().all(|b| b.is_ascii_digit())
        || !p2.bytes().all(|b| b.is_ascii_digit())
        || !p3.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(CasError::InvalidFormat(ascii));
    }

    let check_digit = (p3.as_bytes()[0] - b'0') as u32;
    let sum: u32 = p1
        .bytes()
        .chain(p2.bytes())
        .rev()
        .enumerate()
        .map(|(idx, b)| ((idx as u32) + 1) * ((b - b'0') as u32))
        .sum();

    if sum % 10 != check_digit {
        return Err(CasError::InvalidChecksum(ascii));
    }

    Ok(ascii)
}

/// Validates a rule subject key: either an explicit `METRIC:<name>` token or a valid CAS number.
pub fn validate_rule_subject(raw: &str) -> Result<String, CasError> {
    let trimmed = raw.trim();
    if let Some(metric_name) = trimmed.strip_prefix("METRIC:") {
        let metric_name = metric_name.trim();
        if metric_name.is_empty() {
            return Err(CasError::InvalidFormat(trimmed.to_owned()));
        }
        return Ok(format!("METRIC:{metric_name}"));
    }
    normalize_cas(trimmed)
}

pub fn is_valid_cas(raw: &str) -> bool {
    normalize_cas(raw).is_ok()
}

/// Validates a table of CAS input rows for format, check digit, duplicates, and optional concentration.
pub fn validate_cas_batch(rows: &[CasInputRow]) -> CasBatchValidation {
    let mut normalized_cas_list: Vec<Option<String>> = Vec::with_capacity(rows.len());
    let mut cas_positions: HashMap<String, Vec<usize>> = HashMap::new();

    for (idx, row) in rows.iter().enumerate() {
        let row_num = idx + 1;
        match normalize_cas(&row.cas_no) {
            Ok(canonical) => {
                cas_positions.entry(canonical.clone()).or_default().push(row_num);
                normalized_cas_list.push(Some(canonical));
            }
            Err(_) => normalized_cas_list.push(None),
        }
    }

    let mut validated_rows = Vec::with_capacity(rows.len());
    let mut valid_count = 0usize;
    let mut warning_count = 0usize;
    let mut error_count = 0usize;
    let mut duplicate_count = 0usize;

    for (idx, row) in rows.iter().enumerate() {
        let row_num = idx + 1;
        let content_trimmed = row
            .content_raw
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let cas_check = normalize_cas(&row.cas_no);
        if let Err(CasError::Empty) = cas_check {
            if content_trimmed.is_some() {
                error_count += 1;
                validated_rows.push(ValidatedCasRow {
                    row_id: row.row_id.clone(),
                    row_number: row_num,
                    normalized_cas: None,
                    normalized_ppm: None,
                    assessment_mode: None,
                    status: ValidationSeverity::Error,
                    is_duplicate: false,
                    duplicate_rows: Vec::new(),
                    messages: vec!["已填写含量，请补充对应 CAS 号".to_owned()],
                });
            } else {
                validated_rows.push(ValidatedCasRow {
                    row_id: row.row_id.clone(),
                    row_number: row_num,
                    normalized_cas: None,
                    normalized_ppm: None,
                    assessment_mode: None,
                    status: ValidationSeverity::Empty,
                    is_duplicate: false,
                    duplicate_rows: Vec::new(),
                    messages: vec!["待输入 CAS 号".to_owned()],
                });
            }
            continue;
        }

        let mut messages = Vec::new();
        let mut has_error = false;
        let canonical_cas = match cas_check {
            Ok(cas) => Some(cas),
            Err(CasError::InvalidFormat(_)) => {
                has_error = true;
                messages.push("CAS 格式有误（标准格式如 7439-92-1）".to_owned());
                None
            }
            Err(CasError::InvalidChecksum(_)) => {
                has_error = true;
                messages.push("CAS 校验位算术不匹配，请核对末位数字".to_owned());
                None
            }
            Err(CasError::Empty) => unreachable!(),
        };

        let (normalized_ppm, assessment_mode) = match parse_optional_concentration(
            content_trimmed,
            &row.unit,
        ) {
            Ok(Some(ppm)) => (Some(ppm), Some(AssessmentMode::Quantitative)),
            Ok(None) => (None, Some(AssessmentMode::Qualitative)),
            Err(msg) => {
                has_error = true;
                messages.push(msg);
                (None, None)
            }
        };

        let duplicate_rows: Vec<usize> = canonical_cas
            .as_ref()
            .and_then(|c| cas_positions.get(c))
            .map(|positions| {
                positions
                    .iter()
                    .copied()
                    .filter(|&pos| pos != row_num)
                    .collect()
            })
            .unwrap_or_default();
        let is_duplicate = !duplicate_rows.is_empty();

        if is_duplicate {
            duplicate_count += 1;
            let row_refs: Vec<String> = duplicate_rows.iter().map(|n| format!("第 {n} 行")).collect();
            messages.push(format!("与{} CAS 重复", row_refs.join("、")));
        }

        let status = if has_error {
            error_count += 1;
            ValidationSeverity::Error
        } else if is_duplicate {
            warning_count += 1;
            valid_count += 1;
            ValidationSeverity::Warning
        } else {
            valid_count += 1;
            match (assessment_mode, normalized_ppm) {
                (Some(AssessmentMode::Quantitative), Some(ppm)) => {
                    messages.push(format!(
                        "校验通过（按定量核查，折算 {} ppm）",
                        format_ppm(ppm)
                    ));
                }
                _ => {
                    messages.push("校验通过（未填含量，将仅返回限值要求）".to_owned());
                }
            }
            ValidationSeverity::Valid
        };

        validated_rows.push(ValidatedCasRow {
            row_id: row.row_id.clone(),
            row_number: row_num,
            normalized_cas: canonical_cas,
            normalized_ppm,
            assessment_mode: if has_error { None } else { assessment_mode },
            status,
            is_duplicate,
            duplicate_rows,
            messages,
        });
    }

    CasBatchValidation {
        total_rows: rows.len(),
        valid_count,
        warning_count,
        error_count,
        duplicate_count,
        can_run_check: error_count == 0 && valid_count > 0,
        rows: validated_rows,
    }
}

fn parse_optional_concentration(
    content_trimmed: Option<&str>,
    unit: &str,
) -> Result<Option<f64>, String> {
    let Some(raw) = content_trimmed else {
        return Ok(None);
    };

    let normalized_num = normalize_fullwidth_number(raw);
    let value: f64 = normalized_num
        .parse()
        .map_err(|_| "含量须为有效数字".to_owned())?;
    if !value.is_finite() || value < 0.0 {
        return Err("含量须为非负有效数值".to_owned());
    }

    let factor = unit_scale_to_ppm(unit)
        .ok_or_else(|| format!("不支持的含量单位 '{}'", unit.trim()))?;
    let ppm = value * factor;
    if !ppm.is_finite() || ppm > MAX_PPM_SCALE {
        return Err("换算含量超过 100% (1,000,000 ppm)，请核对数值或单位".to_owned());
    }

    Ok(Some(ppm))
}

fn normalize_fullwidth_number(raw: &str) -> String {
    raw.trim()
        .chars()
        .map(|c| match c {
            '０'..='９' => char::from_u32(('0' as u32) + (c as u32 - '０' as u32)).unwrap_or(c),
            '．' => '.',
            other => other,
        })
        .collect()
}

fn unit_scale_to_ppm(unit: &str) -> Option<f64> {
    match unit.trim().to_ascii_lowercase().as_str() {
        "" | "%" => Some(10_000.0),
        "ppm" | "mg/kg" => Some(1.0),
        _ => None,
    }
}

fn format_ppm(ppm: f64) -> String {
    if (ppm - ppm.round()).abs() < 1e-6 {
        format!("{:.0}", ppm.round())
    } else {
        let s = format!("{ppm:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalizes_cas() {
        assert_eq!(normalize_cas(" 7439-92-1 ").unwrap(), "7439-92-1");
        assert_eq!(normalize_cas("７４３９－９２－１").unwrap(), "7439-92-1");
        assert!(is_valid_cas("50-32-8"));
        assert!(!is_valid_cas("7439-92-2"));
        assert!(!is_valid_cas("07439-92-1"));
        assert!(!is_valid_cas("abc-12-3"));
    }

    #[test]
    fn validates_metric_or_cas_subject() {
        assert_eq!(
            validate_rule_subject("METRIC:VOC").unwrap(),
            "METRIC:VOC"
        );
        assert!(validate_rule_subject("METRIC:  ").is_err());
        assert!(validate_rule_subject("117-81-7").is_ok());
    }

    #[test]
    fn validates_cas_batch_qualitative_quantitative_duplicates_and_errors() {
        let rows = vec![
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "７４３９－９２－１".into(),
                content_raw: Some("0.05".into()),
                unit: "%".into(),
                material_note: Some("铅".into()),
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "117-81-7".into(),
                content_raw: None,
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r3".into(),
                cas_no: "7439-92-2".into(),
                content_raw: Some("100".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r4".into(),
                cas_no: "7439-92-1".into(),
                content_raw: Some("500".into()),
                unit: "mg/kg".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r5".into(),
                cas_no: "".into(),
                content_raw: None,
                unit: "%".into(),
                material_note: None,
            },
        ];

        let res = validate_cas_batch(&rows);
        assert_eq!(res.total_rows, 5);
        assert_eq!(res.valid_count, 3);
        assert_eq!(res.warning_count, 2);
        assert_eq!(res.error_count, 1);
        assert_eq!(res.duplicate_count, 2);
        assert!(!res.can_run_check);

        assert_eq!(res.rows[0].normalized_cas.as_deref(), Some("7439-92-1"));
        assert_eq!(res.rows[0].normalized_ppm, Some(500.0));
        assert_eq!(res.rows[0].assessment_mode, Some(AssessmentMode::Quantitative));
        assert_eq!(res.rows[0].status, ValidationSeverity::Warning);
        assert_eq!(res.rows[0].duplicate_rows, vec![4]);

        assert_eq!(res.rows[1].normalized_cas.as_deref(), Some("117-81-7"));
        assert_eq!(res.rows[1].normalized_ppm, None);
        assert_eq!(res.rows[1].assessment_mode, Some(AssessmentMode::Qualitative));
        assert_eq!(res.rows[1].status, ValidationSeverity::Valid);

        assert_eq!(res.rows[2].status, ValidationSeverity::Error);
        assert_eq!(res.rows[3].normalized_ppm, Some(500.0));
        assert_eq!(res.rows[3].duplicate_rows, vec![1]);
        assert_eq!(res.rows[4].status, ValidationSeverity::Empty);
    }

    #[test]
    fn rejects_concentration_above_100_percent_and_content_without_cas() {
        let rows = vec![
            CasInputRow {
                row_id: "bad-pct".into(),
                cas_no: "7440-43-9".into(),
                content_raw: Some("105".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "no-cas".into(),
                cas_no: " ".into(),
                content_raw: Some("10".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ];

        let res = validate_cas_batch(&rows);
        assert_eq!(res.error_count, 2);
        assert!(!res.can_run_check);
        assert_eq!(res.rows[0].status, ValidationSeverity::Error);
        assert_eq!(res.rows[1].status, ValidationSeverity::Error);
    }
}
