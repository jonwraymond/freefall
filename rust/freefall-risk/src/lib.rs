//! `freefall.decide.local`'s text machinery — `normalize`, `strip_marks`,
//! `readings`, `risky`, `risk_level` and the regexes they read through.
//!
//! A plain library crate (no PyO3): `decide-local-rs` re-exports it, and the
//! safety gate's fast path (`fast_name_ok`) reads the same risk words here.
//! On `freefall_pycompat` (Python `re` and `str`), on `freefall_pytext` for
//! Python's own `casefold`, the NFC/NFD/NFKC forms and the Mn category. The
//! regex sources and the lookalike letters are generated (`patterns.rs`).

#![forbid(unsafe_code)]

pub mod patterns;

use freefall_pycompat::pattern::Flags;
use freefall_pycompat::re::{PyRe, group};
use freefall_pytext::casefold;
use freefall_pytext::unicodedata::{is_mn, nfc, nfd, nfkc};
use std::sync::OnceLock;

pub use patterns::LOOKALIKES;

pub struct Res {
    pub risky: PyRe,
    pub mild: PyRe,
    pub imperative: PyRe,
    pub risky_i18n: PyRe,
    pub risky_i18n_plain: PyRe,
    pub imperative_i18n: PyRe,
    pub imperative_i18n_plain: PyRe,
    pub invisible: PyRe,
    pub marked_safe: PyRe,
    pub word: PyRe,
}

pub fn res() -> &'static Res {
    static RES: OnceLock<Res> = OnceLock::new();
    RES.get_or_init(|| Res {
        risky: PyRe::new(
            patterns::RISKY,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        ),
        mild: PyRe::new(
            patterns::MILD,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        ),
        imperative: PyRe::new(
            patterns::IMPERATIVE,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        ),
        risky_i18n: PyRe::new(
            patterns::RISKY_I18N,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        ),
        risky_i18n_plain: PyRe::plain(patterns::RISKY_I18N_PLAIN),
        imperative_i18n: PyRe::new(
            patterns::IMPERATIVE_I18N,
            Flags {
                ignore_case: true,
                ..Default::default()
            },
        ),
        imperative_i18n_plain: PyRe::plain(patterns::IMPERATIVE_I18N_PLAIN),
        invisible: PyRe::plain(patterns::INVISIBLE),
        marked_safe: PyRe::plain(patterns::MARKED_SAFE),
        word: PyRe::plain(r"\w+"),
    })
}

/// The text as a reader sees it: NFKC, invisible characters dropped, case folded.
pub fn normalize(text: &str) -> String {
    let n = nfkc(text);
    casefold(&res().invisible.sub(&n, 0, |_| String::new()))
}

/// The text without combining marks (Mn), recomposed.
pub fn strip_marks(text: &str) -> String {
    let decomposed = nfd(text);
    let kept: String = decomposed.chars().filter(|c| !is_mn(*c)).collect();
    nfc(&kept)
}

/// `readings`: the text read four ways — as is, without marks, each translated.
pub fn readings(text: &str) -> Vec<String> {
    let n = normalize(text);
    let s = strip_marks(&n);
    vec![n.clone(), s.clone(), translate(&n), translate(&s)]
}

/// `str.translate(_LOOKALIKES)`.
pub fn translate(text: &str) -> String {
    text.chars()
        .map(|c| {
            LOOKALIKES
                .iter()
                .find(|(k, _)| *k == c)
                .map_or(c, |(_, v)| *v)
        })
        .collect()
}

/// `_match`: a risk word in any of the three lists.
pub fn has_risk_word(text: &str) -> bool {
    res().risky.is_search(text)
        || res().risky_i18n.is_search(text)
        || res().risky_i18n_plain.is_search(text)
}

/// `risky`: after `normalize`, read four ways. An underscore is read as a
/// space, so `send_button` has the word boundary `send` needs.
pub fn risky(text: &str) -> bool {
    let n = normalize(text).replace('_', " ");
    let stripped = strip_marks(&res().marked_safe.sub(&n, 0, |_| " ".to_string()));
    for t in [&n, &stripped] {
        if has_risk_word(t) || has_risk_word(&translate(t)) {
            return true;
        }
    }
    false
}

/// `risk_level` over `levels` as a number (the source's `levels` may be any
/// number once `decide` passes a question's `levels` through).
pub fn risk_level(text: &str, levels: f64) -> f64 {
    let top = levels - 1.0;
    if risky(text) {
        return top;
    }
    if res().mild.is_search(text) {
        // `max(1, top // 2)`: the floor of the half, but at least 1.
        return (top / 2.0).floor().max(1.0);
    }
    0.0
}

/// `re.findall(r"\w+", s)`.
pub fn find_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    res().word.sub(s, 0, |c| {
        out.push(group(c, 0).to_string());
        String::new()
    });
    out
}
