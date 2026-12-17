//! The Rust port of `rust/oracles/links/`: `freefall.open_links` (the URL rules
//! for `open`) and `freefall.tlds` (the IANA root-zone table).
//!
//! Text is read as Python reads it: `freefall_pycompat` for `str.strip`,
//! `str.lower`, `str.isprintable`, `isdigit` of every script and `\w`;
//! `freefall_pyurl` for `urllib.parse.urlsplit` and `unquote`, which
//! `link_error` is written on. The patterns are kept as Python writes them.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use freefall_pycompat::re::PyRe;
use freefall_pycompat::text::{digit_value, is_printable, is_space, lower, strip};
use freefall_pyurl::{partition, rpartition, unquote, urlsplit};

mod tlds;

/// `freefall.open_links.REFUSED`.
pub const REFUSED: &str = "open_scheme_refused: use an HTTP or HTTPS link or a mailto draft";
/// `freefall.open_links.INVALID`.
pub const INVALID: &str = "open_invalid_url: check the address and encode spaces as %20";

/// Port of `instant_link` (`rust/oracles/links/links.py:16`).
///
/// A bare name becomes an https link only when it parses as a host whose
/// top-level domain is real; bundle identifiers (`com.apple.Mail`) and common
/// file suffixes (`Notes.app`) stay names. An explicit scheme is recognized
/// even when invalid, so the planner never retries it.
pub fn instant_link(name: String) -> Result<Option<String>, String> {
    // host = re.split(r"[/#?]", name, maxsplit=1)[0]
    let host = match name.find(['/', '#', '?']) {
        Some(i) => &name[..i],
        None => name.as_str(),
    };
    // domain, _, port = host.partition(":")
    let (domain, _, port) = partition(host, ':');
    let low = lower(domain);
    const BUNDLE_PREFIXES: [&str; 4] = ["com.", "org.", "net.", "io."];
    const APP_SUFFIXES: [&str; 7] = [".app", ".exe", ".txt", ".md", ".pdf", ".docx", ".xlsx"];
    // Preserve bundle identifiers and common local names such as Notes.app.
    let mut local =
        BUNDLE_PREFIXES.iter().any(|p| low.starts_with(p)) && domain.matches('.').count() >= 2;
    local |= APP_SUFFIXES.iter().any(|s| low.ends_with(s));
    // real = domain.rpartition(".")[2].lower() in TLDS
    let (_, _, last) = rpartition(domain, '.');
    let real = tlds::contains(&lower(last));
    if !local && real && is_domain(domain) && (port.is_empty() || is_decimal(port)) {
        return Ok(Some(format!("https://{name}")));
    }
    Ok(scheme_at_start(&name).then(|| name.clone()))
}

/// `is_tld` (`rust/oracles/links/links.py:26`): `label.lower() in TLDS`.
pub fn is_tld(label: String) -> Result<bool, String> {
    Ok(tlds::contains(&lower(&label)))
}

/// Port of `link_error` (`rust/oracles/links/links.py:21`).
///
/// `None` for a plain app or folder name (the client resolves it) and for an
/// address that may open; `REFUSED` for a scheme other than http, https and
/// mailto; `INVALID` for a malformed or unsafe address.
pub fn link_error(name: String) -> Result<Option<String>, String> {
    let name = strip(&name);
    // Plain app and folder names are resolved by the client as before.
    if !scheme_at_start(name) {
        return Ok(None);
    }
    let scheme = lower(partition(name, ':').0);
    if scheme != "http" && scheme != "https" && scheme != "mailto" {
        return Ok(Some(REFUSED.to_string()));
    }
    // re.search(r'[\s\\\"<>]|%(?![0-9a-fA-F]{2})', name) or not unquote(name).isprintable()
    if has_unsafe_chars(name) || !is_printable(&unquote(name)) {
        return Ok(Some(INVALID.to_string()));
    }
    let invalid = || Ok(Some(INVALID.to_string()));
    let url = match urlsplit(name) {
        Ok(u) => u,
        Err(_) => return invalid(),
    };
    if url.scheme == "mailto" {
        // Only ordinary draft fields. Never allow arbitrary mail-client options.
        if name[7..].starts_with("//") || name.contains('#') || !mailto_path(&url.path) {
            return invalid();
        }
        if !url.query.is_empty()
            && url.query.split('&').any(|field| {
                let (key, _, _) = partition(field, '=');
                !matches!(lower(key).as_str(), "subject" | "body") || !field.contains('=')
            })
        {
            return invalid();
        }
        return Ok(None);
    }
    // not url.hostname or "@" in url.netloc or "%" in url.netloc or url.port == 0
    // or url.netloc.endswith(":")   (a port Python cannot read raises ValueError)
    let Ok(port) = url.port() else {
        return invalid();
    };
    if url.hostname().is_none()
        || url.netloc.contains('@')
        || url.netloc.contains('%')
        || port == Some(0)
        || url.netloc.ends_with(':')
    {
        return invalid();
    }
    Ok(None)
}

/// `SCHEME.match(name)` with `SCHEME = ^[a-zA-Z][a-zA-Z0-9+.-]*:`.
fn scheme_at_start(name: &str) -> bool {
    let b = name.as_bytes();
    match b.first() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'+' | b'.' | b'-')) {
        i += 1;
    }
    b.get(i) == Some(&b':')
}

/// `_DOMAIN.fullmatch(domain)` with `_DOMAIN` compiled `re.I | re.ASCII`:
/// `(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}`. The class is
/// ASCII under `re.ASCII`, and the last dot-separated segment is the TLD.
fn is_domain(domain: &str) -> bool {
    let b = domain.as_bytes();
    if !b.is_ascii() {
        return false;
    }
    let labels: Vec<&[u8]> = b.split(|&c| c == b'.').collect();
    let Some((tld, heads)) = labels.split_last() else {
        return false;
    };
    if heads.is_empty() {
        return false;
    }
    let alnum = |c: u8| c.is_ascii_alphanumeric();
    heads.iter().all(|l| is_label(l, alnum))
        && (2..=63).contains(&tld.len())
        && tld.iter().all(u8::is_ascii_alphabetic)
}

/// `[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?`: 1 to 63 characters, alphanumeric at
/// both ends, hyphens between.
fn is_label(l: &[u8], alnum: impl Fn(u8) -> bool) -> bool {
    match l.len() {
        1 => alnum(l[0]),
        2..=63 => {
            alnum(l[0])
                && alnum(l[l.len() - 1])
                && l[1..l.len() - 1].iter().all(|&c| alnum(c) || c == b'-')
        }
        _ => false,
    }
}

/// `str.isdecimal()`: at least one character, every one a decimal digit (Nd) of any script.
fn is_decimal(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| digit_value(c).is_some())
}

/// `re.search(r'[\s\\\"<>]|%(?![0-9a-fA-F]{2})', name)`: Python whitespace, a
/// backslash, a quote, an angle bracket, or a `%` that is not a hex escape.
fn has_unsafe_chars(name: &str) -> bool {
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if is_space(c) || matches!(c, '\\' | '"' | '<' | '>') {
            return true;
        }
        if c == '%' {
            let hex = |j: usize| chars.get(j).is_some_and(char::is_ascii_hexdigit);
            if !(hex(i + 1) && hex(i + 2)) {
                return true;
            }
        }
    }
    false
}

/// `re.fullmatch(r"[^@/:,;?&%]+@[\w.-]+", url.path)`: one address of ordinary
/// characters, `@`, a host of word characters, dots and hyphens.
fn mailto_path(path: &str) -> bool {
    static RE: OnceLock<PyRe> = OnceLock::new();
    RE.get_or_init(|| PyRe::plain(r"[^@/:,;?&%]+@[\w.-]+"))
        .is_full(path)
}
