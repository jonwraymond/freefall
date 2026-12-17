//! Python bindings for `rust/oracles/questions/`: generated from the signatures in `port.rs` by rust-anything.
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

fn addressed_to_agent_flat_inner() -> Result<serde_json::Value, String> {
    let out = port::addressed_to_agent_flat()?;
    Ok(out)
}

/// `addressed_to_agent_flat`.
#[pyfunction]
#[pyo3(name = "addressed_to_agent_flat", signature = ())]
fn addressed_to_agent_flat(py: Python<'_>) -> PyResult<Py<PyAny>> {
    addressed_to_agent_flat_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn target_flat_inner(options: Vec<String>) -> Result<serde_json::Value, String> {
    let out = port::target_flat(options)?;
    Ok(out)
}

/// `target_flat`.
#[pyfunction]
#[pyo3(name = "target_flat", signature = (options))]
fn target_flat(py: Python<'_>, options: Vec<String>) -> PyResult<Py<PyAny>> {
    target_flat_inner(options)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn step_done_flat_inner() -> Result<serde_json::Value, String> {
    let out = port::step_done_flat()?;
    Ok(out)
}

/// `step_done_flat`.
#[pyfunction]
#[pyo3(name = "step_done_flat", signature = ())]
fn step_done_flat(py: Python<'_>) -> PyResult<Py<PyAny>> {
    step_done_flat_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn risk_flat_inner(levels: i64) -> Result<serde_json::Value, String> {
    let out = port::risk_flat(levels)?;
    Ok(out)
}

/// `risk_flat`.
#[pyfunction]
#[pyo3(name = "risk_flat", signature = (levels))]
fn risk_flat(py: Python<'_>, levels: i64) -> PyResult<Py<PyAny>> {
    risk_flat_inner(levels)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn needs_replan_flat_inner() -> Result<serde_json::Value, String> {
    let out = port::needs_replan_flat()?;
    Ok(out)
}

/// `needs_replan_flat`.
#[pyfunction]
#[pyo3(name = "needs_replan_flat", signature = ())]
fn needs_replan_flat(py: Python<'_>) -> PyResult<Py<PyAny>> {
    needs_replan_flat_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(addressed_to_agent_flat, m)?)?;
    m.add_function(wrap_pyfunction!(target_flat, m)?)?;
    m.add_function(wrap_pyfunction!(step_done_flat, m)?)?;
    m.add_function(wrap_pyfunction!(risk_flat, m)?)?;
    m.add_function(wrap_pyfunction!(needs_replan_flat, m)?)?;
    Ok(())
}
