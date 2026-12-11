//! L1 undisclosed/trade-secret CAS token loader for L3/L4 dependency injection into L2 core.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct UndisclosedTokensSchema {
    tokens: Vec<String>,
}

static UNDISCLOSED_TOKENS: OnceLock<Vec<String>> = OnceLock::new();
static UNDISCLOSED_TOKEN_REFS: OnceLock<Vec<&'static str>> = OnceLock::new();

pub fn get_undisclosed_cas_tokens() -> &'static [&'static str] {
    let owned = UNDISCLOSED_TOKENS.get_or_init(|| {
        let raw = include_str!("../../../schemas/undisclosed-cas-tokens.json");
        let parsed: UndisclosedTokensSchema =
            serde_json::from_str(raw).expect("valid L1 undisclosed-cas-tokens.json");
        parsed
            .tokens
            .into_iter()
            .map(|t| t.trim().to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect()
    });
    let refs = UNDISCLOSED_TOKEN_REFS.get_or_init(|| {
        owned.iter().map(String::as_str).collect()
    });
    refs.as_slice()
}
