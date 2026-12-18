//! The Rust port of `rust/oracles/decide_local/` (`freefall.decide.local`): the
//! offline heuristic decider. No network, instant, deliberately conservative.
//!
//! On `freefall_pycompat` (Python `re` and `str`), on `freefall_pytext` for
//! Python's own `casefold`, the NFC/NFD/NFKC forms and the Mn category. The
//! regex sources and the lookalike letters are generated (`freefall-risk/src/patterns.rs`).

#![forbid(unsafe_code)]

use freefall_pycompat::text::lower;
use freefall_risk::{
    find_words, normalize as normalize_, res, risk_level as risk_level_, risky as risky_,
    strip_marks as strip_marks_, translate,
};
use serde_json::{Map, Value, json};

/// Port of `normalize` (`rust/oracles/decide_local/local_source.py:163`).
pub fn normalize(text: String) -> Result<String, String> {
    Ok(normalize_(&text))
}

/// Port of `strip_marks` (`rust/oracles/decide_local/local_source.py:171`).
pub fn strip_marks(text: String) -> Result<String, String> {
    Ok(strip_marks_(&text))
}

/// Port of `readings` (`rust/oracles/decide_local/local_source.py:184`).
pub fn readings(text: String) -> Result<Vec<String>, String> {
    let n = normalize_(&text);
    let s = strip_marks_(&n);
    Ok(vec![n.clone(), s.clone(), translate(&n), translate(&s)])
}

/// Port of `risky` (`rust/oracles/decide_local/local_source.py:196`).
pub fn risky(text: String) -> Result<bool, String> {
    Ok(risky_(&text))
}

/// Port of `imperative` (`rust/oracles/decide_local/local_source.py:213`).
pub fn imperative(text: String) -> Result<bool, String> {
    Ok(res().imperative.is_search(&text)
        || res().imperative_i18n.is_search(&text)
        || res().imperative_i18n_plain.is_search(&text))
}

/// Port of `risk_level` (`rust/oracles/decide_local/local_source.py:217`):
/// 0 .. levels-1.
pub fn risk_level(text: String, levels: i64) -> Result<f64, String> {
    Ok(risk_level_(&text, levels as f64))
}

/// Port of `decide_flat` (`rust/oracles/decide_local/local.py:16`):
/// `LocalDecider().decide(questions, text=text)`, `latency_ms` left out.
pub fn decide_flat(questions: Vec<Value>, text: String) -> Result<Vec<Value>, String> {
    let mut out = Vec::with_capacity(questions.len());
    for q in questions {
        out.push(decide_one(q, &text)?);
    }
    Ok(out)
}

/// Port of `decider_name` (`rust/oracles/decide_local/local.py:47`).
pub fn decider_name() -> Result<String, String> {
    Ok("local".to_string())
}

struct Fields<'a>(&'a Map<String, Value>);

impl<'a> Fields<'a> {
    fn get(&self, key: &str) -> Result<&'a Value, String> {
        self.0.get(key).ok_or_else(|| format!("KeyError: '{key}'"))
    }
    fn or_default(&self, key: &str, default: &'a Value) -> &'a Value {
        self.0.get(key).unwrap_or(default)
    }
}

fn as_object(q: &Value) -> Result<&Map<String, Value>, String> {
    q.as_object()
        .ok_or_else(|| "TypeError: question is not a mapping".to_string())
}

/// One `Answer`, as the oracle returns it.
fn decide_one(q: Value, text: &str) -> Result<Value, String> {
    let q = as_object(&q)?;
    let f = Fields(q);
    let name = f.get("name")?;
    let kind = f.get("kind")?;
    let mut a = Map::new();
    a.insert("name".into(), name.clone());
    a.insert("kind".into(), kind.clone());
    let null = Value::Null;
    let is = |v: &Value, s: &str| v.as_str() == Some(s);
    if is(kind, "predicate") {
        let probability = if is(name, "addressed_to_agent") {
            if imperative(text.to_string())? {
                0.85
            } else {
                0.3
            }
        } else if is(name, "needs_replan") {
            0.1
        } else {
            0.5
        };
        a.insert("probability".into(), json!(probability));
        a.insert("choice".into(), Value::Null);
        a.insert("probabilities".into(), Value::Null);
        a.insert("score".into(), Value::Null);
    } else if is(kind, "choice") {
        let opts = options(f.or_default("options", &null))?;
        // `words & set(re.findall(r"\w+", o.lower()))`: the words of the text
        // that the option also has.
        let words: Vec<String> = find_words(&lower(text));
        let mut scored: Vec<(String, f64)> = Vec::new(); // the dict, in insertion order
        let mut scores: Vec<f64> = Vec::new();
        for o in &opts {
            let o_words = find_words(&lower(o));
            let shared = words.iter().filter(|w| o_words.contains(w)).count() as f64;
            let s = shared + 0.01;
            scores.push(s);
            match scored.iter_mut().find(|(k, _)| k == o) {
                Some(entry) => entry.1 = s, // a repeated option keeps its place, takes the last score
                None => scored.push((o.clone(), s)),
            }
        }
        let total = py_sum(&scores);
        let total = if total == 0.0 { 1.0 } else { total };
        let mut probabilities = Map::new();
        for (o, s) in &scored {
            probabilities.insert(o.clone(), json!(s / total));
        }
        // `max(d, key=d.get)`: the first option with the top score
        let choice = match scored
            .iter()
            .enumerate()
            .map(|(i, (_, s))| (i, *s))
            .max_by(|x, y| x.1.total_cmp(&y.1))
        {
            Some((_, top)) if !opts.is_empty() => {
                let i = scored.iter().position(|(_, s)| *s == top).unwrap_or(0);
                Value::String(scored[i].0.clone())
            }
            _ => Value::Null,
        };
        a.insert("probability".into(), Value::Null);
        a.insert("choice".into(), choice);
        a.insert("probabilities".into(), Value::Object(probabilities));
        a.insert("score".into(), Value::Null);
    } else {
        let levels = f.or_default("levels", &null);
        let levels: f64 = match levels {
            // `q.levels or 5`: None and 0 both give 5
            Value::Null => 5.0,
            Value::Number(n) if n.as_f64() == Some(0.0) => 5.0,
            Value::Number(n) => n.as_f64().ok_or("TypeError: unsupported operand")?,
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    5.0 // `False or 5`
                }
            }
            _ => {
                return Err(
                    "TypeError: unsupported operand type(s) for -: 'str' and 'int'".to_string(),
                );
            }
        };
        a.insert("probability".into(), Value::Null);
        a.insert("choice".into(), Value::Null);
        a.insert("probabilities".into(), Value::Null);
        a.insert("score".into(), json!(risk_level_(text, levels)));
    }
    a.insert("backend".into(), json!("local"));
    Ok(Value::Object(a))
}

/// `q.options or []`: a list of options; a string is iterated by character.
fn options(v: &Value) -> Result<Vec<String>, String> {
    match v {
        Value::Null | Value::Bool(false) => Ok(Vec::new()),
        Value::Array(items) => items
            .iter()
            .map(|o| {
                o.as_str().map(str::to_string).ok_or_else(|| {
                    "AttributeError: 'int' object has no attribute 'lower'".to_string()
                })
            })
            .collect(),
        Value::String(s) => Ok(s.chars().map(String::from).collect()),
        Value::Number(n) if n.as_f64() == Some(0.0) => Ok(Vec::new()),
        _ => Err("TypeError: object is not iterable".to_string()),
    }
}

/// Python 3.12's `sum()` over floats: Neumaier compensated summation, so the
/// total is the same double Python computes (a naive left-to-right sum differs
/// in the last ulp, and the probabilities with it).
fn py_sum(scores: &[f64]) -> f64 {
    let (mut total, mut comp) = (0.0f64, 0.0f64);
    for &s in scores {
        let t = total + s;
        if total.abs() >= s.abs() {
            comp += (total - t) + s;
        } else {
            comp += (s - t) + total;
        }
        total = t;
    }
    total + comp
}
