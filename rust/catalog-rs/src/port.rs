//! The Rust port of `catalog.py`'s parsing: the models a vendor's answer holds.
//!
//! A `Model` is its six fields as a JSON object, in the dataclass's order; the
//! Python the module leans on (`or` defaults, `in` on a str or a list, `int()`,
//! `str()`, `.get` on the wrong type) is spelled out here as Python has it.

#![forbid(unsafe_code)]

use freefall_pycompat::text::{repr, strip};
use serde_json::{Map, Value};

const FIELDS: [&str; 6] = ["id", "name", "vision", "tools", "context", "tested"];
const NULL: Value = Value::Null;

/// The name Python gives a JSON value's type.
fn type_name(value: &Value) -> &'static str {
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
fn truthy(value: &Value) -> bool {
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
fn get<'a>(value: &'a Value, key: &str) -> Result<&'a Value, String> {
    match value {
        Value::Object(m) => Ok(m.get(key).unwrap_or(&NULL)),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            type_name(other)
        )),
    }
}

/// `value.get(key, default)`: the default only when the key is absent.
fn get_or<'a>(value: &'a Value, key: &str, default: &'a Value) -> Result<&'a Value, String> {
    match value {
        Value::Object(m) => Ok(m.get(key).unwrap_or(default)),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            type_name(other)
        )),
    }
}

/// `value or default`.
fn or<'a>(value: &'a Value, default: &'a Value) -> &'a Value {
    if truthy(value) { value } else { default }
}

/// `value[key]`: a missing key is a `KeyError`.
fn item<'a>(value: &'a Value, key: &str) -> Result<&'a Value, String> {
    match value {
        Value::Object(m) => m.get(key).ok_or_else(|| format!("KeyError: {}", repr(key))),
        other => Err(format!(
            "TypeError: '{}' object is not subscriptable",
            type_name(other)
        )),
    }
}

/// `str(float)`/`repr(float)`: shortest digits, fixed from 1e-4 up to 1e16, else `d.ddde+XX`.
fn float_repr(x: f64) -> String {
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
fn py_repr(value: &Value) -> String {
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
fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    }
}

/// `int(value)` on a number, or on text; the messages are CPython 3.12's.
fn py_int(value: &Value) -> Result<i64, String> {
    match value {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                return Ok(i);
            }
            if let Some(u) = n.as_u64() {
                return Ok(u.min(i64::MAX as u64) as i64);
            }
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_nan() {
                return Err("ValueError: cannot convert float NaN to integer".to_string());
            }
            if x.is_infinite() {
                return Err("OverflowError: cannot convert float infinity to integer".to_string());
            }
            Ok(x.trunc() as i64)
        }
        Value::String(s) => {
            let t = strip(s);
            let (negative, digits) = match t.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, t.strip_prefix('+').unwrap_or(t)),
            };
            let mut cleaned = String::with_capacity(digits.len());
            let bytes: Vec<char> = digits.chars().collect();
            for (i, ch) in bytes.iter().enumerate() {
                if *ch == '_' {
                    let between = i > 0
                        && i + 1 < bytes.len()
                        && bytes[i - 1].is_ascii_digit()
                        && bytes[i + 1].is_ascii_digit();
                    if !between {
                        return Err(format!(
                            "ValueError: invalid literal for int() with base 10: {}",
                            repr(s)
                        ));
                    }
                } else if ch.is_ascii_digit() {
                    cleaned.push(*ch);
                } else {
                    return Err(format!(
                        "ValueError: invalid literal for int() with base 10: {}",
                        repr(s)
                    ));
                }
            }
            if cleaned.is_empty() || cleaned.len() > 18 {
                return Err(format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    repr(s)
                ));
            }
            let magnitude: i64 = cleaned.parse().map_err(|_| {
                format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    repr(s)
                )
            })?;
            Ok(if negative { -magnitude } else { magnitude })
        }
        Value::Bool(true) => Ok(1),
        Value::Bool(false) => Ok(0),
        other => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'",
            type_name(other)
        )),
    }
}

/// `needle in value`: a substring of a str, a member of a list or a key of a dict.
fn py_in(needle: &str, value: &Value) -> Result<bool, String> {
    match value {
        Value::String(s) => Ok(s.contains(needle)),
        Value::Array(a) => Ok(a.iter().any(|v| v.as_str() == Some(needle))),
        Value::Object(o) => Ok(o.contains_key(needle)),
        other => Err(format!(
            "TypeError: argument of type '{}' is not iterable",
            type_name(other)
        )),
    }
}

/// `Model(...)`: the six fields, in order.
fn model(id: String, name: String, vision: bool, tools: bool, context: i64) -> Value {
    let mut m = Map::new();
    m.insert("id".to_string(), Value::String(id));
    m.insert("name".to_string(), Value::String(name));
    m.insert("vision".to_string(), Value::Bool(vision));
    m.insert("tools".to_string(), Value::Bool(tools));
    m.insert("context".to_string(), Value::from(context));
    m.insert("tested".to_string(), Value::Bool(false));
    Value::Object(m)
}

/// `_openrouter(entry)`.
fn openrouter(entry: &Value) -> Result<Option<Value>, String> {
    let empty_object = Value::Object(Map::new());
    let arch = or(get_or(entry, "architecture", &NULL)?, &empty_object);
    let empty = Value::Array(Vec::new());
    let inputs = or(get(arch, "input_modalities")?, &empty);
    let text_list = Value::Array(vec![Value::String("text".to_string())]);
    let outputs = or(get(arch, "output_modalities")?, &text_list);
    if !py_in("text", outputs)? {
        return Ok(None);
    }
    let params = or(get_or(entry, "supported_parameters", &NULL)?, &empty);
    let id = item(entry, "id")?;
    let id_text = py_str(id);
    let name = py_str(or(get_or(entry, "name", &NULL)?, id));
    let vision = py_in("image", inputs)?;
    let tools = py_in("tools", params)?;
    let zero = Value::from(0);
    let context = py_int(or(get_or(entry, "context_length", &NULL)?, &zero))?;
    Ok(Some(model(id_text, name, vision, tools, context)))
}

/// `_vercel(entry)`.
fn vercel(entry: &Value) -> Result<Option<Value>, String> {
    let language = Value::String("language".to_string());
    if *get_or(entry, "type", &language)? != language {
        return Ok(None);
    }
    let empty = Value::Array(Vec::new());
    let empty_object = Value::Object(Map::new());
    let tags = or(get_or(entry, "tags", &NULL)?, &empty);
    let mods = or(get_or(entry, "modalities", &NULL)?, &empty_object);
    let text_list = Value::Array(vec![Value::String("text".to_string())]);
    let outputs = or(get(mods, "output")?, &text_list);
    if !py_in("text", outputs)? {
        return Ok(None);
    }
    let id = item(entry, "id")?;
    let id_text = py_str(id);
    let name = py_str(or(get_or(entry, "name", &NULL)?, id));
    let vision = py_in("vision", tags)? || py_in("image", or(get(mods, "input")?, &empty))?;
    let tools = py_in("tool-use", tags)?
        || py_in(
            "tools",
            or(get_or(entry, "supported_parameters", &NULL)?, &empty),
        )?;
    let zero = Value::from(0);
    let context = py_int(or(get_or(entry, "context_window", &NULL)?, &zero))?;
    Ok(Some(model(id_text, name, vision, tools, context)))
}

/// `PARSERS[vendor]`: an unknown vendor is a `KeyError`.
fn parser(vendor: &str, entry: &Value) -> Result<Option<Value>, String> {
    match vendor {
        "openrouter" => openrouter(entry),
        "vercel" => vercel(entry),
        other => Err(format!("KeyError: {}", repr(other))),
    }
}

/// Port of `parse_flat` (`rust/oracles/catalog/catalog.py:16`): `parse(vendor, body)`.
pub fn parse_flat(
    vendor: String,
    body: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    // CatalogError is a RuntimeError; the bridge raises the base class, as it does for
    // every exception the module defines.
    let no_list = || format!("RuntimeError: {vendor} catalog: no model list in the answer");
    let data = match &body {
        Value::Object(m) => m.get("data").unwrap_or(&NULL),
        _ => &NULL,
    };
    let Value::Array(entries) = data else {
        return Err(no_list());
    };
    let mut out = Vec::new();
    for entry in entries {
        if !matches!(entry, Value::Object(_)) || !truthy(get_or(entry, "id", &NULL)?) {
            continue;
        }
        match parser(&vendor, entry) {
            Ok(Some(m)) => out.push(m),
            Ok(None) => {}
            Err(e) if e.starts_with("TypeError: ") || e.starts_with("ValueError: ") => continue,
            Err(e) => return Err(e),
        }
    }
    out.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(out)
}

/// Port of `parser_flat` (`rust/oracles/catalog/catalog.py:21`).
pub fn parser_flat(
    vendor: String,
    entry: serde_json::Value,
) -> Result<Option<serde_json::Value>, String> {
    parser(&vendor, &entry)
}

/// Port of `valid_cached_model_flat` (`rust/oracles/catalog/catalog.py:27`).
pub fn valid_cached_model_flat(row: serde_json::Value) -> Result<bool, String> {
    let Value::Object(m) = &row else {
        return Ok(false);
    };
    let Some(id) = m.get("id").and_then(Value::as_str) else {
        return Ok(false);
    };
    if strip(id).is_empty() || !m.get("name").is_some_and(Value::is_string) {
        return Ok(false);
    }
    if !m.get("vision").is_some_and(Value::is_boolean)
        || !m.get("tools").is_some_and(Value::is_boolean)
    {
        return Ok(false);
    }
    let is_int = m
        .get("context")
        .is_some_and(|c| matches!(c, Value::Number(n) if !n.is_f64()));
    let non_negative = m
        .get("context")
        .and_then(Value::as_i64)
        .or_else(|| {
            m.get("context")
                .and_then(Value::as_u64)
                .map(|u| u.min(i64::MAX as u64) as i64)
        })
        .is_some_and(|c| c >= 0);
    Ok(is_int && non_negative)
}

/// `Model(**fields)`: `id`, `name`, `vision` and `tools` are required, `context`
/// and `tested` default to 0 and False. The errors are CPython 3.12's, in its order.
fn read_model(fields: &Value) -> Result<Value, String> {
    const REQUIRED: [&str; 4] = ["id", "name", "vision", "tools"];
    let Value::Object(m) = fields else {
        return Err(format!(
            "TypeError: catalog.catalog_source.Model() argument after ** must be a mapping, not {}",
            type_name(fields)
        ));
    };
    for key in m.keys() {
        if !FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "TypeError: Model.__init__() got an unexpected keyword argument {}",
                repr(key)
            ));
        }
    }
    let missing: Vec<&str> = REQUIRED
        .iter()
        .copied()
        .filter(|k| !m.contains_key(*k))
        .collect();
    if !missing.is_empty() {
        let names: Vec<String> = missing.iter().map(|k| repr(k)).collect();
        let list = match names.len() {
            1 => names[0].clone(),
            2 => format!("{} and {}", names[0], names[1]),
            n => format!("{}, and {}", names[..n - 1].join(", "), names[n - 1]),
        };
        return Err(format!(
            "TypeError: Model.__init__() missing {} required positional argument{}: {}",
            missing.len(),
            if missing.len() > 1 { "s" } else { "" },
            list
        ));
    }
    let mut out = Map::new();
    for key in FIELDS {
        let value = match m.get(key) {
            Some(v) => v.clone(),
            None if key == "context" => Value::from(0),
            None => Value::Bool(false),
        };
        out.insert(key.to_string(), value);
    }
    Ok(Value::Object(out))
}

/// `[Model(**m) for m in models]`: iterating anything but a list or a dict is Python's TypeError.
fn read_models(models: &Value) -> Result<Vec<Value>, String> {
    let items: Vec<Value> = match models {
        Value::Array(a) => a.clone(),
        Value::Object(o) => o.keys().map(|k| Value::String(k.clone())).collect(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                type_name(other)
            ));
        }
    };
    items.iter().map(read_model).collect()
}

/// Port of `filtered_flat` (`rust/oracles/catalog/catalog.py:32`): `Catalog.filtered`.
pub fn filtered_flat(
    models: serde_json::Value,
    vision: bool,
    tools: bool,
) -> Result<Vec<serde_json::Value>, String> {
    let mut out = Vec::new();
    for fields in read_models(&models)? {
        let m = read_model(&fields)?;
        if (truthy(&m["vision"]) || !vision) && (truthy(&m["tools"]) || !tools) {
            out.push(m);
        }
    }
    Ok(out)
}

/// Port of `drives_freefall_flat` (`rust/oracles/catalog/catalog.py:38`).
pub fn drives_freefall_flat(model: serde_json::Value) -> Result<serde_json::Value, String> {
    let m = read_model(&model)?;
    // `self.vision and self.tools` hands back the operand it stopped on.
    Ok(if truthy(&m["vision"]) {
        m["tools"].clone()
    } else {
        m["vision"].clone()
    })
}

/// Port of `catalog_date_flat` (`rust/oracles/catalog/catalog.py:43`):
/// `datetime.fromtimestamp(fetched_at, timezone.utc).strftime("%Y-%m-%d %H:%M UTC")`.
pub fn catalog_date_flat(fetched_at: f64) -> Result<String, String> {
    let out_of_range = || "OverflowError: timestamp out of range for platform time_t".to_string();
    if fetched_at.is_nan() {
        return Err("ValueError: Invalid value NaN (not a number)".to_string());
    }
    if !fetched_at.is_finite() {
        return Err(out_of_range());
    }
    let micros = fetched_at * 1_000_000.0;
    if !micros.is_finite() {
        return Err(out_of_range());
    }
    let micros = micros.round_ties_even() as i128;
    let seconds = micros.div_euclid(1_000_000);
    if seconds.unsigned_abs() > i64::MAX as u128 {
        return Err(out_of_range());
    }
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    if !(1..=9999).contains(&year) {
        return Err(format!("ValueError: year {year} is out of range"));
    }
    Ok(format!(
        "{year}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3600,
        (rest % 3600) / 60
    ))
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i128) -> (i128, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Port of `to_json_flat` (`rust/oracles/catalog/catalog.py:48`): `to_json(catalog, models)`.
pub fn to_json_flat(
    vendor: String,
    fetched_at: f64,
    source: String,
    models: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let models = read_models(&models)?;
    let date = catalog_date_flat(fetched_at)?;
    let mut out = Map::new();
    out.insert("vendor".to_string(), Value::String(vendor));
    out.insert("fetched_at".to_string(), Value::String(date));
    out.insert("source".to_string(), Value::String(source));
    out.insert("models".to_string(), Value::Array(models));
    Ok(Value::Object(out))
}
