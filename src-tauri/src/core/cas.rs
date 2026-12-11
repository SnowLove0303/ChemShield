/// Normalized subject identifier and batch input validation for L2 pure core.
/// Zero business literals and zero persistence imports.
use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

const MAX_PPM_SCALE: f64 = 1_000_000.0;
const PPM_EPS: f64 = 1e-9;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CasSubjectKind {
    #[default]
    StandardCas,
    Undisclosed,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConcentrationInputKind {
    Exact,
    Range,
    GreaterThan,
    GreaterOrEqual,
    LessThan,
    LessOrEqual,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedConcentration {
    pub kind: ConcentrationInputKind,
    pub lower_ppm: f64,
    pub lower_inclusive: bool,
    pub upper_ppm: Option<f64>,
    pub upper_inclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LimitComplianceOutcome {
    Pass,
    Fail,
    PossibleExceedance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidatedCasRow {
    pub row_id: String,
    pub row_number: usize,
    pub normalized_cas: Option<String>,
    #[serde(default)]
    pub subject_kind: CasSubjectKind,
    pub normalized_ppm: Option<f64>,
    pub concentration_bounds: Option<NormalizedConcentration>,
    pub assessment_mode: Option<AssessmentMode>,
    pub status: ValidationSeverity,
    pub status_label: String,
    pub assessment_summary: Option<String>,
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

fn canonical_undisclosed_key(raw: &str) -> String {
    let mut normalized = String::with_capacity(raw.len());
    let mut prev_space = true;
    for ch in raw.trim().chars() {
        let mapped = match ch {
            '\u{3000}' | '_' | '-' | '\u{2010}'..='\u{2015}' => ' ',
            '\u{ff01}'..='\u{ff5e}' => {
                char::from_u32(('!' as u32) + (ch as u32 - '\u{ff01}' as u32)).unwrap_or(ch)
            }
            other => other,
        };
        if matches!(
            mapped,
            '(' | ')' | '[' | ']' | '（' | '）' | '【' | '】' | '\'' | '"' | '`' | '.' | ',' | ';' | ':' | '/' | '\\'
        ) {
            continue;
        }
        if mapped.is_whitespace() {
            if !prev_space {
                normalized.push(' ');
                prev_space = true;
            }
        } else {
            for lower in mapped.to_lowercase() {
                normalized.push(lower);
            }
            prev_space = false;
        }
    }
    normalized.trim().to_owned()
}

fn match_undisclosed_token(raw: &str, undisclosed_tokens: &[&str]) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || undisclosed_tokens.is_empty() {
        return None;
    }
    let candidate_key = canonical_undisclosed_key(trimmed);
    if candidate_key.is_empty() {
        return None;
    }
    if undisclosed_tokens
        .iter()
        .any(|tok| canonical_undisclosed_key(tok) == candidate_key)
    {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

/// Validates a table of CAS input rows without undisclosed placeholders.
pub fn validate_cas_batch(rows: &[CasInputRow]) -> CasBatchValidation {
    validate_cas_batch_with_tokens(rows, &[])
}

/// Validates a table of CAS input rows for format, check digit, duplicates, optional concentration,
/// and IoC-injected undisclosed/trade-secret placeholder tokens.
pub fn validate_cas_batch_with_tokens(
    rows: &[CasInputRow],
    undisclosed_tokens: &[&str],
) -> CasBatchValidation {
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
                let msg = "已填写含量，请补充对应 CAS 号".to_owned();
                validated_rows.push(ValidatedCasRow {
                    row_id: row.row_id.clone(),
                    row_number: row_num,
                    normalized_cas: None,
                    subject_kind: CasSubjectKind::StandardCas,
                    normalized_ppm: None,
                    concentration_bounds: None,
                    assessment_mode: None,
                    status: ValidationSeverity::Error,
                    status_label: "异常".to_owned(),
                    assessment_summary: Some(msg.clone()),
                    is_duplicate: false,
                    duplicate_rows: Vec::new(),
                    messages: vec![msg],
                });
            } else {
                validated_rows.push(ValidatedCasRow {
                    row_id: row.row_id.clone(),
                    row_number: row_num,
                    normalized_cas: None,
                    subject_kind: CasSubjectKind::StandardCas,
                    normalized_ppm: None,
                    concentration_bounds: None,
                    assessment_mode: None,
                    status: ValidationSeverity::Empty,
                    status_label: "待输入".to_owned(),
                    assessment_summary: None,
                    is_duplicate: false,
                    duplicate_rows: Vec::new(),
                    messages: vec!["待输入 CAS 号".to_owned()],
                });
            }
            continue;
        }

        let mut messages = Vec::new();
        let mut has_error = false;
        let mut subject_kind = CasSubjectKind::StandardCas;
        let canonical_cas = match cas_check {
            Ok(cas) => Some(cas),
            Err(CasError::InvalidFormat(raw_norm)) => {
                if let Some(undisclosed_label) = match_undisclosed_token(&raw_norm, undisclosed_tokens) {
                    subject_kind = CasSubjectKind::Undisclosed;
                    Some(undisclosed_label)
                } else {
                    has_error = true;
                    messages.push("CAS 格式有误（标准格式如 7439-92-1）".to_owned());
                    None
                }
            }
            Err(CasError::InvalidChecksum(_)) => {
                has_error = true;
                messages.push("CAS 校验位算术不匹配，请核对末位数字".to_owned());
                None
            }
            Err(CasError::Empty) => unreachable!(),
        };

        let (concentration_bounds, normalized_ppm, assessment_mode) =
            match parse_optional_concentration_bounds(content_trimmed, &row.unit) {
                Ok(Some(bounds)) => {
                    let upper = bounds.upper_ppm;
                    (Some(bounds), upper, Some(AssessmentMode::Quantitative))
                }
                Ok(None) => (None, None, Some(AssessmentMode::Qualitative)),
                Err(msg) => {
                    has_error = true;
                    messages.push(msg);
                    (None, None, None)
                }
            };

        let is_undisclosed = subject_kind == CasSubjectKind::Undisclosed;
        let duplicate_rows: Vec<usize> = if is_undisclosed {
            Vec::new()
        } else {
            canonical_cas
                .as_ref()
                .and_then(|c| cas_positions.get(c))
                .map(|positions| {
                    positions
                        .iter()
                        .copied()
                        .filter(|&pos| pos != row_num)
                        .collect()
                })
                .unwrap_or_default()
        };
        let is_duplicate = !duplicate_rows.is_empty();

        if is_duplicate {
            duplicate_count += 1;
            let row_refs: Vec<String> = duplicate_rows.iter().map(|n| format!("第 {n} 行")).collect();
            messages.push(format!("与{} CAS 重复", row_refs.join("、")));
        }
        if is_undisclosed && !has_error {
            messages.push("未披露 CAS 号（仍可继续核查，报告将提示缺乏 CAS 号）".to_owned());
        }

        let status_label = if has_error {
            "异常".to_owned()
        } else if is_undisclosed {
            "缺 CAS".to_owned()
        } else if is_duplicate {
            let refs: Vec<String> = duplicate_rows.iter().map(|n| format!("第{n}行")).collect();
            format!("重复（{}）", refs.join("、"))
        } else {
            "通过".to_owned()
        };

        let assessment_summary = if has_error {
            messages.first().cloned()
        } else {
            let base = match (assessment_mode, concentration_bounds.as_ref()) {
                (Some(AssessmentMode::Quantitative), Some(bounds)) => {
                    format_assessment_basis(bounds)
                }
                _ => "定性（仅查限值）".to_owned(),
            };
            if is_undisclosed {
                Some(format!("{base}（缺 CAS 待复核）"))
            } else {
                Some(base)
            }
        };

        let status = if has_error {
            error_count += 1;
            ValidationSeverity::Error
        } else if is_duplicate || is_undisclosed {
            warning_count += 1;
            valid_count += 1;
            ValidationSeverity::Warning
        } else {
            valid_count += 1;
            match (assessment_mode, concentration_bounds.as_ref()) {
                (Some(AssessmentMode::Quantitative), Some(bounds)) => {
                    messages.push(format_concentration_summary(bounds));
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
            subject_kind,
            normalized_ppm,
            concentration_bounds: if has_error { None } else { concentration_bounds },
            assessment_mode: if has_error { None } else { assessment_mode },
            status,
            status_label,
            assessment_summary,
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

/// Evaluates normalized concentration bounds against a regulatory upper threshold (`ppm`).
pub fn evaluate_concentration_limit(
    concentration: &NormalizedConcentration,
    limit_ppm: f64,
    limit_inclusive: bool,
) -> LimitComplianceOutcome {
    let lower_definitely_exceeds = if concentration.lower_ppm > limit_ppm + PPM_EPS {
        true
    } else if (concentration.lower_ppm - limit_ppm).abs() <= PPM_EPS {
        !concentration.lower_inclusive || !limit_inclusive
    } else {
        false
    };

    if lower_definitely_exceeds {
        return LimitComplianceOutcome::Fail;
    }

    if let Some(upper_ppm) = concentration.upper_ppm {
        let upper_definitely_compliant = if upper_ppm < limit_ppm - PPM_EPS {
            true
        } else if (upper_ppm - limit_ppm).abs() <= PPM_EPS {
            !concentration.upper_inclusive || limit_inclusive
        } else {
            false
        };
        if upper_definitely_compliant {
            return LimitComplianceOutcome::Pass;
        }
    }

    LimitComplianceOutcome::PossibleExceedance
}

fn parse_optional_concentration_bounds(
    content_trimmed: Option<&str>,
    unit: &str,
) -> Result<Option<NormalizedConcentration>, String> {
    let Some(raw) = content_trimmed else {
        return Ok(None);
    };

    let factor = unit_scale_to_ppm(unit)
        .ok_or_else(|| format!("不支持的含量单位 '{}'", unit.trim()))?;
    let expr = normalize_concentration_expr(raw);
    let trimmed = expr.trim();

    if let Some(rest) = trimmed.strip_prefix(">=") {
        let low = parse_scaled_nonneg(rest, factor)?;
        ensure_within_max(low)?;
        return Ok(Some(NormalizedConcentration {
            kind: ConcentrationInputKind::GreaterOrEqual,
            lower_ppm: low,
            lower_inclusive: true,
            upper_ppm: None,
            upper_inclusive: false,
        }));
    }

    if let Some(rest) = trimmed.strip_prefix("<=") {
        let high = parse_scaled_nonneg(rest, factor)?;
        ensure_within_max(high)?;
        return Ok(Some(NormalizedConcentration {
            kind: ConcentrationInputKind::LessOrEqual,
            lower_ppm: 0.0,
            lower_inclusive: true,
            upper_ppm: Some(high),
            upper_inclusive: true,
        }));
    }

    if let Some(rest) = trimmed.strip_prefix('>') {
        let low = parse_scaled_nonneg(rest, factor)?;
        if low >= MAX_PPM_SCALE - PPM_EPS {
            return Err("大于上限 100% (1,000,000 ppm) 无合法取值，请核对".to_owned());
        }
        return Ok(Some(NormalizedConcentration {
            kind: ConcentrationInputKind::GreaterThan,
            lower_ppm: low,
            lower_inclusive: false,
            upper_ppm: None,
            upper_inclusive: false,
        }));
    }

    if let Some(rest) = trimmed.strip_prefix('<') {
        let high = parse_scaled_nonneg(rest, factor)?;
        if high <= PPM_EPS {
            return Err("严格小于 0 的含量不合法，请核对数值".to_owned());
        }
        ensure_within_max(high)?;
        return Ok(Some(NormalizedConcentration {
            kind: ConcentrationInputKind::LessThan,
            lower_ppm: 0.0,
            lower_inclusive: true,
            upper_ppm: Some(high),
            upper_inclusive: false,
        }));
    }

    if trimmed.contains('±') {
        let parts: Vec<&str> = trimmed.split('±').collect();
        if parts.len() != 2 {
            return Err("容差表达式格式有误（如 5±1）".to_owned());
        }
        let center = parse_scaled_nonneg(parts[0], factor)?;
        let delta = parse_scaled_nonneg(parts[1], factor)?;
        let low = center - delta;
        let high = center + delta;
        if low < -PPM_EPS {
            return Err("容差下限不能小于 0，请核对数值或偏差范围".to_owned());
        }
        let low = low.max(0.0);
        ensure_within_max(high)?;
        return Ok(Some(NormalizedConcentration {
            kind: ConcentrationInputKind::Range,
            lower_ppm: low,
            lower_inclusive: true,
            upper_ppm: Some(high.min(MAX_PPM_SCALE)),
            upper_inclusive: true,
        }));
    }

    if trimmed.contains('~') {
        let parts: Vec<&str> = trimmed.split('~').collect();
        if parts.len() != 2 {
            return Err("区间只能包含起止两个数值（如 1~5）".to_owned());
        }
        return build_closed_range(parts[0], parts[1], factor);
    }

    let dash_positions = find_binary_dash_positions(trimmed);
    if dash_positions.len() > 1 {
        return Err("区间只能包含起止两个数值（如 1-5）".to_owned());
    }
    if let Some(&pos) = dash_positions.first() {
        return build_closed_range(&trimmed[..pos], &trimmed[pos + 1..], factor);
    }

    let exact = parse_scaled_nonneg(trimmed, factor)?;
    ensure_within_max(exact)?;
    let clamped = exact.min(MAX_PPM_SCALE);
    Ok(Some(NormalizedConcentration {
        kind: ConcentrationInputKind::Exact,
        lower_ppm: clamped,
        lower_inclusive: true,
        upper_ppm: Some(clamped),
        upper_inclusive: true,
    }))
}

fn build_closed_range(
    low_str: &str,
    high_str: &str,
    factor: f64,
) -> Result<Option<NormalizedConcentration>, String> {
    let low = parse_scaled_nonneg(low_str, factor)?;
    let high = parse_scaled_nonneg(high_str, factor)?;
    if low > high + PPM_EPS {
        return Err("含量区间下限不能大于上限（如 1-5）".to_owned());
    }
    ensure_within_max(high)?;
    let clamped_high = high.min(MAX_PPM_SCALE);
    let clamped_low = low.min(clamped_high);
    Ok(Some(NormalizedConcentration {
        kind: ConcentrationInputKind::Range,
        lower_ppm: clamped_low,
        lower_inclusive: true,
        upper_ppm: Some(clamped_high),
        upper_inclusive: true,
    }))
}

fn find_binary_dash_positions(expr: &str) -> Vec<usize> {
    let bytes = expr.as_bytes();
    let mut positions = Vec::new();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'-' && idx > 0 {
            let prev = bytes[idx - 1];
            if prev != b'e' && prev != b'E' {
                positions.push(idx);
            }
        }
    }
    positions
}

fn parse_scaled_nonneg(token: &str, factor: f64) -> Result<f64, String> {
    let clean = token.trim();
    if clean.is_empty() {
        return Err("请填写完整的含量数值，如 0.05、1-5 或 ＞40".to_owned());
    }
    let value: f64 = clean
        .parse()
        .map_err(|_| "含量格式有误，支持数值、区间（如 1-5）或比较符（如 ＞40、≤0.1）".to_owned())?;
    if !value.is_finite() || value < 0.0 {
        return Err("含量须为非负有效数值".to_owned());
    }
    let ppm = value * factor;
    if !ppm.is_finite() {
        return Err("含量数值超出可计算范围".to_owned());
    }
    Ok(ppm)
}

fn ensure_within_max(ppm: f64) -> Result<(), String> {
    if ppm > MAX_PPM_SCALE + PPM_EPS {
        return Err("换算含量超过 100% (1,000,000 ppm)，请核对数值或单位".to_owned());
    }
    Ok(())
}

fn normalize_concentration_expr(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.trim().chars() {
        match c {
            '０'..='９' => {
                out.push(char::from_u32(('0' as u32) + (c as u32 - '０' as u32)).unwrap_or(c));
            }
            '．' => out.push('.'),
            '＞' => out.push('>'),
            '＜' => out.push('<'),
            '≥' => out.push_str(">="),
            '≤' => out.push_str("<="),
            '－' | '—' | '–' | '−' => out.push('-'),
            '～' => out.push('~'),
            other => out.push(other),
        }
    }
    out
}

fn format_concentration_summary(bounds: &NormalizedConcentration) -> String {
    let ppm_expr = format_bounds_ppm(bounds);
    match bounds.kind {
        ConcentrationInputKind::Exact => format!("校验通过（按定量核查，折算 {ppm_expr}）"),
        ConcentrationInputKind::Range => format!("校验通过（按区间定量核查，{ppm_expr}）"),
        ConcentrationInputKind::GreaterThan | ConcentrationInputKind::GreaterOrEqual => {
            format!("校验通过（按下界定量核查，{ppm_expr}）")
        }
        ConcentrationInputKind::LessThan | ConcentrationInputKind::LessOrEqual => {
            format!("校验通过（按上界定量核查，{ppm_expr}）")
        }
    }
}

fn format_assessment_basis(bounds: &NormalizedConcentration) -> String {
    let ppm_expr = format_bounds_ppm(bounds);
    match bounds.kind {
        ConcentrationInputKind::Exact => format!("定量（折算 {ppm_expr}）"),
        ConcentrationInputKind::Range => format!("按区间定量（{ppm_expr}）"),
        ConcentrationInputKind::GreaterThan | ConcentrationInputKind::GreaterOrEqual => {
            format!("按下界定量（{ppm_expr}）")
        }
        ConcentrationInputKind::LessThan | ConcentrationInputKind::LessOrEqual => {
            format!("按上界定量（{ppm_expr}）")
        }
    }
}

pub(crate) fn format_bounds_ppm(bounds: &NormalizedConcentration) -> String {
    match (bounds.kind, bounds.upper_ppm) {
        (ConcentrationInputKind::Exact, Some(ppm)) => format!("{} ppm", format_ppm(ppm)),
        (ConcentrationInputKind::Range, Some(upper)) => {
            format!("{} ~ {} ppm", format_ppm(bounds.lower_ppm), format_ppm(upper))
        }
        (ConcentrationInputKind::GreaterThan, _) => format!("> {} ppm", format_ppm(bounds.lower_ppm)),
        (ConcentrationInputKind::GreaterOrEqual, _) => {
            format!("≥ {} ppm", format_ppm(bounds.lower_ppm))
        }
        (ConcentrationInputKind::LessThan, Some(upper)) => format!("< {} ppm", format_ppm(upper)),
        (ConcentrationInputKind::LessOrEqual, Some(upper)) => format!("≤ {} ppm", format_ppm(upper)),
        _ => format!("≥ {} ppm", format_ppm(bounds.lower_ppm)),
    }
}

pub(crate) fn unit_scale_to_ppm(unit: &str) -> Option<f64> {
    match unit.trim().to_ascii_lowercase().as_str() {
        "" | "%" => Some(10_000.0),
        "ppm" | "mg/kg" => Some(1.0),
        _ => None,
    }
}

pub(crate) fn format_ppm(ppm: f64) -> String {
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

    #[test]
    fn parses_ranges_tolerances_and_fullwidth_operators() {
        let rows = vec![
            CasInputRow {
                row_id: "range-dash".into(),
                cas_no: "7439-92-1".into(),
                content_raw: Some("1-5".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "gt-fullwidth".into(),
                cas_no: "7440-43-9".into(),
                content_raw: Some("＞40".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "lte-fullwidth".into(),
                cas_no: "117-81-7".into(),
                content_raw: Some("≤ 0.05".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "tol".into(),
                cas_no: "84-74-2".into(),
                content_raw: Some("5 ± 1".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "sci".into(),
                cas_no: "50-32-8".into(),
                content_raw: Some("1e-3".into()),
                unit: "%".into(),
                material_note: None,
            },
        ];

        let res = validate_cas_batch(&rows);
        assert_eq!(res.error_count, 0);
        assert_eq!(res.valid_count, 5);
        assert!(res.can_run_check);
        assert_eq!(res.rows[0].status_label, "通过");
        assert_eq!(
            res.rows[0].assessment_summary.as_deref(),
            Some("按区间定量（10000 ~ 50000 ppm）")
        );
        assert_eq!(res.rows[1].status_label, "通过");
        assert_eq!(
            res.rows[1].assessment_summary.as_deref(),
            Some("按下界定量（> 400000 ppm）")
        );

        let b0 = res.rows[0].concentration_bounds.as_ref().unwrap();
        assert_eq!(b0.kind, ConcentrationInputKind::Range);
        assert_eq!(b0.lower_ppm, 10_000.0);
        assert_eq!(b0.upper_ppm, Some(50_000.0));
        assert_eq!(res.rows[0].normalized_ppm, Some(50_000.0));

        let b1 = res.rows[1].concentration_bounds.as_ref().unwrap();
        assert_eq!(b1.kind, ConcentrationInputKind::GreaterThan);
        assert_eq!(b1.lower_ppm, 400_000.0);
        assert!(!b1.lower_inclusive);
        assert_eq!(b1.upper_ppm, None);
        assert_eq!(res.rows[1].normalized_ppm, None);

        let b2 = res.rows[2].concentration_bounds.as_ref().unwrap();
        assert_eq!(b2.kind, ConcentrationInputKind::LessOrEqual);
        assert_eq!(b2.upper_ppm, Some(500.0));

        let b3 = res.rows[3].concentration_bounds.as_ref().unwrap();
        assert_eq!(b3.lower_ppm, 40_000.0);
        assert_eq!(b3.upper_ppm, Some(60_000.0));

        let b4 = res.rows[4].concentration_bounds.as_ref().unwrap();
        assert_eq!(b4.kind, ConcentrationInputKind::Exact);
        assert!((b4.lower_ppm - 10.0).abs() < 1e-9);
    }

    #[test]
    fn evaluates_interval_compliance_conservatively_and_rejects_bad_bounds() {
        let bad_rows = vec![
            CasInputRow {
                row_id: "inverted".into(),
                cas_no: "7439-92-1".into(),
                content_raw: Some("5-1".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "gt100".into(),
                cas_no: "7440-43-9".into(),
                content_raw: Some(">100".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "lt0".into(),
                cas_no: "117-81-7".into(),
                content_raw: Some("<0".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ];
        let bad_res = validate_cas_batch(&bad_rows);
        assert_eq!(bad_res.error_count, 3);
        assert!(!bad_res.can_run_check);

        let range_1_to_5 = NormalizedConcentration {
            kind: ConcentrationInputKind::Range,
            lower_ppm: 10_000.0,
            lower_inclusive: true,
            upper_ppm: Some(50_000.0),
            upper_inclusive: true,
        };
        assert_eq!(
            evaluate_concentration_limit(&range_1_to_5, 1_000.0, true),
            LimitComplianceOutcome::Fail
        );
        assert_eq!(
            evaluate_concentration_limit(&range_1_to_5, 20_000.0, true),
            LimitComplianceOutcome::PossibleExceedance
        );
        assert_eq!(
            evaluate_concentration_limit(&range_1_to_5, 100_000.0, true),
            LimitComplianceOutcome::Pass
        );

        let gt_40 = NormalizedConcentration {
            kind: ConcentrationInputKind::GreaterThan,
            lower_ppm: 400_000.0,
            lower_inclusive: false,
            upper_ppm: None,
            upper_inclusive: false,
        };
        assert_eq!(
            evaluate_concentration_limit(&gt_40, 100_000.0, true),
            LimitComplianceOutcome::Fail
        );
        assert_eq!(
            evaluate_concentration_limit(&gt_40, 400_000.0, true),
            LimitComplianceOutcome::Fail
        );
        assert_eq!(
            evaluate_concentration_limit(&gt_40, 500_000.0, true),
            LimitComplianceOutcome::PossibleExceedance
        );

        let lt_01 = NormalizedConcentration {
            kind: ConcentrationInputKind::LessThan,
            lower_ppm: 0.0,
            lower_inclusive: true,
            upper_ppm: Some(1_000.0),
            upper_inclusive: false,
        };
        assert_eq!(
            evaluate_concentration_limit(&lt_01, 1_000.0, true),
            LimitComplianceOutcome::Pass
        );
        assert_eq!(
            evaluate_concentration_limit(&lt_01, 500.0, true),
            LimitComplianceOutcome::PossibleExceedance
        );
    }

    #[test]
    fn accepts_injected_undisclosed_tokens_without_duplicate_false_positives() {
        let rows = vec![
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "CBI_TOKEN".into(),
                content_raw: Some("35-45".into()),
                unit: "%".into(),
                material_note: Some("Polymer A".into()),
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "cbi_token".into(),
                content_raw: Some("5-10".into()),
                unit: "%".into(),
                material_note: Some("Additive B".into()),
            },
            CasInputRow {
                row_id: "r3".into(),
                cas_no: "7732-18-5".into(),
                content_raw: Some("50".into()),
                unit: "%".into(),
                material_note: Some("Water".into()),
            },
        ];

        let res = validate_cas_batch_with_tokens(&rows, &["cbi_token"]);
        assert!(res.can_run_check);
        assert_eq!(res.error_count, 0);
        assert_eq!(res.duplicate_count, 0);
        assert_eq!(res.rows[0].subject_kind, CasSubjectKind::Undisclosed);
        assert_eq!(res.rows[0].status, ValidationSeverity::Warning);
        assert_eq!(res.rows[0].status_label, "缺 CAS");
        assert_eq!(res.rows[1].subject_kind, CasSubjectKind::Undisclosed);
        assert!(!res.rows[1].is_duplicate);
        assert_eq!(res.rows[2].subject_kind, CasSubjectKind::StandardCas);

        // Numeric check-digit typos and unrecognized garbage must still fail validation
        let bad = validate_cas_batch_with_tokens(
            &[
                CasInputRow {
                    row_id: "bad1".into(),
                    cas_no: "7439-92-2".into(),
                    content_raw: Some("10".into()),
                    unit: "ppm".into(),
                    material_note: None,
                },
                CasInputRow {
                    row_id: "bad2".into(),
                    cas_no: "UNKNOWN_TEXT".into(),
                    content_raw: Some("10".into()),
                    unit: "ppm".into(),
                    material_note: None,
                },
            ],
            &["cbi_token"],
        );
        assert!(!bad.can_run_check);
        assert_eq!(bad.error_count, 2);
    }
}
