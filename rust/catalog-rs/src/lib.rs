//! Python bindings for `rust/oracles/catalog/`: generated from the signatures in `port.rs` by rust-anything.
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

fn parse_flat_inner(
    vendor: String,
    body: Bound<'_, PyAny>,
) -> Result<Vec<serde_json::Value>, String> {
    let body: serde_json::Value = crate::pyconv::FromPy::from_py(&body)?;
    let out = port::parse_flat(vendor, body)?;
    Ok(out)
}

/// `parse_flat`.
#[pyfunction]
#[pyo3(name = "parse_flat", signature = (vendor, body))]
fn parse_flat(py: Python<'_>, vendor: String, body: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    parse_flat_inner(vendor, body)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn parser_flat_inner(
    vendor: String,
    entry: Bound<'_, PyAny>,
) -> Result<Option<serde_json::Value>, String> {
    let entry: serde_json::Value = crate::pyconv::FromPy::from_py(&entry)?;
    let out = port::parser_flat(vendor, entry)?;
    Ok(out)
}

/// `parser_flat`.
#[pyfunction]
#[pyo3(name = "parser_flat", signature = (vendor, entry))]
fn parser_flat(py: Python<'_>, vendor: String, entry: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    parser_flat_inner(vendor, entry)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn valid_cached_model_flat_inner(row: Bound<'_, PyAny>) -> Result<bool, String> {
    let row: serde_json::Value = crate::pyconv::FromPy::from_py(&row)?;
    let out = port::valid_cached_model_flat(row)?;
    Ok(out)
}

/// `valid_cached_model_flat`.
#[pyfunction]
#[pyo3(name = "valid_cached_model_flat", signature = (row))]
fn valid_cached_model_flat(row: Bound<'_, PyAny>) -> PyResult<bool> {
    valid_cached_model_flat_inner(row).map_err(error)
}

fn filtered_flat_inner(
    models: Bound<'_, PyAny>,
    vision: bool,
    tools: bool,
) -> Result<Vec<serde_json::Value>, String> {
    let models: serde_json::Value = crate::pyconv::FromPy::from_py(&models)?;
    let out = port::filtered_flat(models, vision, tools)?;
    Ok(out)
}

/// `filtered_flat`.
#[pyfunction]
#[pyo3(name = "filtered_flat", signature = (models, vision, tools))]
fn filtered_flat(
    py: Python<'_>,
    models: Bound<'_, PyAny>,
    vision: bool,
    tools: bool,
) -> PyResult<Py<PyAny>> {
    filtered_flat_inner(models, vision, tools)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn drives_freefall_flat_inner(model: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let model: serde_json::Value = crate::pyconv::FromPy::from_py(&model)?;
    let out = port::drives_freefall_flat(model)?;
    Ok(out)
}

/// `drives_freefall_flat`.
#[pyfunction]
#[pyo3(name = "drives_freefall_flat", signature = (model))]
fn drives_freefall_flat(py: Python<'_>, model: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    drives_freefall_flat_inner(model)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn catalog_date_flat_inner(fetched_at: f64) -> Result<String, String> {
    let out = port::catalog_date_flat(fetched_at)?;
    Ok(out)
}

/// `catalog_date_flat`.
#[pyfunction]
#[pyo3(name = "catalog_date_flat", signature = (fetched_at))]
fn catalog_date_flat(fetched_at: f64) -> PyResult<String> {
    catalog_date_flat_inner(fetched_at).map_err(error)
}

fn to_json_flat_inner(
    vendor: String,
    fetched_at: f64,
    source: String,
    models: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let models: serde_json::Value = crate::pyconv::FromPy::from_py(&models)?;
    let out = port::to_json_flat(vendor, fetched_at, source, models)?;
    Ok(out)
}

/// `to_json_flat`.
#[pyfunction]
#[pyo3(name = "to_json_flat", signature = (vendor, fetched_at, source, models))]
fn to_json_flat(
    py: Python<'_>,
    vendor: String,
    fetched_at: f64,
    source: String,
    models: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    to_json_flat_inner(vendor, fetched_at, source, models)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_flat, m)?)?;
    m.add_function(wrap_pyfunction!(parser_flat, m)?)?;
    m.add_function(wrap_pyfunction!(valid_cached_model_flat, m)?)?;
    m.add_function(wrap_pyfunction!(filtered_flat, m)?)?;
    m.add_function(wrap_pyfunction!(drives_freefall_flat, m)?)?;
    m.add_function(wrap_pyfunction!(catalog_date_flat, m)?)?;
    m.add_function(wrap_pyfunction!(to_json_flat, m)?)?;
    Ok(())
}
