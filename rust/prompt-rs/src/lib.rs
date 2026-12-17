//! Python bindings for `rust/oracles/prompt/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

fn error(message: String) -> PyErr {
    use pyo3::exceptions as e;
    let (kind, text) = message.split_once(": ").unwrap_or(("", message.as_str()));
    let text = text.to_string();
    match kind {
        "TypeError" => e::PyTypeError::new_err(text),
        "KeyError" => e::PyKeyError::new_err(text),
        "IndexError" => e::PyIndexError::new_err(text),
        "OverflowError" => e::PyOverflowError::new_err(text),
        "ZeroDivisionError" => e::PyZeroDivisionError::new_err(text),
        "AttributeError" => e::PyAttributeError::new_err(text),
        "RuntimeError" => e::PyRuntimeError::new_err(text),
        "NotImplementedError" => e::PyNotImplementedError::new_err(text),
        "LookupError" => e::PyLookupError::new_err(text),
        "ArithmeticError" => e::PyArithmeticError::new_err(text),
        "UnicodeError" => e::PyUnicodeError::new_err(text),
        "ValueError" => e::PyValueError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn plain_note_flat_inner(text: String) -> Result<String, String> {
    let out = port::plain_note_flat(text)?;
    Ok(out)
}

/// `plain_note_flat`.
#[pyfunction]
#[pyo3(name = "plain_note_flat", signature = (text))]
fn plain_note_flat(text: String) -> PyResult<String> {
    plain_note_flat_inner(text).map_err(error)
}

fn system_prompt_flat_inner(
    space: String,
    pointer: bool,
    elements: bool,
    guide: bool,
    platform: Option<String>,
    language: String,
    app_client: bool,
    draw: bool,
    draw_visible: bool,
    local: String,
) -> Result<String, String> {
    let out = port::system_prompt_flat(
        space,
        pointer,
        elements,
        guide,
        platform,
        language,
        app_client,
        draw,
        draw_visible,
        local,
    )?;
    Ok(out)
}

/// `system_prompt_flat`.
#[pyfunction]
#[pyo3(name = "system_prompt_flat", signature = (space, pointer, elements, guide, platform, language, app_client, draw, draw_visible, local))]
fn system_prompt_flat(
    space: String,
    pointer: bool,
    elements: bool,
    guide: bool,
    platform: Option<String>,
    language: String,
    app_client: bool,
    draw: bool,
    draw_visible: bool,
    local: String,
) -> PyResult<String> {
    system_prompt_flat_inner(
        space,
        pointer,
        elements,
        guide,
        platform,
        language,
        app_client,
        draw,
        draw_visible,
        local,
    )
    .map_err(error)
}

fn build_context_flat_inner(
    task: String,
    frame: Bound<'_, PyAny>,
    turn: i64,
    max_turns: i64,
    held: String,
    confirmed: Vec<String>,
    feedback: Vec<String>,
    tasks_summary: String,
    notes: Bound<'_, PyAny>,
    transcript: Bound<'_, PyAny>,
    cursor_px: Bound<'_, PyAny>,
    hints: Bound<'_, PyAny>,
    dry_run: bool,
    space: String,
    elements: Bound<'_, PyAny>,
    elements_truncated: bool,
    guide: bool,
    app_notes: Option<Bound<'_, PyAny>>,
    local: String,
) -> Result<String, String> {
    let frame: serde_json::Value = crate::pyconv::FromPy::from_py(&frame)?;
    let notes: Option<Vec<String>> = crate::pyconv::FromPy::from_py(&notes)?;
    let transcript: Option<Vec<String>> = crate::pyconv::FromPy::from_py(&transcript)?;
    let cursor_px: Option<Vec<i64>> = crate::pyconv::FromPy::from_py(&cursor_px)?;
    let hints: Option<Vec<String>> = crate::pyconv::FromPy::from_py(&hints)?;
    let elements: Option<Vec<String>> = crate::pyconv::FromPy::from_py(&elements)?;
    let app_notes: Option<Vec<serde_json::Value>> = match &app_notes {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::build_context_flat(
        task,
        frame,
        turn,
        max_turns,
        held,
        confirmed,
        feedback,
        tasks_summary,
        notes,
        transcript,
        cursor_px,
        hints,
        dry_run,
        space,
        elements,
        elements_truncated,
        guide,
        app_notes,
        local,
    )?;
    Ok(out)
}

/// `build_context_flat`.
#[pyfunction]
#[pyo3(name = "build_context_flat", signature = (task, frame, turn, max_turns, held, confirmed, feedback, tasks_summary, notes, transcript, cursor_px, hints, dry_run, space, elements, elements_truncated, guide, app_notes, local))]
fn build_context_flat(
    task: String,
    frame: Bound<'_, PyAny>,
    turn: i64,
    max_turns: i64,
    held: String,
    confirmed: Vec<String>,
    feedback: Vec<String>,
    tasks_summary: String,
    notes: Bound<'_, PyAny>,
    transcript: Bound<'_, PyAny>,
    cursor_px: Bound<'_, PyAny>,
    hints: Bound<'_, PyAny>,
    dry_run: bool,
    space: String,
    elements: Bound<'_, PyAny>,
    elements_truncated: bool,
    guide: bool,
    app_notes: Option<Bound<'_, PyAny>>,
    local: String,
) -> PyResult<String> {
    build_context_flat_inner(
        task,
        frame,
        turn,
        max_turns,
        held,
        confirmed,
        feedback,
        tasks_summary,
        notes,
        transcript,
        cursor_px,
        hints,
        dry_run,
        space,
        elements,
        elements_truncated,
        guide,
        app_notes,
        local,
    )
    .map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(plain_note_flat, m)?)?;
    m.add_function(wrap_pyfunction!(system_prompt_flat, m)?)?;
    m.add_function(wrap_pyfunction!(build_context_flat, m)?)?;
    Ok(())
}
