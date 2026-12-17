//! The Rust port of `rust/oracles/egress/` (`freefall.safety.egress`): which
//! providers and deciders a caller may pick — what stays on this computer, and
//! what the user configured — plus the three `config.py` helpers it stands on
//! (`split_spec`, `_is_loopback`, `check_base_url`).
//!
//! The `Config` is its fields, in and out: `cfg` is a JSON object with the
//! fields egress reads (a missing one takes `Config()`'s default, `tables.rs`),
//! `base_urls` is the effective table (`Config.base_url`'s environment read
//! folded in) and `cleartext_ok` is `FREEFALL_ALLOW_CLEARTEXT_BASE_URL=1`.
//! Calls that change the Config return `{"cfg": <fields afterwards>, "notes": [...]}`
//! in Python's own words.

#![forbid(unsafe_code)]

mod tables;

use freefall_pycompat::text::{len, lower, repr, strip};
use freefall_pyurl::{
    IpKind, ip_address, ipv4_is_loopback, ipv6_loopback_and_mapped, partition, urlsplit,
};
use serde_json::{Map, Value, json};

use tables::*;

/// The Config fields egress reads, in the flat surface's order.
const FIELDS: [&str; 8] = [
    "provider",
    "decider",
    "stt",
    "live_provider",
    "allowed_providers",
    "allowed_deciders",
    "named",
    "base_urls",
];

// ---- config.py helpers ---------------------------------------------------------

/// Port of `split_spec` (`rust/oracles/egress/egress.py:146`):
/// `"openrouter:google/gemini-2.5-flash"` -> `["openrouter", "google/gemini-2.5-flash"]`.
pub fn split_spec(spec: String) -> Result<Vec<String>, String> {
    let (vendor, sep, rest) = partition(&spec, ':');
    if sep.is_empty() {
        return Ok(vec![lower(strip(vendor)), String::new()]);
    }
    Ok(vec![lower(strip(vendor)), strip(rest).to_string()])
}

/// Port of `is_loopback` (`rust/oracles/egress/egress.py:153`): `config._is_loopback`.
pub fn is_loopback(host: Option<String>) -> Result<bool, String> {
    let Some(host) = host else { return Ok(false) };
    if host.is_empty() {
        return Ok(false);
    }
    // "[::1]" as written in a URL, "localhost." as a fully qualified name.
    let name = lower(host.trim_matches(['[', ']']))
        .trim_end_matches('.')
        .to_string();
    if name == "localhost" {
        return Ok(true);
    }
    Ok(match ip_address(&name) {
        // ::ffff:127.0.0.1 is 127.0.0.1.
        Ok(IpKind::Ipv6) => match ipv6_loopback_and_mapped(&name) {
            Some((_, Some(v4))) => v4 >> 24 == 127,
            Some((loopback, None)) => loopback,
            None => false,
        },
        Ok(IpKind::Ipv4) => ipv4_is_loopback(&name).unwrap_or(false), // any other name may resolve off this Mac
        Err(_) => false,
    })
}

/// Port of `check_base_url_flat` (`rust/oracles/egress/egress.py:161`):
/// `config.check_base_url` with the cleartext environment read passed in.
/// The error never echoes the URL, which may hold a credential.
pub fn check_base_url_flat(vendor: String, url: String, cleartext_ok: bool) -> Result<(), String> {
    let invalid = || {
        format!(
            "ValueError: base URL for {} is not a valid URL",
            repr(&vendor)
        )
    };
    let parts = urlsplit(&url).map_err(|_| invalid())?;
    let host = parts.hostname();
    // a malformed port raises
    parts.port().map_err(|_| invalid())?;
    // `username`/`password` are non-None exactly when the netloc holds an `@`
    if parts.netloc.contains('@') {
        return Err(format!(
            "ValueError: base URL for {} must not contain credentials",
            repr(&vendor)
        ));
    }
    let Some(host) = host.filter(|h| !h.is_empty()) else {
        return Err(format!(
            "ValueError: base URL for {} must be an http:// or https:// URL",
            repr(&vendor)
        ));
    };
    if parts.scheme != "http" && parts.scheme != "https" {
        return Err(format!(
            "ValueError: base URL for {} must be an http:// or https:// URL",
            repr(&vendor)
        ));
    }
    if parts.scheme == "http" && !is_loopback(Some(host.clone()))? && !cleartext_ok {
        return Err(format!(
            "ValueError: base URL for {} uses cleartext http:// to {}, which would send keys and screenshots unencrypted; use https://, an SSH tunnel to a local port, or set FREEFALL_ALLOW_CLEARTEXT_BASE_URL=1",
            repr(&vendor),
            repr(&host)
        ));
    }
    Ok(())
}

// ---- egress.py ---------------------------------------------------------------------

/// The Config as egress reads it: the fields, a missing one at `Config()`'s default.
struct Cfg {
    fields: Map<String, Value>,
    /// `cfg.base_urls` after `dict(...)`: the effective table.
    base_urls: Map<String, Value>,
    cleartext_ok: bool,
}

impl Cfg {
    /// `_cfg(state)`: `Cfg(**{Config() defaults} | {state fields})`.
    fn from_state(state: &Value) -> Result<Cfg, String> {
        let bad = |what: &str| format!("TypeError: base_urls {what}");
        let Some(state) = state.as_object() else {
            return Err("TypeError: 'int' object is not a mapping".to_string());
        };
        let mut fields = Map::new();
        for key in FIELDS {
            fields.insert(
                key.to_string(),
                state.get(key).cloned().unwrap_or_else(|| default(key)),
            );
        }
        let base_urls = match &fields["base_urls"] {
            Value::Object(m) => m.clone(),
            Value::Array(pairs) => {
                let mut m = Map::new();
                for pair in pairs {
                    let Some([k, v]) = pair.as_array().map(Vec::as_slice) else {
                        return Err(bad("update sequence element is not a pair"));
                    };
                    let Value::String(k) = k else {
                        return Err(bad("keys must be str"));
                    };
                    m.insert(k.clone(), v.clone());
                }
                m
            }
            _ => return Err(bad("is not a mapping")),
        };
        fields.insert("base_urls".into(), Value::Object(base_urls.clone()));
        Ok(Cfg {
            fields,
            base_urls,
            cleartext_ok: truthy(state.get("cleartext_ok").unwrap_or(&Value::Null)),
        })
    }

    fn get(&self, key: &str) -> Value {
        self.fields.get(key).cloned().unwrap_or(Value::Null)
    }

    /// A field the module uses as a `str`.
    fn text(&self, key: &str) -> Result<String, String> {
        match self.get(key) {
            Value::String(s) => Ok(s),
            _ => Err(format!("TypeError: cfg.{key} must be a str")),
        }
    }

    /// `Config.base_url`: the configured URL (trailing slashes removed), checked.
    fn base_url(&self, vendor: &str) -> Result<String, String> {
        let url = self.base_url_unchecked(vendor)?;
        if !url.is_empty() {
            check_base_url_flat(vendor.to_string(), url.clone(), self.cleartext_ok)?;
        }
        Ok(url)
    }

    /// `Config.base_url_unchecked`: `(env or self.base_urls.get(vendor) or "").rstrip("/")`,
    /// the environment already folded into the table.
    fn base_url_unchecked(&self, vendor: &str) -> Result<String, String> {
        match self.base_urls.get(vendor) {
            None | Some(Value::Null) => Ok(String::new()),
            Some(Value::String(s)) if !s.is_empty() => Ok(s.trim_end_matches('/').to_string()),
            Some(Value::Bool(false)) | Some(Value::Number(_))
                if !self.base_urls.get(vendor).is_some_and(truthy) =>
            {
                Ok(String::new())
            }
            Some(Value::String(_)) => Ok(String::new()),
            Some(_) => Err(format!("TypeError: base URL for {vendor} is not a str")),
        }
    }

    /// `_state(c)`: the fields afterwards, in the flat surface's shape.
    fn state(&self) -> Result<Value, String> {
        let mut out = Map::new();
        for key in FIELDS {
            let value = match key {
                "named" => Value::Array(sorted_strings("named", &self.get(key))?),
                "allowed_providers" | "allowed_deciders" => Value::Array(
                    sequence(&self.get(key))
                        .ok_or_else(|| format!("TypeError: cfg.{key} is not iterable"))?,
                ),
                _ => self.get(key),
            };
            out.insert(key.to_string(), value);
        }
        out.insert("cleartext_ok".into(), Value::Bool(self.cleartext_ok));
        Ok(Value::Object(out))
    }
}

fn default(key: &str) -> Value {
    match key {
        "provider" => json!(DEFAULT_PROVIDER),
        "decider" => json!(DEFAULT_DECIDER),
        "stt" => json!(DEFAULT_STT),
        "live_provider" => json!(DEFAULT_LIVE_PROVIDER),
        "allowed_providers" | "allowed_deciders" | "named" => json!([]),
        "base_urls" => Value::Object(
            DEFAULT_BASE_URLS
                .iter()
                .map(|(k, v)| (k.to_string(), json!(v)))
                .collect(),
        ),
        _ => Value::Null,
    }
}

/// Python truthiness.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::Bool(true) => true,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// `[*value]` as Python unpacks it: a list is its items, a string its characters,
/// a dict its keys.
fn sequence(v: &Value) -> Option<Vec<Value>> {
    match v {
        Value::Array(a) => Some(a.clone()),
        Value::String(s) => Some(s.chars().map(|c| json!(c.to_string())).collect()),
        Value::Object(o) => Some(o.keys().map(|k| json!(k)).collect()),
        _ => None,
    }
}

/// `sorted(cfg.named)`.
fn sorted_strings(what: &str, v: &Value) -> Result<Vec<Value>, String> {
    let items = sequence(v).ok_or_else(|| format!("TypeError: cfg.{what} is not iterable"))?;
    let mut strs: Vec<String> = Vec::new();
    for item in items {
        match item {
            Value::String(s) => strs.push(s),
            _ => {
                return Err(format!(
                    "TypeError: '<' not supported between 'str' and another type in cfg.{what}"
                ));
            }
        }
    }
    strs.sort();
    Ok(strs.into_iter().map(|s| json!(s)).collect())
}

/// `x in container` as Python reads it on a list, a string (substring) or a dict (keys).
fn py_in(needle: &str, container: &Value) -> Result<bool, String> {
    match container {
        Value::Array(a) => Ok(a.iter().any(|x| x.as_str() == Some(needle))),
        Value::String(s) => Ok(s.contains(needle)),
        Value::Object(o) => Ok(o.contains_key(needle)),
        _ => Err(format!(
            "TypeError: argument of type is not iterable ('{needle}' in ...)"
        )),
    }
}

/// Port of `same_spec` (`rust/oracles/egress/egress.py:167`): `egress._same`.
pub fn same_spec(spec: String, allowed: String) -> Result<bool, String> {
    if strip(&allowed) == "*" {
        return Ok(true);
    }
    let (vendor, rest) = split_pair(&spec)?;
    let (a_vendor, a_rest) = split_pair(&allowed)?;
    if a_vendor.is_empty() || vendor != a_vendor {
        return Ok(false);
    }
    Ok(a_rest.is_empty() || rest == a_rest)
}

fn split_pair(spec: &str) -> Result<(String, String), String> {
    let v = split_spec(spec.to_string())?;
    Ok((v[0].clone(), v[1].clone()))
}

/// `_loopback_server`: the vendor's configured server is on this computer.
fn loopback_server(cfg: &Cfg, vendor: &str) -> Result<bool, String> {
    let Ok(url) = cfg.base_url(vendor) else {
        return Ok(false);
    };
    let url: &str = if url.is_empty() && vendor == "nemotron" {
        "http://127.0.0.1:8000/v1" // decide/nemotron.py's default
    } else {
        url.as_str()
    };
    let parts = urlsplit(url)?;
    is_loopback(parts.hostname())
}

/// Port of `is_local_flat` (`rust/oracles/egress/egress.py:173`): `egress.is_local(kind, spec, cfg)`.
pub fn is_local_flat(kind: String, spec: String, cfg: Value) -> Result<bool, String> {
    let cfg = Cfg::from_state(&cfg)?;
    is_local(&kind, &spec, &cfg)
}

fn is_local(kind: &str, spec: &str, cfg: &Cfg) -> Result<bool, String> {
    let (vendor, rest) = split_pair(spec)?;
    if kind == "decider" {
        if OFFLINE_DECIDERS.contains(&vendor.as_str()) {
            return Ok(true);
        }
        if vendor == "structured" {
            // structured:<provider spec>
            return Ok(!rest.is_empty() && is_local("provider", &rest, cfg)?);
        }
        return Ok(SELF_HOSTED.contains(&vendor.as_str()) && loopback_server(cfg, &vendor)?);
    }
    if OFFLINE_PROVIDERS.contains(&vendor.as_str()) {
        return Ok(true);
    }
    Ok(SELF_HOSTED.contains(&vendor.as_str()) && loopback_server(cfg, &vendor)?)
}

/// Port of `stt_is_local_flat` (`rust/oracles/egress/egress.py:178`): `egress.stt_is_local(spec, cfg)`.
pub fn stt_is_local_flat(spec: String, cfg: Value) -> Result<bool, String> {
    let cfg = Cfg::from_state(&cfg)?;
    let (vendor, _) = split_pair(&spec)?;
    if OFFLINE_STT.contains(&vendor.as_str())
        || vendor == LOCAL_VENDOR
        || LOCAL_SPEECH_MODELS.contains(&spec.as_str())
    {
        // whisper-local only ever talks to a loopback server (stt.loopback_url).
        return Ok(true);
    }
    Ok(vendor == "openai-compatible" && loopback_server(&cfg, &vendor)?)
}

/// Port of `keep_local_flat` (`rust/oracles/egress/egress.py:183`): `egress.keep_local(cfg)`.
pub fn keep_local_flat(cfg: Value) -> Result<Value, String> {
    let mut cfg = Cfg::from_state(&cfg)?;
    if !is_local("provider", &cfg.text("provider")?, &cfg)? {
        return Ok(json!({ "cfg": cfg.state()?, "notes": [] }));
    }
    let why = format!("your model {} runs on this computer", cfg.text("provider")?);
    let notes = keep_unnamed_local(&mut cfg, &why, "Settings > Voice, or --stt parakeet:v3")?;
    Ok(json!({ "cfg": cfg.state()?, "notes": notes }))
}

/// Port of `keep_unnamed_local_flat` (`rust/oracles/egress/egress.py:192`):
/// `egress.keep_unnamed_local(cfg, why, voice_hint)`.
pub fn keep_unnamed_local_flat(
    cfg: Value,
    why: String,
    voice_hint: String,
) -> Result<Value, String> {
    let mut cfg = Cfg::from_state(&cfg)?;
    let notes = keep_unnamed_local(&mut cfg, &why, &voice_hint)?;
    Ok(json!({ "cfg": cfg.state()?, "notes": notes }))
}

fn keep_unnamed_local(cfg: &mut Cfg, why: &str, voice_hint: &str) -> Result<Vec<Value>, String> {
    let mut notes = Vec::new();
    if !py_in("decider", &cfg.get("named"))? && !is_local("decider", &cfg.text("decider")?, cfg)? {
        notes.push(json!(format!(
            "{why}, so the safety check uses the offline 'local' checker instead of {} (set decider to choose a hosted one)",
            cfg.text("decider")?
        )));
        cfg.fields.insert("decider".into(), json!("local"));
    }
    if !py_in("stt", &cfg.get("named"))? && !stt_is_local_flat(cfg.text("stt")?, cfg.state()?)? {
        notes.push(json!(format!(
            "{why}, so push to talk does not send your voice to {}: pick a speech model on this computer ({voice_hint}), or set stt to choose a hosted one",
            cfg.text("stt")?
        )));
        cfg.fields.insert("stt".into(), json!("off"));
    }
    Ok(notes)
}

/// Port of `configured_flat` (`rust/oracles/egress/egress.py:198`): `egress.configured(kind, cfg)`.
pub fn configured_flat(kind: String, cfg: Value) -> Result<Vec<String>, String> {
    let cfg = Cfg::from_state(&cfg)?;
    let values = configured(&kind, &cfg)?;
    values
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| "TypeError: a configured spec is not a str".to_string())
        })
        .collect()
}

fn configured(kind: &str, cfg: &Cfg) -> Result<Vec<Value>, String> {
    let (own, allowed) = if kind == "decider" {
        ("decider", "allowed_deciders")
    } else if kind == "live provider" {
        ("live_provider", "allowed_providers")
    } else {
        ("provider", "allowed_providers")
    };
    let mut out = vec![cfg.get(own)];
    out.extend(
        sequence(&cfg.get(allowed))
            .ok_or_else(|| format!("TypeError: cfg.{allowed} is not iterable"))?,
    );
    Ok(out)
}

/// Port of `check_flat` (`rust/oracles/egress/egress.py:203`): `egress.check(kind, spec, cfg)`.
pub fn check_flat(kind: String, spec: Value, cfg: Value) -> Result<String, String> {
    let cfg = Cfg::from_state(&cfg)?;
    let Some(spec) = spec.as_str() else {
        return Err(format!("ValueError: invalid {kind}"));
    };
    let trimmed = strip(spec);
    if trimmed.is_empty() || len(spec) > 256 {
        return Err(format!("ValueError: invalid {kind}"));
    }
    let configured_specs = configured(&kind, &cfg)?;
    let allowed: Vec<&str> = configured_specs
        .iter()
        .filter_map(|s| s.as_str())
        .filter(|s| !strip(s).is_empty())
        .collect();
    if allowed
        .iter()
        .any(|a| same_spec(trimmed.to_string(), a.to_string()).unwrap_or(false))
        || is_local(&kind, trimmed, &cfg)?
    {
        return Ok(trimmed.to_string());
    }
    let setting = if kind == "decider" {
        "allowed_deciders"
    } else {
        "allowed_providers"
    };
    Err(format!(
        "ValueError: {kind} {} is not allowed: a caller can choose only {} (add others to {setting} in your config) or one that stays on this computer",
        repr(trimmed),
        allowed
            .iter()
            .map(|a| repr(a))
            .collect::<Vec<_>>()
            .join(", ")
    ))
}
