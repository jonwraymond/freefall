//! The safety gate's fast path as a plain library (no PyO3): `fast_name_ok`
//! (a field name the fast path understands and that names nothing sensitive),
//! `SENSITIVE_FIELD`, `fast_field`, and the `commands.py` element helpers they
//! stand on. `fastpath-rs` re-exports it; the routine planner reads the same
//! checks here.
//!
//! The risk words come from `freefall-risk`. The Nd category and the scripts
//! are generated tables (`tables.rs`): Rust's own `char` methods read other
//! Unicode properties and disagree with Python.

#![forbid(unsafe_code)]

pub mod tables;

use freefall_pycompat::re::PyRe;
use freefall_pycompat::text::lower;
use freefall_pycompat::text::repr;
use freefall_pycompat::text::strip;
use freefall_pytext::is_alpha;
use serde_json::{Map, Value};
use std::sync::OnceLock;

pub use tables::{FAST_INPUT_ROLES, NAME_KEYS, ND_RANGES, SCRIPT_RANGES, SENSITIVE_FIELD};

pub const NULL: Value = Value::Null;

/// The name Python gives a JSON value's type.
pub fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// Python's truthiness.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// `value.get(key)`: None when absent; anything but a dict is Python's AttributeError.
pub fn or<'a>(value: &'a Value, default: &'a Value) -> &'a Value {
    if truthy(value) { value } else { default }
}

/// `value[key]`: a missing key is a `KeyError`.
pub fn float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let scientific = format!("{x:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let sign = if mantissa.starts_with('-') { "-" } else { "" };
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = exponent + 1;
    if !(-4..16).contains(&exponent) {
        let fraction = if digits.len() > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        return format!(
            "{sign}{}{fraction}e{}{:02}",
            &digits[..1],
            if exponent < 0 { "-" } else { "+" },
            exponent.abs()
        );
    }
    if point <= 0 {
        format!("{sign}0.{}{digits}", "0".repeat((-point) as usize))
    } else if point as usize >= digits.len() {
        format!(
            "{sign}{digits}{}.0",
            "0".repeat(point as usize - digits.len())
        )
    } else {
        format!(
            "{sign}{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    }
}

/// `repr(value)` for a JSON value as Python prints it.
pub fn py_repr(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                float_repr(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::String(s) => repr(s),
        Value::Array(a) => {
            let items: Vec<String> = a.iter().map(py_repr).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(o) => {
            let items: Vec<String> = o
                .iter()
                .map(|(k, v)| format!("{}: {}", repr(k), py_repr(v)))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
    }
}

/// `str(value)`.
pub fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    }
}

/// `gate.SENSITIVE_FIELD`, compiled once (no flags).
pub fn sensitive_field() -> &'static PyRe {
    static RE: OnceLock<PyRe> = OnceLock::new();
    RE.get_or_init(|| PyRe::plain(SENSITIVE_FIELD))
}

/// `unicodedata.category(ch) == "Nd"`: a decimal digit.
pub fn is_nd(ch: char) -> bool {
    let cp = ch as u32;
    ND_RANGES.iter().any(|&(a, b)| cp >= a && cp <= b)
}

/// The first known script whose name the character's Unicode name starts with.
pub fn script_of(ch: char) -> Option<&'static str> {
    let cp = ch as u32;
    SCRIPT_RANGES
        .iter()
        .find(|(_, ranges)| ranges.iter().any(|&(a, b)| cp >= a && cp <= b))
        .map(|(script, _)| *script)
}

pub fn element(el: &Value) -> Result<&Map<String, Value>, String> {
    el.as_object().ok_or_else(|| {
        format!(
            "AttributeError: '{}' object has no attribute 'get'",
            type_name(el)
        )
    })
}

/// The element's string names in `NAME_KEYS` order, stripped, the empty ones left out.
pub fn named_strings(el: &Map<String, Value>) -> impl Iterator<Item = &str> {
    NAME_KEYS
        .iter()
        .filter_map(|k| el.get(*k))
        .filter_map(Value::as_str)
        .map(strip)
        .filter(|s| !s.is_empty())
}

pub fn element_name(el: &Map<String, Value>) -> String {
    named_strings(el).next().unwrap_or_default().to_string()
}

pub fn element_dialog(el: &Map<String, Value>) -> String {
    el.get("dialog")
        .and_then(Value::as_str)
        .map(strip)
        .unwrap_or_default()
        .to_string()
}

pub fn element_names(el: &Map<String, Value>) -> Vec<String> {
    let mut out: Vec<String> = named_strings(el).map(str::to_string).collect();
    if out.is_empty() {
        out.extend(
            el.get("ancestor")
                .and_then(Value::as_str)
                .map(strip)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        );
    }
    out
}

/// `fast_name_ok`: fails closed on digits, fewer than two letters, a script
/// the word lists do not cover, Latin mixed with Cyrillic, a risk word or a
/// sensitive stem in any reading.
pub fn fast_name_ok(text: &str) -> bool {
    let n = freefall_risk::normalize(text);
    let letters: Vec<char> = n.chars().filter(|c| is_alpha(*c)).collect();
    if letters.len() < 2 || n.chars().any(is_nd) {
        return false;
    }
    let mut scripts: Vec<&str> = Vec::new();
    for ch in &letters {
        match script_of(*ch) {
            None => return false,
            Some(script) => {
                if !scripts.contains(&script) {
                    scripts.push(script);
                }
            }
        }
    }
    if scripts.contains(&"LATIN") && scripts.contains(&"CYRILLIC") {
        return false;
    }
    if freefall_risk::risky(text) {
        return false;
    }
    !freefall_risk::readings(text)
        .iter()
        .any(|r| sensitive_field().is_search(r))
}

/// `SafetyGate.fast_field`: an ordinary named text field the fast path may act on.
pub fn fast_field(el: &Value) -> bool {
    let Some(el) = el.as_object() else {
        return false;
    };
    let role = py_str(or(el.get("role").unwrap_or(&NULL), &NULL));
    let subrole = py_str(or(el.get("subrole").unwrap_or(&NULL), &NULL));
    if !FAST_INPUT_ROLES.contains(&role.as_str())
        || lower(&format!("{role} {subrole}")).contains("secure")
    {
        return false; // not a text field, or a secure one
    }
    if element_name(el).is_empty() || !element_dialog(el).is_empty() {
        return false; // unnamed, or in a dialog: the screen decides
    }
    let names = element_names(el);
    !names.is_empty() && names.iter().all(|n| fast_name_ok(n))
}
