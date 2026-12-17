//! The Rust port of `decide/base.py`'s five standard questions.
//!
//! Every backend sees the same wording because it lives in one place; here that
//! place is these constants. A `Question` is its five fields as a JSON object,
//! in the dataclass's order.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const PREDICATE: &str = "predicate";
const CHOICE: &str = "choice";
const SCORE: &str = "score";

/// `Question(name, kind, instructions, options=None, levels=None)`.
fn question(
    name: &str,
    kind: &str,
    instructions: &str,
    options: Option<Vec<String>>,
    levels: Option<i64>,
) -> Value {
    let mut q = Map::new();
    q.insert("name".to_string(), Value::String(name.to_string()));
    q.insert("kind".to_string(), Value::String(kind.to_string()));
    q.insert(
        "instructions".to_string(),
        Value::String(instructions.to_string()),
    );
    q.insert(
        "options".to_string(),
        options.map_or(Value::Null, |o| {
            Value::Array(o.into_iter().map(Value::String).collect())
        }),
    );
    q.insert(
        "levels".to_string(),
        levels.map_or(Value::Null, Value::from),
    );
    Value::Object(q)
}

/// Port of `addressed_to_agent_flat` (`rust/oracles/questions/questions.py:14`).
pub fn addressed_to_agent_flat() -> Result<serde_json::Value, String> {
    Ok(question(
        "addressed_to_agent",
        PREDICATE,
        "Is this transcript chunk a request or instruction addressed to the computer assistant \
         (as opposed to background talk, a phone call, or the user talking to someone else)?",
        None,
        None,
    ))
}

/// Port of `target_flat` (`rust/oracles/questions/questions.py:19`).
pub fn target_flat(options: Vec<String>) -> Result<serde_json::Value, String> {
    Ok(question(
        "target",
        CHOICE,
        "The user referred to something on screen (for example 'this' or 'that'). Which candidate \
         element do they most likely mean?",
        Some(options),
        None,
    ))
}

/// Port of `step_done_flat` (`rust/oracles/questions/questions.py:24`).
pub fn step_done_flat() -> Result<serde_json::Value, String> {
    Ok(question(
        "step_done",
        PREDICATE,
        "Looking at the latest screenshot, has the expected effect described in the text happened?",
        None,
        None,
    ))
}

/// Port of `risk_flat` (`rust/oracles/questions/questions.py:29`): the levels as given.
pub fn risk_flat(levels: i64) -> Result<serde_json::Value, String> {
    Ok(question(
        "risk",
        SCORE,
        "Is executing this computer action right now irreversible and high-risk? High only for: \
         sending a message, email or post (pressing Send, or Return in a message box), deleting \
         files or data, purchases and payments, entering a password or other credentials. \
         Everything else is low, even when it changes something: opening, navigating, scrolling, \
         typing into ordinary fields, editing a draft, saving, closing or quitting an app, \
         dragging, copying, pasting.",
        None,
        Some(levels),
    ))
}

/// Port of `needs_replan_flat` (`rust/oracles/questions/questions.py:34`).
pub fn needs_replan_flat() -> Result<serde_json::Value, String> {
    Ok(question(
        "needs_replan",
        PREDICATE,
        "Given the latest screenshot and the plan in the text, is the plan stale (the screen \
         changed in a way that makes the remaining steps wrong, e.g. a dialog, error, login wall \
         or a different app appeared)?",
        None,
        None,
    ))
}
