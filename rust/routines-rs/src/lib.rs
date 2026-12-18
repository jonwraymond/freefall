//! Python bindings for `rust/oracles/routines/`: generated from the signatures in `port.rs` by rust-anything.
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

fn public_line_flat_inner(value: String, limit: i64) -> Result<bool, String> {
    let out = port::public_line_flat(value, limit)?;
    Ok(out)
}

/// `public_line_flat`.
#[pyfunction]
#[pyo3(name = "public_line_flat", signature = (value, limit))]
fn public_line_flat(value: String, limit: i64) -> PyResult<bool> {
    public_line_flat_inner(value, limit).map_err(error)
}

fn search_field_flat_inner(el: Bound<'_, PyAny>) -> Result<bool, String> {
    let el: serde_json::Value = crate::pyconv::FromPy::from_py(&el)?;
    let out = port::search_field_flat(el)?;
    Ok(out)
}

/// `search_field_flat`.
#[pyfunction]
#[pyo3(name = "search_field_flat", signature = (el))]
fn search_field_flat(el: Bound<'_, PyAny>) -> PyResult<bool> {
    search_field_flat_inner(el).map_err(error)
}

fn word_flat_inner(request: String, index: Bound<'_, PyAny>) -> Result<String, String> {
    let index: serde_json::Value = crate::pyconv::FromPy::from_py(&index)?;
    let out = port::word_flat(request, index)?;
    Ok(out)
}

/// `word_flat`.
#[pyfunction]
#[pyo3(name = "word_flat", signature = (request, index))]
fn word_flat(request: String, index: Bound<'_, PyAny>) -> PyResult<String> {
    word_flat_inner(request, index).map_err(error)
}

fn valid_goal_flat_inner(request: String, target: String) -> Result<bool, String> {
    let out = port::valid_goal_flat(request, target)?;
    Ok(out)
}

/// `valid_goal_flat`.
#[pyfunction]
#[pyo3(name = "valid_goal_flat", signature = (request, target))]
fn valid_goal_flat(request: String, target: String) -> PyResult<bool> {
    valid_goal_flat_inner(request, target).map_err(error)
}

fn step_payload_flat_inner(
    action: String,
    role: String,
    label: String,
    word: Option<i64>,
) -> Result<serde_json::Value, String> {
    let out = port::step_payload_flat(action, role, label, word)?;
    Ok(out)
}

/// `step_payload_flat`.
#[pyfunction]
#[pyo3(name = "step_payload_flat", signature = (action, role, label, word))]
fn step_payload_flat(
    py: Python<'_>,
    action: String,
    role: String,
    label: String,
    word: Option<i64>,
) -> PyResult<Py<PyAny>> {
    step_payload_flat_inner(action, role, label, word)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn step_read_flat_inner(
    data: Bound<'_, PyAny>,
    request: String,
    where_: String,
) -> Result<serde_json::Value, String> {
    let data: serde_json::Value = crate::pyconv::FromPy::from_py(&data)?;
    let out = port::step_read_flat(data, request, where_)?;
    Ok(out)
}

/// `step_read_flat`.
#[pyfunction]
#[pyo3(name = "step_read_flat", signature = (data, request, where_))]
fn step_read_flat(
    py: Python<'_>,
    data: Bound<'_, PyAny>,
    request: String,
    where_: String,
) -> PyResult<Py<PyAny>> {
    step_read_flat_inner(data, request, where_)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn routine_payload_flat_inner(
    request: String,
    target: String,
    steps: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let steps: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&steps)?;
    let out = port::routine_payload_flat(request, target, steps)?;
    Ok(out)
}

/// `routine_payload_flat`.
#[pyfunction]
#[pyo3(name = "routine_payload_flat", signature = (request, target, steps))]
fn routine_payload_flat(
    py: Python<'_>,
    request: String,
    target: String,
    steps: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    routine_payload_flat_inner(request, target, steps)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn routine_read_flat_inner(
    data: Bound<'_, PyAny>,
    where_: String,
) -> Result<serde_json::Value, String> {
    let data: serde_json::Value = crate::pyconv::FromPy::from_py(&data)?;
    let out = port::routine_read_flat(data, where_)?;
    Ok(out)
}

/// `routine_read_flat`.
#[pyfunction]
#[pyo3(name = "routine_read_flat", signature = (data, where_))]
fn routine_read_flat(
    py: Python<'_>,
    data: Bound<'_, PyAny>,
    where_: String,
) -> PyResult<Py<PyAny>> {
    routine_read_flat_inner(data, where_)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn recording_new_flat_inner(request: String, target: String) -> Result<serde_json::Value, String> {
    let out = port::recording_new_flat(request, target)?;
    Ok(out)
}

/// `recording_new_flat`.
#[pyfunction]
#[pyo3(name = "recording_new_flat", signature = (request, target))]
fn recording_new_flat(py: Python<'_>, request: String, target: String) -> PyResult<Py<PyAny>> {
    recording_new_flat_inner(request, target)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn recording_acknowledge_flat_inner(
    state: Bound<'_, PyAny>,
    cmd: Bound<'_, PyAny>,
    hit: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let state: serde_json::Value = crate::pyconv::FromPy::from_py(&state)?;
    let cmd: serde_json::Value = crate::pyconv::FromPy::from_py(&cmd)?;
    let hit: Option<serde_json::Value> = match &hit {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::recording_acknowledge_flat(state, cmd, hit)?;
    Ok(out)
}

/// `recording_acknowledge_flat`.
#[pyfunction]
#[pyo3(name = "recording_acknowledge_flat", signature = (state, cmd, hit))]
fn recording_acknowledge_flat(
    py: Python<'_>,
    state: Bound<'_, PyAny>,
    cmd: Bound<'_, PyAny>,
    hit: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    recording_acknowledge_flat_inner(state, cmd, hit)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn recording_candidate_flat_inner(
    state: Bound<'_, PyAny>,
    status: String,
) -> Result<Option<serde_json::Value>, String> {
    let state: serde_json::Value = crate::pyconv::FromPy::from_py(&state)?;
    let out = port::recording_candidate_flat(state, status)?;
    Ok(out)
}

/// `recording_candidate_flat`.
#[pyfunction]
#[pyo3(name = "recording_candidate_flat", signature = (state, status))]
fn recording_candidate_flat(
    py: Python<'_>,
    state: Bound<'_, PyAny>,
    status: String,
) -> PyResult<Py<PyAny>> {
    recording_candidate_flat_inner(state, status)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(public_line_flat, m)?)?;
    m.add_function(wrap_pyfunction!(search_field_flat, m)?)?;
    m.add_function(wrap_pyfunction!(word_flat, m)?)?;
    m.add_function(wrap_pyfunction!(valid_goal_flat, m)?)?;
    m.add_function(wrap_pyfunction!(step_payload_flat, m)?)?;
    m.add_function(wrap_pyfunction!(step_read_flat, m)?)?;
    m.add_function(wrap_pyfunction!(routine_payload_flat, m)?)?;
    m.add_function(wrap_pyfunction!(routine_read_flat, m)?)?;
    m.add_function(wrap_pyfunction!(recording_new_flat, m)?)?;
    m.add_function(wrap_pyfunction!(recording_acknowledge_flat, m)?)?;
    m.add_function(wrap_pyfunction!(recording_candidate_flat, m)?)?;
    Ok(())
}
