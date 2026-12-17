//! Python bindings for `rust/oracles/decide_local/`: generated from the signatures in `port.rs` by rust-anything.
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

fn decide_flat_inner(
    questions: Bound<'_, PyAny>,
    text: String,
) -> Result<Vec<serde_json::Value>, String> {
    let questions: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&questions)?;
    let out = port::decide_flat(questions, text)?;
    Ok(out)
}

/// `decide_flat`.
#[pyfunction]
#[pyo3(name = "decide_flat", signature = (questions, text))]
fn decide_flat(py: Python<'_>, questions: Bound<'_, PyAny>, text: String) -> PyResult<Py<PyAny>> {
    decide_flat_inner(questions, text)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn decider_name_inner() -> Result<String, String> {
    let out = port::decider_name()?;
    Ok(out)
}

/// `decider_name`.
#[pyfunction]
#[pyo3(name = "decider_name", signature = ())]
fn decider_name() -> PyResult<String> {
    decider_name_inner().map_err(error)
}

fn normalize_inner(text: String) -> Result<String, String> {
    let out = port::normalize(text)?;
    Ok(out)
}

/// `normalize`.
#[pyfunction]
#[pyo3(name = "normalize", signature = (text))]
fn normalize(text: String) -> PyResult<String> {
    normalize_inner(text).map_err(error)
}

fn strip_marks_inner(text: String) -> Result<String, String> {
    let out = port::strip_marks(text)?;
    Ok(out)
}

/// `strip_marks`.
#[pyfunction]
#[pyo3(name = "strip_marks", signature = (text))]
fn strip_marks(text: String) -> PyResult<String> {
    strip_marks_inner(text).map_err(error)
}

fn readings_inner(text: String) -> Result<Vec<String>, String> {
    let out = port::readings(text)?;
    Ok(out)
}

/// `readings`.
#[pyfunction]
#[pyo3(name = "readings", signature = (text))]
fn readings(text: String) -> PyResult<Vec<String>> {
    readings_inner(text).map_err(error)
}

fn risky_inner(text: String) -> Result<bool, String> {
    let out = port::risky(text)?;
    Ok(out)
}

/// `risky`.
#[pyfunction]
#[pyo3(name = "risky", signature = (text))]
fn risky(text: String) -> PyResult<bool> {
    risky_inner(text).map_err(error)
}

fn imperative_inner(text: String) -> Result<bool, String> {
    let out = port::imperative(text)?;
    Ok(out)
}

/// `imperative`.
#[pyfunction]
#[pyo3(name = "imperative", signature = (text))]
fn imperative(text: String) -> PyResult<bool> {
    imperative_inner(text).map_err(error)
}

fn risk_level_inner(text: String, levels: i64) -> Result<f64, String> {
    let out = port::risk_level(text, levels)?;
    Ok(out)
}

/// `risk_level`.
#[pyfunction]
#[pyo3(name = "risk_level", signature = (text, levels=5))]
fn risk_level(text: String, levels: i64) -> PyResult<f64> {
    risk_level_inner(text, levels).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(decide_flat, m)?)?;
    m.add_function(wrap_pyfunction!(decider_name, m)?)?;
    m.add_function(wrap_pyfunction!(normalize, m)?)?;
    m.add_function(wrap_pyfunction!(strip_marks, m)?)?;
    m.add_function(wrap_pyfunction!(readings, m)?)?;
    m.add_function(wrap_pyfunction!(risky, m)?)?;
    m.add_function(wrap_pyfunction!(imperative, m)?)?;
    m.add_function(wrap_pyfunction!(risk_level, m)?)?;
    Ok(())
}
