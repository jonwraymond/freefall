//! Python bindings for `rust/oracles/instant/`: generated from the signatures in `port.rs` by rust-anything.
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

fn match_flat_inner(
    text: String,
    last_scroll: Option<Bound<'_, PyAny>>,
    now: Option<f64>,
    platform: Option<String>,
    app: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let last_scroll: Option<serde_json::Value> = match &last_scroll {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::match_flat(text, last_scroll, now, platform, app)?;
    Ok(out)
}

/// `match_flat`.
#[pyfunction]
#[pyo3(name = "match_flat", signature = (text, last_scroll=None, now=None, platform=None, app=None))]
fn match_flat(
    py: Python<'_>,
    text: String,
    last_scroll: Option<Bound<'_, PyAny>>,
    now: Option<f64>,
    platform: Option<String>,
    app: Option<String>,
) -> PyResult<Py<PyAny>> {
    match_flat_inner(text, last_scroll, now, platform, app)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn plan_lines_inner(
    intent: Bound<'_, PyAny>,
    width: i64,
    height: i64,
    pointer: Option<Bound<'_, PyAny>>,
) -> Result<Vec<String>, String> {
    let intent: serde_json::Value = crate::pyconv::FromPy::from_py(&intent)?;
    let pointer: Option<Vec<serde_json::Value>> = match &pointer {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::plan_lines(intent, width, height, pointer)?;
    Ok(out)
}

/// `plan_lines`.
#[pyfunction]
#[pyo3(name = "plan_lines", signature = (intent, width, height, pointer=None))]
fn plan_lines(
    intent: Bound<'_, PyAny>,
    width: i64,
    height: i64,
    pointer: Option<Bound<'_, PyAny>>,
) -> PyResult<Vec<String>> {
    plan_lines_inner(intent, width, height, pointer).map_err(error)
}

fn pointer_in_frame_flat_inner(
    gx: Bound<'_, PyAny>,
    gy: Bound<'_, PyAny>,
    frame: Bound<'_, PyAny>,
    displays: Bound<'_, PyAny>,
) -> Result<Option<Vec<i64>>, String> {
    let gx: serde_json::Value = crate::pyconv::FromPy::from_py(&gx)?;
    let gy: serde_json::Value = crate::pyconv::FromPy::from_py(&gy)?;
    let frame: serde_json::Value = crate::pyconv::FromPy::from_py(&frame)?;
    let displays: serde_json::Value = crate::pyconv::FromPy::from_py(&displays)?;
    let out = port::pointer_in_frame_flat(gx, gy, frame, displays)?;
    Ok(out)
}

/// `pointer_in_frame_flat`.
#[pyfunction]
#[pyo3(name = "pointer_in_frame_flat", signature = (gx, gy, frame, displays))]
fn pointer_in_frame_flat(
    py: Python<'_>,
    gx: Bound<'_, PyAny>,
    gy: Bound<'_, PyAny>,
    frame: Bound<'_, PyAny>,
    displays: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    pointer_in_frame_flat_inner(gx, gy, frame, displays)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn is_browser_inner(app: Option<String>) -> Result<bool, String> {
    let out = port::is_browser(app)?;
    Ok(out)
}

/// `is_browser`.
#[pyfunction]
#[pyo3(name = "is_browser", signature = (app))]
fn is_browser(app: Option<String>) -> PyResult<bool> {
    is_browser_inner(app).map_err(error)
}

fn resolve_platform_inner(platform: Option<String>) -> Result<String, String> {
    let out = port::resolve_platform(platform)?;
    Ok(out)
}

/// `resolve_platform`.
#[pyfunction]
#[pyo3(name = "resolve_platform", signature = (platform))]
fn resolve_platform(platform: Option<String>) -> PyResult<String> {
    resolve_platform_inner(platform).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(match_flat, m)?)?;
    m.add_function(wrap_pyfunction!(plan_lines, m)?)?;
    m.add_function(wrap_pyfunction!(pointer_in_frame_flat, m)?)?;
    m.add_function(wrap_pyfunction!(is_browser, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_platform, m)?)?;
    Ok(())
}
