//! Python bindings for `rust/oracles/stream_guard/`: generated from the signatures in `port.rs` by rust-anything.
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

fn initial_inner() -> Result<serde_json::Value, String> {
    let out = port::initial()?;
    Ok(out)
}

/// `initial`.
#[pyfunction]
#[pyo3(name = "initial", signature = ())]
fn initial(py: Python<'_>) -> PyResult<Py<PyAny>> {
    initial_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn feed_inner(
    state: Bound<'_, PyAny>,
    chunk: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let state: serde_json::Value = crate::pyconv::FromPy::from_py(&state)?;
    let chunk: serde_json::Value = crate::pyconv::FromPy::from_py(&chunk)?;
    let out = port::feed(state, chunk)?;
    Ok(out)
}

/// `feed`.
#[pyfunction]
#[pyo3(name = "feed", signature = (state, chunk))]
fn feed(py: Python<'_>, state: Bound<'_, PyAny>, chunk: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    feed_inner(state, chunk)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn missing_inner(state: Bound<'_, PyAny>) -> Result<i64, String> {
    let state: serde_json::Value = crate::pyconv::FromPy::from_py(&state)?;
    let out = port::missing(state)?;
    Ok(out)
}

/// `missing`.
#[pyfunction]
#[pyo3(name = "missing", signature = (state))]
fn missing(state: Bound<'_, PyAny>) -> PyResult<i64> {
    missing_inner(state).map_err(error)
}

fn max_pending_inner() -> Result<i64, String> {
    let out = port::max_pending()?;
    Ok(out)
}

/// `max_pending`.
#[pyfunction]
#[pyo3(name = "max_pending", signature = ())]
fn max_pending() -> PyResult<i64> {
    max_pending_inner().map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(initial, m)?)?;
    m.add_function(wrap_pyfunction!(feed, m)?)?;
    m.add_function(wrap_pyfunction!(missing, m)?)?;
    m.add_function(wrap_pyfunction!(max_pending, m)?)?;
    Ok(())
}
