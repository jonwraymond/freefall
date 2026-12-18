//! The Rust port of the safety gate's fast path (`rust/oracles/fastpath/`):
//! `fast_name_ok` — a field name the fast path understands and that names
//! nothing sensitive — `SENSITIVE_FIELD`, `SafetyGate.fast_field`, and the
//! `commands.py` element helpers it stands on.
//!
//! The risk words come from `freefall-risk`; the checks themselves live in
//! `freefall-fastpath`, a plain library this crate re-exports. The Nd category and the scripts are generated tables: Rust's own
//! `char` methods read other Unicode properties and disagree with Python.

#![forbid(unsafe_code)]

use freefall_fastpath::*;
use serde_json::Value;

/// Port of `fast_name_ok_flat` (`rust/oracles/fastpath/fastpath.py:16`).
pub fn fast_name_ok_flat(text: String) -> Result<bool, String> {
    Ok(fast_name_ok(&text))
}

/// Port of `sensitive_field_flat` (`rust/oracles/fastpath/fastpath.py:21`):
/// `bool(SENSITIVE_FIELD.search(text))`.
pub fn sensitive_field_flat(text: String) -> Result<bool, String> {
    Ok(sensitive_field().is_search(&text))
}

/// Port of `element_name_flat` (`rust/oracles/fastpath/fastpath.py:26`): the
/// visible name — title, label, placeholder, help, then id.
pub fn element_name_flat(el: serde_json::Value) -> Result<String, String> {
    Ok(element_name(element(&el)?))
}

/// Port of `element_names_flat` (`rust/oracles/fastpath/fastpath.py:31`):
/// every name the element goes by, the nearest named ancestor when it has none.
pub fn element_names_flat(el: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    Ok(element_names(element(&el)?)
        .into_iter()
        .map(Value::String)
        .collect())
}

/// Port of `element_dialog_flat` (`rust/oracles/fastpath/fastpath.py:36`).
pub fn element_dialog_flat(el: serde_json::Value) -> Result<String, String> {
    Ok(element_dialog(element(&el)?))
}

/// Port of `fast_field_flat` (`rust/oracles/fastpath/fastpath.py:41`): an
/// ordinary named text field the fast path may act on.
pub fn fast_field_flat(el: serde_json::Value) -> Result<bool, String> {
    Ok(fast_field(&el))
}
