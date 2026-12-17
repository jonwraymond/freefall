//! Python bindings for `rust/oracles/links/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod port;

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

fn instant_link_inner(name: String) -> Result<Option<String>, String> {
    let out = port::instant_link(name)?;
    Ok(out)
}

/// `instant_link`.
#[pyfunction]
#[pyo3(name = "instant_link", signature = (name))]
fn instant_link(name: String) -> PyResult<Option<String>> {
    instant_link_inner(name).map_err(error)
}

fn link_error_inner(name: String) -> Result<Option<String>, String> {
    let out = port::link_error(name)?;
    Ok(out)
}

/// `link_error`.
#[pyfunction]
#[pyo3(name = "link_error", signature = (name))]
fn link_error(name: String) -> PyResult<Option<String>> {
    link_error_inner(name).map_err(error)
}

fn is_tld_inner(label: String) -> Result<bool, String> {
    let out = port::is_tld(label)?;
    Ok(out)
}

/// `is_tld`.
#[pyfunction]
#[pyo3(name = "is_tld", signature = (label))]
fn is_tld(label: String) -> PyResult<bool> {
    is_tld_inner(label).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(instant_link, m)?)?;
    m.add_function(wrap_pyfunction!(link_error, m)?)?;
    m.add_function(wrap_pyfunction!(is_tld, m)?)?;
    Ok(())
}
