//! The Rust port of `tasks/routines.py` (`rust/oracles/routines/`): the checks
//! a recorded task passes before it is saved, the plan and step readers, and
//! the recording state machine that turns acknowledged commands into steps.
//!
//! On `freefall-fastpath` (`fast_field`, `fast_name_ok`, `SENSITIVE_FIELD`, the
//! element helpers, Python `repr`/`str` of a JSON value), `freefall-risk`
//! (`readings`) and `freefall-redact` (`redact`, with no secret values: the
//! environment holds none). `Step.resolve` stays in Python: it rebuilds a
//! command line through `parse_line` and `ElementTable`, which upstream's Rust
//! lines crate already carries.
//!
//! A `Step` is its four fields as a JSON object (`action`, `role`, `label`,
//! `word`), in the dataclass's order — `Step(**fields)` takes any JSON value
//! for a field, so the fields stay values here.

#![forbid(unsafe_code)]

mod tables;

use freefall_fastpath::{
    NULL, element, element_dialog, element_name, fast_field, fast_name_ok, py_repr,
    sensitive_field, truthy, type_name,
};
use freefall_pycompat::text::{is_printable, len, repr, split, strip};
use freefall_pytext::{casefold, is_alpha};
use freefall_redact::redact;
use freefall_risk::readings;
use serde_json::{Value, json};
use tables::{ACTIONABLE, ELEMENT_REF_VERBS, MUTATING};

const MAX_STEPS: usize = 40;
const ACTIONS: [&str; 4] = ["press", "focus", "type", "plan"];

// ---- Python, by hand ----------------------------------------------------------

/// `obj[key]` where `obj` is any JSON value: a dict key, or Python's own error.
fn item<'a>(obj: &'a Value, key: &str) -> Result<&'a Value, String> {
    match obj {
        Value::Object(o) => o.get(key).ok_or_else(|| format!("KeyError: {key:?}")),
        Value::Array(_) => {
            Err("TypeError: list indices must be integers or slices, not str".to_string())
        }
        Value::String(_) => Err("TypeError: string indices must be integers".to_string()),
        other => Err(format!(
            "TypeError: '{}' object is not subscriptable",
            type_name(other)
        )),
    }
}

/// `key in obj` where `obj` is any JSON value: a dict key test, a list item, a
/// substring, or Python's own error.
fn py_in(key: &str, obj: &Value) -> Result<bool, String> {
    match obj {
        Value::Object(o) => Ok(o.contains_key(key)),
        Value::Array(a) => Ok(a.iter().any(|v| v.as_str() == Some(key))),
        Value::String(s) => Ok(s.contains(key)),
        other => Err(format!(
            "TypeError: argument of type '{}' is not iterable",
            type_name(other)
        )),
    }
}

/// `x in {str, ...}`: hashable scalars miss; a list or dict is unhashable.
fn in_set(x: &Value, set: &[&str]) -> Result<bool, String> {
    match x {
        Value::String(s) => Ok(set.contains(&s.as_str())),
        Value::Array(_) => Err("TypeError: unhashable type: 'list'".to_string()),
        Value::Object(_) => Err("TypeError: unhashable type: 'dict'".to_string()),
        _ => Ok(false),
    }
}

fn obj(values: Vec<(&str, Value)>) -> Value {
    Value::Object(
        values
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

/// `Step(action, role, label, word)` as its four fields.
fn step_fields(action: Value, role: Value, label: Value, word: Value) -> Value {
    obj(vec![
        ("action", action),
        ("role", role),
        ("label", label),
        ("word", word),
    ])
}

/// `Step(**fields)`: CPython's own errors for a non-mapping, a missing or an
/// unexpected keyword, in its order; then the four fields, `word` defaulting to None.
fn step_init(fields: &Value) -> Result<Value, String> {
    let Some(o) = fields.as_object() else {
        return Err(format!(
            "TypeError: argument after ** must be a mapping, not {}",
            type_name(fields)
        ));
    };
    // CPython's dataclass `__init__` names an unexpected keyword first, then the one
    // argument it is missing (`role` and `label` default to "", `word` to None).
    if let Some(k) = o
        .keys()
        .find(|k| !matches!(k.as_str(), "action" | "role" | "label" | "word"))
    {
        return Err(format!(
            "TypeError: Step.__init__() got an unexpected keyword argument {}",
            repr(k)
        ));
    }
    if !o.contains_key("action") {
        return Err(
            "TypeError: Step.__init__() missing 1 required positional argument: 'action'"
                .to_string(),
        );
    }
    Ok(step_fields(
        o.get("action").cloned().unwrap_or(Value::Null),
        o.get("role").cloned().unwrap_or(json!("")),
        o.get("label").cloned().unwrap_or(json!("")),
        o.get("word").cloned().unwrap_or(Value::Null),
    ))
}

/// `Step.payload()` over the step's four fields.
fn step_payload(step: &Value) -> Value {
    let o = step.as_object().cloned().unwrap_or_default();
    let action = o.get("action").unwrap_or(&NULL);
    let role = o.get("role").unwrap_or(&NULL);
    if action == &Value::String("plan".into()) && !truthy(role) {
        return obj(vec![("action", action.clone())]);
    }
    let mut out = vec![
        ("action", action.clone()),
        ("role", role.clone()),
        ("label", o.get("label").cloned().unwrap_or(Value::Null)),
    ];
    if let Some(word) = o.get("word").filter(|w| !w.is_null()) {
        out.push(("word", word.clone()));
    }
    obj(out)
}

// ---- the module, as it reads in Python --------------------------------------

/// `_public_line`: a printable line of 1..`limit` code points with nothing secret in it.
fn public_line(value: &str, limit: i64) -> bool {
    len(value) > 0
        && len(value) as i64 <= limit
        && !strip(value).is_empty()
        && is_printable(value)
        && redact(value, &[]) == value
}

/// `_search_field`: the fast path's ordinary text field, and a search field by role or name.
fn search_field(el: &Value) -> bool {
    if !fast_field(el) {
        return false;
    }
    let Some(o) = el.as_object() else {
        return false;
    };
    let is_search_role = o.get("role").and_then(Value::as_str) == Some("AXSearchField");
    is_search_role || casefold(&element_name(o)).contains("search")
}

/// `_word`: the `index`-th word of the request, when it is a plain search term.
fn word_index(request: &str, index: &Value) -> Result<String, String> {
    let words = split(request);
    let Some(n) = index.as_i64() else {
        return Err("ValueError: invalid routine word".to_string());
    };
    if !(1..=words.len() as i64).contains(&n) {
        return Err("ValueError: invalid routine word".to_string());
    }
    let w = words[(n - 1) as usize];
    if len(w) > 40 || !w.chars().all(is_alpha) || !fast_name_ok(w) {
        return Err("ValueError: not a plain search term".to_string());
    }
    Ok(w.to_string())
}

/// `_valid_goal`.
fn valid_goal(request: &str, target: &str) -> bool {
    public_line(request, 512)
        && public_line(target, 256)
        && !readings(request)
            .iter()
            .any(|r| sensitive_field().is_search(r))
}

/// `Step.read`: the four fields.
fn step_read(data: &Value, request: &str, where_: &str) -> Result<Value, String> {
    let err = |message: String| Err(format!("ValueError: {where_}: {message}"));
    if *data == json!({"action": "plan"}) {
        return Ok(step_fields(
            json!("plan"),
            json!(""),
            json!(""),
            Value::Null,
        ));
    }
    let Some(o) = data.as_object() else {
        return err(format!("expected an object, not {}", type_name(data)));
    };
    let action = o.get("action").unwrap_or(&NULL);
    let role = o.get("role").unwrap_or(&NULL);
    let label = o.get("label").unwrap_or(&NULL);
    let Some(action) = action.as_str().filter(|a| ACTIONS.contains(a)) else {
        return err(format!(
            "unknown action {}; a step is press, focus, type or plan",
            py_repr(action)
        ));
    };
    let Some(role) = role.as_str().filter(|r| ACTIONABLE.contains(r)) else {
        return err(format!(
            "role {} is not one a routine can replay",
            py_repr(role)
        ));
    };
    let Some(label) = label.as_str().filter(|l| public_line(l, 200)) else {
        return err(
            "the label must be 1-200 printable characters with nothing secret in it".to_string(),
        );
    };
    let word_v = o.get("word").unwrap_or(&NULL);
    if action == "type" {
        if !search_field(&json!({"role": role, "title": label})) {
            return err(format!(
                "{} is not a search field, so a typed word cannot be replayed",
                repr(label)
            ));
        }
        if let Err(e) = word_index(request, word_v) {
            return err(e.split_once(": ").map_or(e.clone(), |(_, m)| m.to_string()));
        }
    } else if o.contains_key("word") {
        return err("only a type step carries a word".to_string());
    }
    let step = step_fields(json!(action), json!(role), json!(label), word_v.clone());
    let payload = step_payload(&step);
    if *data != payload {
        let keys = payload
            .as_object()
            .map(|p| p.keys().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut extra: Vec<String> = o.keys().filter(|k| !keys.contains(*k)).cloned().collect();
        extra.sort();
        let detail = if extra.is_empty() {
            "the step does not say what it does".to_string()
        } else {
            format!(
                "unexpected field {}",
                extra.iter().map(|k| repr(k)).collect::<Vec<_>>().join(", ")
            )
        };
        return err(detail);
    }
    Ok(step)
}

/// `Routine.read`, as the routine's payload.
fn routine_read(data: &Value, where_: &str) -> Result<Value, String> {
    let err = |message: String| Err(format!("ValueError: {where_}: {message}"));
    let Some(o) = data.as_object() else {
        return err("a plan holds exactly request, target and steps".to_string());
    };
    let mut keys: Vec<&str> = o.keys().map(String::as_str).collect();
    keys.sort_unstable();
    if keys != ["request", "steps", "target"] {
        return err("a plan holds exactly request, target and steps".to_string());
    }
    let request = o.get("request").unwrap_or(&NULL);
    let target = o.get("target").unwrap_or(&NULL);
    let steps = o.get("steps").unwrap_or(&NULL);
    let Some(request) = request.as_str().filter(|r| public_line(r, 512)) else {
        return err(
            "the request must be 1-512 printable characters with nothing secret in it".to_string(),
        );
    };
    if readings(request)
        .iter()
        .any(|r| sensitive_field().is_search(r))
    {
        return err("the request reads like it holds a secret, so it is never saved".to_string());
    }
    let Some(target) = target.as_str().filter(|t| public_line(t, 256)) else {
        return err(
            "the target must be 1-256 printable characters with nothing secret in it".to_string(),
        );
    };
    let Some(steps) = steps
        .as_array()
        .filter(|s| (1..=MAX_STEPS).contains(&s.len()))
    else {
        return err(format!("a plan needs 1-{MAX_STEPS} steps"));
    };
    let mut out = Vec::with_capacity(steps.len());
    for (k, step) in steps.iter().enumerate() {
        let read = step_read(step, request, &format!("{where_} step {}", k + 1))?;
        out.push(step_payload(&read));
    }
    Ok(json!({"request": request, "target": target, "steps": out}))
}

/// `Recording`: a request, a target, the steps so far (their fields), and
/// whether it may still be saved.
#[derive(Clone, Debug)]
struct Recording {
    request: String,
    target: String,
    steps: Vec<Value>,
    eligible: bool,
}

/// `command_element(cmd)`: the element a command refers to.
fn command_element(verb: &str, args: &Value) -> Result<Value, String> {
    if !ELEMENT_REF_VERBS.contains(&verb) {
        return Ok(Value::Null);
    }
    match args {
        Value::Object(o) => Ok(o.get("element").cloned().unwrap_or(Value::Null)),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            type_name(other)
        )),
    }
}

/// `Recording.acknowledge(cmd, hit)`.
fn acknowledge(state: &Recording, cmd: &Value, hit: Option<&Value>) -> Result<Recording, String> {
    let mut rec = state.clone();
    let verb_v = item(cmd, "verb")?;
    let args = item(cmd, "args")?;
    let _raw = item(cmd, "raw")?;
    if !rec.eligible || !in_set(verb_v, MUTATING)? {
        return Ok(rec);
    }
    let verb = verb_v.as_str().unwrap_or_default().to_string();
    if rec.steps.len() >= MAX_STEPS || verb == "type" || py_in("dictation_id", args)? {
        rec.eligible = false;
        return Ok(rec);
    }
    let mut el = command_element(&verb, args)?;
    let mut action = if truthy(&el) {
        verb.strip_prefix("el_").unwrap_or(&verb).to_string()
    } else {
        "plan".to_string()
    };
    if let Some(hit) = hit {
        el = hit.clone();
    }
    if verb == "click"
        && item(args, "button")? == &Value::String("left".into())
        && item(args, "count")?.as_f64() == Some(1.0)
    {
        el = hit.cloned().unwrap_or(Value::Null);
        action = "press".into();
    }
    let mut typed_word: Option<i64> = None;
    if verb == "el_type" {
        let found = if truthy(&el) && search_field(&el) {
            let text = item(args, "text")?;
            let words = split(&rec.request);
            match words.iter().position(|w| Some(*w) == text.as_str()) {
                Some(k) => word_index(&rec.request, &Value::from(k as i64 + 1))
                    .ok()
                    .map(|_| k as i64 + 1),
                None => None,
            }
        } else {
            None
        };
        let Some(k) = found else {
            rec.eligible = false;
            return Ok(rec);
        };
        typed_word = Some(k);
    }
    let plan = || step_fields(json!("plan"), json!(""), json!(""), Value::Null);
    if !truthy(&el) {
        rec.steps.push(plan());
        return Ok(rec);
    }
    let role = item(&el, "role")?;
    let o = element(&el)?;
    if !in_set(role, ACTIONABLE)? || element_name(o).is_empty() || !element_dialog(o).is_empty() {
        rec.steps.push(plan());
    } else {
        rec.steps.push(step_fields(
            json!(action),
            role.clone(),
            json!(element_name(o)),
            typed_word.map_or(Value::Null, Value::from),
        ));
    }
    Ok(rec)
}

/// `Recording.candidate(status)`, as a payload.
fn candidate(state: &Recording, status: &str) -> Option<Value> {
    if status != "done"
        || !state.eligible
        || state.steps.is_empty()
        || !valid_goal(&state.request, &state.target)
    {
        return None;
    }
    let labeled_ok = state
        .steps
        .iter()
        .filter(|s| truthy(s.get("role").unwrap_or(&NULL)))
        .all(|s| {
            s.get("label")
                .and_then(Value::as_str)
                .is_some_and(|l| public_line(l, 200))
        });
    if !labeled_ok {
        return None;
    }
    Some(
        json!({"request": state.request, "target": state.target, "steps": state.steps.iter().map(step_payload).collect::<Vec<_>>()}),
    )
}

/// The recording's four fields, its steps as their four fields.
fn rec_state(rec: &Recording) -> Value {
    let steps: Vec<Value> = rec
        .steps
        .iter()
        .map(|s| step_init(s).unwrap_or(Value::Null))
        .collect();
    json!({"request": rec.request, "target": rec.target, "steps": steps, "eligible": rec.eligible})
}

/// `Recording(state["request"], state["target"], [Step(**s) ...], state["eligible"])`:
/// the facade's own reads, so a missing key is its `KeyError`.
fn recording_of(state: &Value) -> Result<Recording, String> {
    let request = match item(state, "request")? {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    };
    let target = match item(state, "target")? {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    };
    let steps = match item(state, "steps")? {
        Value::Array(a) => a.iter().map(step_init).collect::<Result<Vec<_>, _>>()?,
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                type_name(other)
            ));
        }
    };
    Ok(Recording {
        request,
        target,
        steps,
        eligible: truthy(item(state, "eligible")?),
    })
}

// ---- the flat surface ---------------------------------------------------------

/// Port of `public_line_flat` (`rust/oracles/routines/routines.py:31`).
pub fn public_line_flat(value: String, limit: i64) -> Result<bool, String> {
    Ok(public_line(&value, limit))
}

/// Port of `search_field_flat` (`rust/oracles/routines/routines.py:36`).
pub fn search_field_flat(el: serde_json::Value) -> Result<bool, String> {
    Ok(search_field(&el))
}

/// Port of `word_flat` (`rust/oracles/routines/routines.py:41`).
pub fn word_flat(request: String, index: serde_json::Value) -> Result<String, String> {
    word_index(&request, &index)
}

/// Port of `valid_goal_flat` (`rust/oracles/routines/routines.py:46`).
pub fn valid_goal_flat(request: String, target: String) -> Result<bool, String> {
    Ok(valid_goal(&request, &target))
}

/// Port of `step_payload_flat` (`rust/oracles/routines/routines.py:51`).
pub fn step_payload_flat(
    action: String,
    role: String,
    label: String,
    word: Option<i64>,
) -> Result<serde_json::Value, String> {
    Ok(step_payload(&step_fields(
        json!(action),
        json!(role),
        json!(label),
        word.map_or(Value::Null, Value::from),
    )))
}

/// Port of `step_read_flat` (`rust/oracles/routines/routines.py:56`).
pub fn step_read_flat(
    data: serde_json::Value,
    request: String,
    where_: String,
) -> Result<serde_json::Value, String> {
    step_read(&data, &request, &where_)
}

/// Port of `routine_payload_flat` (`rust/oracles/routines/routines.py:61`):
/// `Routine(request, target, steps).payload()`, each step built from its fields.
pub fn routine_payload_flat(
    request: String,
    target: String,
    steps: Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let steps = steps.iter().map(step_init).collect::<Result<Vec<_>, _>>()?;
    Ok(
        json!({"request": request, "target": target, "steps": steps.iter().map(step_payload).collect::<Vec<_>>()}),
    )
}

/// Port of `routine_read_flat` (`rust/oracles/routines/routines.py:66`).
pub fn routine_read_flat(
    data: serde_json::Value,
    where_: String,
) -> Result<serde_json::Value, String> {
    routine_read(&data, &where_)
}

/// Port of `recording_new_flat` (`rust/oracles/routines/routines.py:75`).
pub fn recording_new_flat(request: String, target: String) -> Result<serde_json::Value, String> {
    Ok(rec_state(&Recording {
        request,
        target,
        steps: Vec::new(),
        eligible: true,
    }))
}

/// Port of `recording_acknowledge_flat` (`rust/oracles/routines/routines.py:80`).
pub fn recording_acknowledge_flat(
    state: serde_json::Value,
    cmd: serde_json::Value,
    hit: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let rec = recording_of(&state)?;
    let rec = acknowledge(&rec, &cmd, hit.as_ref())?;
    Ok(rec_state(&rec))
}

/// Port of `recording_candidate_flat` (`rust/oracles/routines/routines.py:87`).
pub fn recording_candidate_flat(
    state: serde_json::Value,
    status: String,
) -> Result<Option<serde_json::Value>, String> {
    Ok(candidate(&recording_of(&state)?, &status))
}
