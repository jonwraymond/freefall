//! Python bindings for `rust/oracles/fastpath/`: generated from the signatures in `port.rs` by rust-anything.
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

fn fast_name_ok_flat_inner(text: String) -> Result<bool, String> {
    let out = port::fast_name_ok_flat(text)?;
    Ok(out)
}

/// `fast_name_ok_flat`.
#[pyfunction]
#[pyo3(name = "fast_name_ok_flat", signature = (text))]
fn fast_name_ok_flat(text: String) -> PyResult<bool> {
    fast_name_ok_flat_inner(text).map_err(error)
}

fn sensitive_field_flat_inner(text: String) -> Result<bool, String> {
    let out = port::sensitive_field_flat(text)?;
    Ok(out)
}

/// `sensitive_field_flat`.
#[pyfunction]
#[pyo3(name = "sensitive_field_flat", signature = (text))]
fn sensitive_field_flat(text: String) -> PyResult<bool> {
    sensitive_field_flat_inner(text).map_err(error)
}

fn element_name_flat_inner(el: Bound<'_, PyAny>) -> Result<String, String> {
    let el: serde_json::Value = crate::pyconv::FromPy::from_py(&el)?;
    let out = port::element_name_flat(el)?;
    Ok(out)
}

/// `element_name_flat`.
#[pyfunction]
#[pyo3(name = "element_name_flat", signature = (el))]
fn element_name_flat(el: Bound<'_, PyAny>) -> PyResult<String> {
    element_name_flat_inner(el).map_err(error)
}

fn element_names_flat_inner(el: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let el: serde_json::Value = crate::pyconv::FromPy::from_py(&el)?;
    let out = port::element_names_flat(el)?;
    Ok(out)
}

/// `element_names_flat`.
#[pyfunction]
#[pyo3(name = "element_names_flat", signature = (el))]
fn element_names_flat(py: Python<'_>, el: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    element_names_flat_inner(el)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn element_dialog_flat_inner(el: Bound<'_, PyAny>) -> Result<String, String> {
    let el: serde_json::Value = crate::pyconv::FromPy::from_py(&el)?;
    let out = port::element_dialog_flat(el)?;
    Ok(out)
}

/// `element_dialog_flat`.
#[pyfunction]
#[pyo3(name = "element_dialog_flat", signature = (el))]
fn element_dialog_flat(el: Bound<'_, PyAny>) -> PyResult<String> {
    element_dialog_flat_inner(el).map_err(error)
}

fn fast_field_flat_inner(el: Bound<'_, PyAny>) -> Result<bool, String> {
    let el: serde_json::Value = crate::pyconv::FromPy::from_py(&el)?;
    let out = port::fast_field_flat(el)?;
    Ok(out)
}

/// `fast_field_flat`.
#[pyfunction]
#[pyo3(name = "fast_field_flat", signature = (el))]
fn fast_field_flat(el: Bound<'_, PyAny>) -> PyResult<bool> {
    fast_field_flat_inner(el).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fast_name_ok_flat, m)?)?;
    m.add_function(wrap_pyfunction!(sensitive_field_flat, m)?)?;
    m.add_function(wrap_pyfunction!(element_name_flat, m)?)?;
    m.add_function(wrap_pyfunction!(element_names_flat, m)?)?;
    m.add_function(wrap_pyfunction!(element_dialog_flat, m)?)?;
    m.add_function(wrap_pyfunction!(fast_field_flat, m)?)?;
    Ok(())
}
