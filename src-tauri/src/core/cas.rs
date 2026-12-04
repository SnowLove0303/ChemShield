/// Normalized subject identifier validation for L2 pure core.
/// Zero business literals and zero persistence imports.
use std::fmt;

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
}
