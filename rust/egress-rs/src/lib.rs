//! Python bindings for `rust/oracles/egress/`: generated from the signatures in `port.rs` by rust-anything.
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

fn is_local_flat_inner(kind: String, spec: String, cfg: Bound<'_, PyAny>) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::is_local_flat(kind, spec, cfg)?;
    Ok(out)
}

/// `is_local_flat`.
#[pyfunction]
#[pyo3(name = "is_local_flat", signature = (kind, spec, cfg))]
fn is_local_flat(kind: String, spec: String, cfg: Bound<'_, PyAny>) -> PyResult<bool> {
    is_local_flat_inner(kind, spec, cfg).map_err(error)
}

fn stt_is_local_flat_inner(spec: String, cfg: Bound<'_, PyAny>) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::stt_is_local_flat(spec, cfg)?;
    Ok(out)
}

/// `stt_is_local_flat`.
#[pyfunction]
#[pyo3(name = "stt_is_local_flat", signature = (spec, cfg))]
fn stt_is_local_flat(spec: String, cfg: Bound<'_, PyAny>) -> PyResult<bool> {
    stt_is_local_flat_inner(spec, cfg).map_err(error)
}

fn keep_local_flat_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::keep_local_flat(cfg)?;
    Ok(out)
}

/// `keep_local_flat`.
#[pyfunction]
#[pyo3(name = "keep_local_flat", signature = (cfg))]
fn keep_local_flat(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    keep_local_flat_inner(cfg)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn keep_unnamed_local_flat_inner(
    cfg: Bound<'_, PyAny>,
    why: String,
    voice_hint: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::keep_unnamed_local_flat(cfg, why, voice_hint)?;
    Ok(out)
}

/// `keep_unnamed_local_flat`.
#[pyfunction]
#[pyo3(name = "keep_unnamed_local_flat", signature = (cfg, why, voice_hint=String::from("--stt parakeet:v3")))]
fn keep_unnamed_local_flat(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    why: String,
    voice_hint: String,
) -> PyResult<Py<PyAny>> {
    keep_unnamed_local_flat_inner(cfg, why, voice_hint)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn configured_flat_inner(kind: String, cfg: Bound<'_, PyAny>) -> Result<Vec<String>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::configured_flat(kind, cfg)?;
    Ok(out)
}

/// `configured_flat`.
#[pyfunction]
#[pyo3(name = "configured_flat", signature = (kind, cfg))]
fn configured_flat(kind: String, cfg: Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    configured_flat_inner(kind, cfg).map_err(error)
}

fn check_flat_inner(
    kind: String,
    spec: Bound<'_, PyAny>,
    cfg: Bound<'_, PyAny>,
) -> Result<String, String> {
    let spec: serde_json::Value = crate::pyconv::FromPy::from_py(&spec)?;
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::check_flat(kind, spec, cfg)?;
    Ok(out)
}

/// `check_flat`.
#[pyfunction]
#[pyo3(name = "check_flat", signature = (kind, spec, cfg))]
fn check_flat(kind: String, spec: Bound<'_, PyAny>, cfg: Bound<'_, PyAny>) -> PyResult<String> {
    check_flat_inner(kind, spec, cfg).map_err(error)
}

fn same_spec_inner(spec: String, allowed: String) -> Result<bool, String> {
    let out = port::same_spec(spec, allowed)?;
    Ok(out)
}

/// `same_spec`.
#[pyfunction]
#[pyo3(name = "same_spec", signature = (spec, allowed))]
fn same_spec(spec: String, allowed: String) -> PyResult<bool> {
    same_spec_inner(spec, allowed).map_err(error)
}

fn split_spec_inner(spec: String) -> Result<Vec<String>, String> {
    let out = port::split_spec(spec)?;
    Ok(out)
}

/// `split_spec`.
#[pyfunction]
#[pyo3(name = "split_spec", signature = (spec))]
fn split_spec(spec: String) -> PyResult<Vec<String>> {
    split_spec_inner(spec).map_err(error)
}

fn is_loopback_inner(host: Option<String>) -> Result<bool, String> {
    let out = port::is_loopback(host)?;
    Ok(out)
}

/// `is_loopback`.
#[pyfunction]
#[pyo3(name = "is_loopback", signature = (host))]
fn is_loopback(host: Option<String>) -> PyResult<bool> {
    is_loopback_inner(host).map_err(error)
}

fn check_base_url_flat_inner(
    vendor: String,
    url: String,
    cleartext_ok: bool,
) -> Result<(), String> {
    port::check_base_url_flat(vendor, url, cleartext_ok)?;
    Ok(())
}

/// `check_base_url_flat`.
#[pyfunction]
#[pyo3(name = "check_base_url_flat", signature = (vendor, url, cleartext_ok))]
fn check_base_url_flat(vendor: String, url: String, cleartext_ok: bool) -> PyResult<()> {
    check_base_url_flat_inner(vendor, url, cleartext_ok).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(is_local_flat, m)?)?;
    m.add_function(wrap_pyfunction!(stt_is_local_flat, m)?)?;
    m.add_function(wrap_pyfunction!(keep_local_flat, m)?)?;
    m.add_function(wrap_pyfunction!(keep_unnamed_local_flat, m)?)?;
    m.add_function(wrap_pyfunction!(configured_flat, m)?)?;
    m.add_function(wrap_pyfunction!(check_flat, m)?)?;
    m.add_function(wrap_pyfunction!(same_spec, m)?)?;
    m.add_function(wrap_pyfunction!(split_spec, m)?)?;
    m.add_function(wrap_pyfunction!(is_loopback, m)?)?;
    m.add_function(wrap_pyfunction!(check_base_url_flat, m)?)?;
    Ok(())
}
