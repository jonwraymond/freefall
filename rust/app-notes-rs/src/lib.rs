//! Python bindings for `rust/oracles/app_notes/`: generated from the signatures in `port.rs` by rust-anything.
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

fn app_key_flat_inner(name: String) -> Result<String, String> {
    let out = port::app_key_flat(name)?;
    Ok(out)
}

/// `app_key_flat`.
#[pyfunction]
#[pyo3(name = "app_key_flat", signature = (name))]
fn app_key_flat(name: String) -> PyResult<String> {
    app_key_flat_inner(name).map_err(error)
}

fn shown_name_hint_flat_inner(
    app: String,
    running: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let running: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&running)?;
    let out = port::shown_name_hint_flat(app, running)?;
    Ok(out)
}

/// `shown_name_hint_flat`.
#[pyfunction]
#[pyo3(name = "shown_name_hint_flat", signature = (app, running))]
fn shown_name_hint_flat(app: String, running: Bound<'_, PyAny>) -> PyResult<Option<String>> {
    shown_name_hint_flat_inner(app, running).map_err(error)
}

fn check_app_flat_inner(name: String) -> Result<String, String> {
    let out = port::check_app_flat(name)?;
    Ok(out)
}

/// `check_app_flat`.
#[pyfunction]
#[pyo3(name = "check_app_flat", signature = (name))]
fn check_app_flat(name: String) -> PyResult<String> {
    check_app_flat_inner(name).map_err(error)
}

fn check_line_flat_inner(line: String) -> Result<String, String> {
    let out = port::check_line_flat(line)?;
    Ok(out)
}

/// `check_line_flat`.
#[pyfunction]
#[pyo3(name = "check_line_flat", signature = (line))]
fn check_line_flat(line: String) -> PyResult<String> {
    check_line_flat_inner(line).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(app_key_flat, m)?)?;
    m.add_function(wrap_pyfunction!(shown_name_hint_flat, m)?)?;
    m.add_function(wrap_pyfunction!(check_app_flat, m)?)?;
    m.add_function(wrap_pyfunction!(check_line_flat, m)?)?;
    Ok(())
}
