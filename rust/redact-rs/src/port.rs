//! The Rust port of `rust/oracles/redact/` (`freefall.redact`): scrubbing
//! credentials from text before it is shown or logged.
//!
//! Written on `freefall_pycompat` (Python `str` and `re` semantics), on
//! `freefall_pyurl` (`urlsplit`) and on `freefall_pytext` (Python's `isdigit`,
//! `isalpha`, `isalnum`, `isupper`), so each rule reads as it does in Python.
//! The secret values are passed in (`configured_secrets` and `proxy_passwords`
//! read the environment in Python; a port takes them as arguments) and, between
//! values of one length, are applied in order of their text, where Python
//! follows a set's iteration order. The rules and helpers live in
//! `freefall-redact`, a plain library this crate re-exports.

#![forbid(unsafe_code)]

use freefall_pycompat::re::group;
use freefall_pycompat::text::{squash, strip};

use freefall_redact::*;

/// Port of `redact_with` (`rust/oracles/redact/redact.py:52`).
pub fn redact_with(text: String, values: Vec<String>) -> Result<String, String> {
    Ok(redact(&text, &values))
}

/// Port of `redact_provider_text_with` (`rust/oracles/redact/redact.py:58`).
pub fn redact_provider_text_with(text: String, values: Vec<String>) -> Result<String, String> {
    Ok(scrub_long(&redact(&text, &values)))
}

/// Port of `error_text_flat` (`rust/oracles/redact/redact.py:64`).
///
/// `limit` defaults to `300` in the source.
pub fn error_text_flat(
    name: String,
    detail: String,
    host: Option<String>,
    limit: i64,
) -> Result<String, String> {
    let mut detail = strip(&detail).to_string();
    if name == "JSONDecodeError" {
        detail = format!("the reply was not valid JSON ({detail})");
    }
    // A ProviderError's message is written to be shown as is.
    let mut text = if name == "ProviderError" && !detail.is_empty() {
        detail.clone()
    } else if !detail.is_empty() {
        format!("{name}: {detail}")
    } else {
        name
    };
    if let Some(host) = &host
        && !host.is_empty()
        && !detail.contains(host.as_str())
    {
        text += &format!(" ({host})");
    }
    let text = cut_urls(&redact(&text, &[]));
    Ok(py_slice(&squash(&text), limit))
}

/// Port of `scrub_long_tokens` (`rust/oracles/redact/redact.py:75`).
pub fn scrub_long_tokens(text: String) -> Result<String, String> {
    Ok(scrub_long(&text))
}

/// Port of `scrub_url_token` (`rust/oracles/redact/redact.py:80`).
pub fn scrub_url_token(token: String) -> Result<String, String> {
    // The oracle matches `\S+` at the start and scrubs what it matched.
    match res().token.match_(&token) {
        Some(m) => Ok(scrub_url_credentials(group(&m, 0))),
        None => Err("ValueError: token must start with a non-space character".to_string()),
    }
}

/// Port of `url_end` (`rust/oracles/redact/redact.py:87`).
pub fn url_end(url: String) -> Result<i64, String> {
    Ok(url[..url_end_of(&url)].chars().count() as i64)
}

/// Port of `url_origin` (`rust/oracles/redact/redact.py:92`).
pub fn url_origin(text: String) -> Result<String, String> {
    Ok(cut_urls(&text))
}

/// Port of `looks_random` (`rust/oracles/redact/redact.py:97`).
pub fn looks_random(piece: String) -> Result<bool, String> {
    Ok(random_piece(&piece))
}

/// Port of `looks_base64` (`rust/oracles/redact/redact.py:102`).
pub fn looks_base64(run: String) -> Result<bool, String> {
    Ok(base64_run(&run))
}
