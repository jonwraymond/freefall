//! Python bindings for `rust/oracles/redact/`: generated from the signatures in `port.rs` by rust-anything.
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

fn redact_with_inner(text: String, values: Vec<String>) -> Result<String, String> {
    let out = port::redact_with(text, values)?;
    Ok(out)
}

/// `redact_with`.
#[pyfunction]
#[pyo3(name = "redact_with", signature = (text, values))]
fn redact_with(text: String, values: Vec<String>) -> PyResult<String> {
    redact_with_inner(text, values).map_err(error)
}

fn redact_provider_text_with_inner(text: String, values: Vec<String>) -> Result<String, String> {
    let out = port::redact_provider_text_with(text, values)?;
    Ok(out)
}

/// `redact_provider_text_with`.
#[pyfunction]
#[pyo3(name = "redact_provider_text_with", signature = (text, values))]
fn redact_provider_text_with(text: String, values: Vec<String>) -> PyResult<String> {
    redact_provider_text_with_inner(text, values).map_err(error)
}

fn error_text_flat_inner(
    name: String,
    detail: String,
    host: Option<String>,
    limit: i64,
) -> Result<String, String> {
    let out = port::error_text_flat(name, detail, host, limit)?;
    Ok(out)
}

/// `error_text_flat`.
#[pyfunction]
#[pyo3(name = "error_text_flat", signature = (name, detail, host, limit=300))]
fn error_text_flat(
    name: String,
    detail: String,
    host: Option<String>,
    limit: i64,
) -> PyResult<String> {
    error_text_flat_inner(name, detail, host, limit).map_err(error)
}

fn scrub_long_tokens_inner(text: String) -> Result<String, String> {
    let out = port::scrub_long_tokens(text)?;
    Ok(out)
}

/// `scrub_long_tokens`.
#[pyfunction]
#[pyo3(name = "scrub_long_tokens", signature = (text))]
fn scrub_long_tokens(text: String) -> PyResult<String> {
    scrub_long_tokens_inner(text).map_err(error)
}

fn scrub_url_token_inner(token: String) -> Result<String, String> {
    let out = port::scrub_url_token(token)?;
    Ok(out)
}

/// `scrub_url_token`.
#[pyfunction]
#[pyo3(name = "scrub_url_token", signature = (token))]
fn scrub_url_token(token: String) -> PyResult<String> {
    scrub_url_token_inner(token).map_err(error)
}

fn url_end_inner(url: String) -> Result<i64, String> {
    let out = port::url_end(url)?;
    Ok(out)
}

/// `url_end`.
#[pyfunction]
#[pyo3(name = "url_end", signature = (url))]
fn url_end(url: String) -> PyResult<i64> {
    url_end_inner(url).map_err(error)
}

fn url_origin_inner(text: String) -> Result<String, String> {
    let out = port::url_origin(text)?;
    Ok(out)
}

/// `url_origin`.
#[pyfunction]
#[pyo3(name = "url_origin", signature = (text))]
fn url_origin(text: String) -> PyResult<String> {
    url_origin_inner(text).map_err(error)
}

fn looks_random_inner(piece: String) -> Result<bool, String> {
    let out = port::looks_random(piece)?;
    Ok(out)
}

/// `looks_random`.
#[pyfunction]
#[pyo3(name = "looks_random", signature = (piece))]
fn looks_random(piece: String) -> PyResult<bool> {
    looks_random_inner(piece).map_err(error)
}

fn looks_base64_inner(run: String) -> Result<bool, String> {
    let out = port::looks_base64(run)?;
    Ok(out)
}

/// `looks_base64`.
#[pyfunction]
#[pyo3(name = "looks_base64", signature = (run))]
fn looks_base64(run: String) -> PyResult<bool> {
    looks_base64_inner(run).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(redact_with, m)?)?;
    m.add_function(wrap_pyfunction!(redact_provider_text_with, m)?)?;
    m.add_function(wrap_pyfunction!(error_text_flat, m)?)?;
    m.add_function(wrap_pyfunction!(scrub_long_tokens, m)?)?;
    m.add_function(wrap_pyfunction!(scrub_url_token, m)?)?;
    m.add_function(wrap_pyfunction!(url_end, m)?)?;
    m.add_function(wrap_pyfunction!(url_origin, m)?)?;
    m.add_function(wrap_pyfunction!(looks_random, m)?)?;
    m.add_function(wrap_pyfunction!(looks_base64, m)?)?;
    Ok(())
}
