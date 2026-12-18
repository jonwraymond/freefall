//! The Rust port of `app_notes.py`'s validation: how app names are compared,
//! the shown-name hint for a running app, and the two checks the store makes
//! before it writes anything.
//!
//! Python's text rules are carried by hand: `str.strip()` and `str.lower()`
//! (pycompat), `str.isprintable()` (pytext) and `len()` in code points.

#![forbid(unsafe_code)]

use freefall_pycompat::text;
use freefall_pytext::is_printable;
use serde_json::Value;

const MAX_CHARS: usize = 200;
const MAX_APP_NAME: usize = 256;

/// Python's name for a JSON value's type (the recorder's codec objects read as
/// the values they stand for).
fn type_name(v: &Value) -> &'static str {
    match v {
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
        Value::Object(o) => match o.keys().next().map(String::as_str) {
            Some("$num") => "float",
            Some("$int") => "int",
            Some("$tuple") => "tuple",
            _ => "dict",
        },
    }
}

/// Python's `app_key(name)` for a value that may not be a str: `name.strip()`
/// is the first thing it does, so anything else raises.
fn app_key(name: &Value) -> Result<String, String> {
    match name.as_str() {
        Some(s) => Ok(app_key_str(s)),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute 'strip'",
            type_name(name)
        )),
    }
}

/// `app_key`: case, spaces and a trailing `.app` or `.exe` do not matter;
/// matching is exact otherwise.
fn app_key_str(name: &str) -> String {
    let mut key = text::lower(text::strip(name));
    for suffix in [".app", ".exe"] {
        if let Some(without) = key.strip_suffix(suffix) {
            key = without.to_string();
        }
    }
    text::strip(&key).to_string()
}

/// `for bundle, shown in running` over one element, with Python's iteration:
/// a str iterates its characters, a dict its keys, and anything else is not
/// iterable.
fn unpack_pair(pair: &Value) -> Result<(Value, Value), String> {
    let items: Vec<Value> = match pair {
        Value::Array(items) => items.clone(),
        Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        Value::Object(o) => match (o.keys().next().map(String::as_str), o.values().next()) {
            (Some("$tuple"), Some(Value::Array(items))) => items.clone(),
            _ => o.keys().map(|k| Value::String(k.clone())).collect(),
        },
        other => {
            return Err(format!(
                "TypeError: cannot unpack non-iterable {} object",
                type_name(other)
            ));
        }
    };
    match items.len() {
        2 => Ok((items[0].clone(), items[1].clone())),
        n if n > 2 => Err("ValueError: too many values to unpack (expected 2)".to_string()),
        n => Err(format!(
            "ValueError: not enough values to unpack (expected 2, got {n})"
        )),
    }
}

fn printable(s: &str) -> bool {
    s.chars().all(is_printable)
}

/// Port of `app_key_flat` (`rust/oracles/app_notes/app_notes.py:14`).
pub fn app_key_flat(name: String) -> Result<String, String> {
    Ok(app_key_str(&name))
}

/// Port of `shown_name_hint_flat` (`rust/oracles/app_notes/app_notes.py:19`):
/// the name macOS shows for a running app that `app` names only by its bundle.
pub fn shown_name_hint_flat(app: String, running: Vec<Value>) -> Result<Option<String>, String> {
    let key = app_key_str(&app);
    for pair in &running {
        let (bundle, shown) = unpack_pair(pair)?;
        if !key.is_empty() && app_key(&bundle)? == key && app_key(&shown)? != key {
            return Ok(Some(shown.as_str().unwrap_or_default().to_string()));
        }
    }
    Ok(None)
}

/// Port of `check_app_flat` (`rust/oracles/app_notes/app_notes.py:24`).
pub fn check_app_flat(name: String) -> Result<String, String> {
    if app_key_str(&name).is_empty() {
        return Err("ValueError: app name is empty".to_string());
    }
    let name = text::strip(&name);
    if text::len(name) > MAX_APP_NAME || !printable(name) {
        return Err(format!(
            "ValueError: app name must be printable and at most {MAX_APP_NAME} characters"
        ));
    }
    Ok(name.to_string())
}

/// Port of `check_line_flat` (`rust/oracles/app_notes/app_notes.py:32`).
pub fn check_line_flat(line: String) -> Result<String, String> {
    if text::strip(&line).is_empty() {
        return Err("ValueError: note is empty".to_string());
    }
    let line = text::strip(&line);
    if !printable(line) {
        return Err("ValueError: a note is one line of plain text".to_string());
    }
    if text::len(line) > MAX_CHARS {
        return Err(format!(
            "ValueError: a note is at most {MAX_CHARS} characters"
        ));
    }
    Ok(line.to_string())
}
