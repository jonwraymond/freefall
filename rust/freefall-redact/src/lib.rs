//! `freefall.redact`'s scrubbing rules — the patterns and the helpers that
//! redact credentials from text before it is shown or logged.
//!
//! A plain library crate (no PyO3): `redact-rs` re-exports it, and the routine
//! planner (`tasks/routines.py`) redacts with it. Written on `freefall_pycompat`
//! (Python `str` and `re`), `freefall_pyurl` (`urlsplit`) and `freefall_pytext`.

#![forbid(unsafe_code)]

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use fancy_regex::Captures;
use freefall_pycompat::pattern::Flags;
use freefall_pycompat::re::{PyRe, group};
use freefall_pycompat::text::{len, prefix, suffix};
use freefall_pytext::{is_alnum, is_alpha, is_digit, is_upper};
use freefall_pyurl::urlsplit;

/// What replaces every scrubbed value (`redact.MARK`).
pub const MARK: &str = "[redacted]";
/// `redact()` looks at this much of a text and drops the rest.
pub const MAX_SCAN: usize = 64 * 1024;
pub const MIN_SECRET_LEN: usize = 8;
pub const LONG_PIECE: usize = 16;
pub const BASE64_MIN: usize = 20;
pub const AUTH_SCHEMES: &str = r"(?:Token|ApiKey|API-Key|OAuth|Digest|Negotiate|Hawk|Mutual|HOBA|MAC|HMAC|AWS4-HMAC-SHA256|SCRAM-SHA-[0-9]+)";

pub enum Repl {
    /// `\1` + `MARK`, with the separator Python writes between them.
    Group1(&'static str),
    Mark,
}

pub struct Rule {
    pub re: PyRe,
    pub repl: Repl,
}

impl Rule {
    fn apply(&self, text: &str) -> String {
        match self.repl {
            Repl::Group1(sep) => self
                .re
                .sub(text, 0, |c| format!("{}{sep}{MARK}", group(c, 1))),
            Repl::Mark => self.re.sub(text, 0, |_| MARK.to_string()),
        }
    }
}

pub fn rule(pattern: impl AsRef<str>, ignore_case: bool, repl: Repl) -> Rule {
    let pattern = pattern.as_ref();
    let re = if ignore_case {
        PyRe::new(
            pattern,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        )
    } else {
        PyRe::plain(pattern)
    };
    Rule { re, repl }
}

pub const I: bool = true;

/// `_PATTERNS`, in order.
pub fn patterns() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        vec![
            // Authorization: Bearer <token>, Basic <token>
            rule(r#"\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=\-]{6,}"#, I, Repl::Group1(" ")),
            // Authorization: <scheme> <token>: scrub the token, keep the scheme word.
            rule(
                r#"(authorization"?\s*[:=]\s*"?"#.to_string() + AUTH_SCHEMES + r#"\s+)[^\s"',;&}]{6,}"#,
                I,
                Repl::Group1(""),
            ),
            // Authorization: a value of no listed scheme: nothing of it survives.
            rule(
                r#"(authorization"?\s*[:=]\s*"?)(?!\s*(?:(?:Bearer|Basic)|"#.to_string()
                    + AUTH_SCHEMES
                    + r#")\b)[^\r\n"']+"#,
                I,
                Repl::Group1(""),
            ),
            // ?key=... &api_key=... &access_token=..., and the signature of a signed URL.
            rule(
                r#"([?&;](?:key|api[_-]?key|apikey|access[_-]?token|token|secret|sig|signature|x-amz-signature|x-amz-security-token|x-amz-credential|x-goog-signature|x-goog-credential)=)[^&\s"'<>]+"#,
                I,
                Repl::Group1(""),
            ),
            // api-key: *** x-api-key=..., "api_key": "..."
            rule(
                r#"((?:x-goog-api-key|x-api-key|api[_-]?key|access[_-]?token|authorization)"?\s*[:=]\s*"?)(?!Bearer\b|Basic\b|"#
                    .to_string()
                    + AUTH_SCHEMES
                    + r#"\b)[^\s"',;&}]{6,}"#,
                I,
                Repl::Group1(""),
            ),
            // Signature=... outside a query, and Azure connection-string secrets.
            rule(
                r#"(\b(?:signature|accountkey|sharedaccesskey|sharedaccesssignature)"?\s*=\s*"?)[^\s"',;&}]{6,}"#,
                I,
                Repl::Group1(""),
            ),
            rule(r"\bsk-[A-Za-z0-9_\-]{8,}", !I, Repl::Mark),
            rule(r"\bxox[abposr]-[A-Za-z0-9\-]{8,}", !I, Repl::Mark),
            rule(r"\bvck_[A-Za-z0-9_\-]{16,}", !I, Repl::Mark),
            rule(r"\bAIza[0-9A-Za-z_\-]{30,}", !I, Repl::Mark),
            rule(
                r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]{4,}",
                !I,
                Repl::Mark,
            ),
        ]
    })
}

/// The module's other patterns, compiled once.
pub struct Res {
    pub keyish_run: PyRe,
    pub support_id: PyRe,
    pub id_label: PyRe,
    pub url: PyRe,
    pub split: PyRe,
    pub alnum: PyRe,
    pub token: PyRe,
}

pub fn res() -> &'static Res {
    static RES: OnceLock<Res> = OnceLock::new();
    RES.get_or_init(|| Res {
        keyish_run: PyRe::plain(r"(?<![A-Za-z0-9_\-*+/=])[A-Za-z0-9_\-*+/=]{12,}(?![A-Za-z0-9_\-*+/=])"),
        support_id: PyRe::new(r"(?:req_|gen-)[A-Za-z0-9]", Flags { ignore_case: true, ..Default::default() }),
        id_label: PyRe::new(
            r#"\b(?:request[\s_-]?id|cf[\s_-]?ray|trace[\s_-]?id|trace|correlation[\s_-]?id)["']?\s*(?:[:=]|is)?\s*["'`]?\s*$"#,
            Flags { ignore_case: true, ..Default::default() },
        ),
        url: PyRe::plain(r#"\b[A-Za-z][A-Za-z0-9+.\-]*://[^\s'"<>]+"#),
        split: PyRe::plain(r"[-_*+/=]"),
        alnum: PyRe::plain(r"[A-Za-z0-9]"),
        token: PyRe::plain(r"[^\s]+"),
    })
}

/// `redact.redact(text)` with `values` as the configured secrets.
pub fn redact(text: &str, values: &[String]) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let mut text = prefix(text, MAX_SCAN).to_string();
    // Longest first: a short prefix value replaced first would leave the tail
    // of a longer secret it prefixes visible.
    let mut values: Vec<&str> = values
        .iter()
        .map(String::as_str)
        .filter(|v| len(v) >= MIN_SECRET_LEN)
        .collect();
    values.sort_unstable();
    values.dedup();
    values.sort_by_key(|v| Reverse(len(v)));
    for value in values {
        if text.contains(value) {
            text = text.replace(value, MARK);
        }
    }
    if text.contains("://") {
        text = scrub_url_tokens(&text);
    }
    for r in patterns() {
        text = r.apply(&text);
    }
    text
}

/// `_TOKEN.sub(_scrub_url_credentials, text)`: every run of non-space
/// characters, scrubbed.
pub fn scrub_url_tokens(text: &str) -> String {
    res()
        .token
        .sub(text, 0, |c| scrub_url_credentials(group(c, 0)))
}

/// `_scrub_url_credentials`: user:password@ in a URL. The password may hold
/// "/" or "@", so scrub from the first :// to the last "@" of the token.
pub fn scrub_url_credentials(token: &str) -> String {
    let Some(start) = token.find("://") else {
        return token.to_string();
    };
    let Some(at) = token.rfind('@') else {
        return token.to_string();
    };
    if at < start + 3 {
        return token.to_string();
    }
    format!("{}://{MARK}{}", &token[..start], &token[at..])
}

/// `scrub_long_tokens(text)`.
pub fn scrub_long(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let text = prefix(text, MAX_SCAN);
    res().keyish_run.sub(text, 0, |c| scrub_keyish(c, text))
}

pub fn scrub_keyish(c: &Captures<'_, str>, text: &str) -> String {
    let run = group(c, 0);
    if is_support_id(c, text) {
        return run.to_string();
    }
    if run.contains("****") && res().alnum.is_search(run) {
        return MARK.to_string(); // a masked key: what is left of it still identifies it
    }
    if res().split.split(run).into_iter().any(random_piece) {
        return MARK.to_string();
    }
    if run.contains(['+', '/', '=']) && base64_run(run) {
        return MARK.to_string();
    }
    run.to_string()
}

/// `_is_support_id`: a request or generation id, or a value right after a
/// request or trace label in the 40 characters before it.
pub fn is_support_id(c: &Captures<'_, str>, text: &str) -> bool {
    let run = group(c, 0);
    if res().support_id.match_(run).is_some() {
        return true;
    }
    let start = c.get(0).map(|m| m.start()).unwrap_or(0);
    // `match.string[max(0, match.start() - 40) : match.start()]`: the last 40
    // code points before the run (`suffix` is `s[n:]`, not the last n).
    let before = &text[..start];
    res()
        .id_label
        .is_search(suffix(before, len(before).saturating_sub(40)))
}

/// `_looks_random`: the random part of a key.
pub fn random_piece(piece: &str) -> bool {
    if len(piece) < LONG_PIECE {
        return false;
    }
    let digits = piece.chars().filter(|c| is_digit(*c)).count();
    let letters = piece.chars().filter(|c| is_alpha(*c)).count();
    digits >= 2 && letters >= 2 && distinct(piece) >= 10
}

pub fn distinct(s: &str) -> usize {
    s.chars().collect::<BTreeSet<char>>().len()
}

/// `_looks_base64`: a run with "+", "/" or "=" that reads as one base64 secret.
pub fn base64_run(run: &str) -> bool {
    let compact: String = run.chars().filter(|c| is_alnum(*c)).collect();
    if len(&compact) < BASE64_MIN || !random_piece(&compact) {
        return false;
    }
    let kinds: Vec<u8> = compact
        .chars()
        .map(|c| {
            if is_digit(c) {
                b'd'
            } else if is_upper(c) {
                b'u'
            } else {
                b'l'
            }
        })
        .collect();
    let switches = kinds.windows(2).filter(|w| w[0] != w[1]).count();
    switches as f64 >= 0.3 * len(&compact) as f64
}

/// `_url_end`, as a byte offset.
pub fn url_end_of(url: &str) -> usize {
    let b = url.as_bytes();
    let mut end = b.len();
    // A host never holds "(" or ")": "https://h:8443(proxy)" ends at the "(".
    // Python's `url.find("://") + 3` is 2 when there is no scheme.
    let host_start = match url.find("://") {
        Some(i) => i + 3,
        None => url.char_indices().nth(2).map_or(b.len(), |(i, _)| i),
    };
    let at = |c: &str, hi: usize| {
        url.get(host_start..hi)
            .and_then(|w| w.find(c))
            .map(|i| host_start + i)
    };
    let host_end = ["/", "?", "#"]
        .iter()
        .filter_map(|c| at(c, b.len()))
        .min()
        .unwrap_or(end);
    if let Some(p) = ["(", ")"].iter().filter_map(|c| at(c, host_end)).min() {
        end = p;
    }
    let mut open_at: Vec<usize> = Vec::new();
    for (i, &ch) in b.iter().enumerate().take(end) {
        if ch == b'(' {
            open_at.push(i);
        } else if ch == b')' && open_at.pop().is_none() {
            // closes a "(" before the URL: the URL ends here
            end = i;
            break;
        }
    }
    if let Some(&first) = open_at.first()
        && first < end
    {
        end = first;
    }
    while end > 0 && b".,;:!?".contains(&b[end - 1]) {
        end -= 1;
    }
    end
}

/// `_URL.sub(_url_origin, text)`: every URL cut to scheme://host[:port].
pub fn cut_urls(text: &str) -> String {
    res().url.sub(text, 0, url_origin_of)
}

pub fn url_origin_of(c: &Captures<'_, str>) -> String {
    let whole = group(c, 0);
    let end = url_end_of(whole);
    let mut url = whole[..end].to_string();
    let mut tail = whole[end..].to_string();
    // The tail is outside the URL but may hold another one after a ")".
    if !tail.is_empty() && tail.contains("://") {
        tail = cut_urls(&tail);
    }
    let scheme_end = url.find("://").map_or(-1_isize, |i| i as isize);
    let at = url.rfind('@').map_or(-1_isize, |i| i as isize);
    if at > scheme_end {
        // user:password@ (already scrubbed by redact) is dropped
        url = format!(
            "{}{}",
            &url[..scheme_end as usize + 3],
            &url[at as usize + 1..]
        );
    }
    let Ok(parts) = urlsplit(&url) else {
        return format!("[url]{tail}");
    };
    let Ok(port) = parts.port() else {
        return format!("[url]{tail}");
    };
    let Some(host) = parts.hostname() else {
        return format!("[url]{tail}");
    };
    if host.is_empty() {
        return format!("[url]{tail}");
    }
    let rest = if !parts.path.trim_matches('/').is_empty()
        || !parts.query.is_empty()
        || !parts.fragment.is_empty()
    {
        "/\u{2026}"
    } else {
        ""
    };
    let port = match port {
        Some(p) if p != 0 => format!(":{p}"),
        _ => String::new(),
    };
    format!("{}://{host}{port}{rest}{tail}", parts.scheme)
}

/// `s[:n]`: a Python slice, where a negative n counts from the end.
pub fn py_slice(s: &str, n: i64) -> String {
    if n >= 0 {
        prefix(s, n as usize).to_string()
    } else {
        let keep = len(s) as i128 + n as i128;
        if keep <= 0 {
            String::new()
        } else {
            prefix(s, keep as usize).to_string()
        }
    }
}
