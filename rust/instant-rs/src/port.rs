//! The Rust port of `rust/oracles/instant/` (`freefall.instant`): the instant
//! commands that need no model — scroll, next tab, zoom, press, click, type,
//! open — and "again" / "a little more" after a scroll, plus `plan`, which
//! turns an Intent into command lines on a frame, and `pointer_in_frame`.
//!
//! On `freefall_pycompat` (Python `re` and `str`), `freefall_pytext` (NFC) and
//! upstream's own `freefall_lines` (`parse_combo`, `quote`, already ported and
//! parity-tested there). Links come from `freefall-links` (`instant_link`,
//! `link_error`, the links unit's port). The grammar's sources and constants are generated
//! (`port/patterns.rs`).

#![forbid(unsafe_code)]

mod patterns;

use freefall_lines::commands::quote;
use freefall_lines::keys::parse_combo;
use freefall_pycompat::pattern::Flags;
use freefall_pycompat::re::{PyRe, group};
use freefall_pycompat::text::{
    self, int, is_printable, len, lower, repr, round, rstrip, split, strip,
};
use freefall_pytext::unicodedata::nfc;
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

use patterns::*;

/// `re.I`.
fn i() -> Flags {
    Flags {
        ignore_case: true,
        ..Default::default()
    }
}
/// `re.I | re.S`.
fn is() -> Flags {
    Flags {
        ignore_case: true,
        dotall: true,
        ..Default::default()
    }
}

/// Port of `is_browser` (`rust/oracles/instant/instant_source.py:139`).
pub fn is_browser(app: Option<String>) -> Result<bool, String> {
    let Some(app) = app else { return Ok(false) };
    let without_exe = RES
        .get_or_init(build)
        .exe_end
        .sub(strip(&lower(&app)), 0, |_| String::new());
    let name = strip(&without_exe);
    Ok(BROWSER_NAMES.contains(&name)
        || RES.get_or_init(build).browser_family.match_(name).is_some())
}

/// Port of `resolve_platform` (`rust/oracles/instant/platforms_source.py:24`):
/// None is the brain's own OS, which the module reads as macOS off Windows.
pub fn resolve_platform(platform: Option<String>) -> Result<String, String> {
    match platform {
        None => Ok("macos".to_string()),
        Some(p) if matches!(p.as_str(), "macos" | "windows" | "linux") => Ok(p),
        Some(p) => Err(format!("ValueError: unknown platform {}", repr(&p))),
    }
}

/// Port of `match_flat` (`rust/oracles/instant/instant.py:17`):
/// `instant.match(...)` with the Intent as its fields.
pub fn match_flat(
    text: String,
    last_scroll: Option<Value>,
    now: Option<f64>,
    platform: Option<String>,
    app: Option<String>,
) -> Result<Option<Value>, String> {
    let ls: Option<(Value, Value, Value)> = match last_scroll {
        None => None,
        Some(v) => {
            let o = as_obj(&v)?;
            Some((field(o, "t")?, field(o, "dx")?, field(o, "dy")?))
        }
    };
    if text.contains('\n') && strip(&text).contains('\n')
        || len(&text) > MAX_TYPE_CHARS as usize + 16
    {
        return Ok(None);
    }
    // Do this before stripping sentence punctuation: a final dot or ! may
    // belong to the address. Keep multi-part requests on the planner path.
    let req = RES
        .get_or_init(build)
        .polite
        .sub(strip(&text), 0, |_| String::new());
    let cut;
    let mut req: &str = &req;
    if let Some(p) = RES.get_or_init(build).please_suffix.search(req) {
        let r = rstrip(&req[..p.get(0).map_or(0, |m| m.start())]);
        cut = r.strip_suffix(',').unwrap_or(r).to_string();
        req = &cut;
    }
    if let Some(m) = RES.get_or_init(build).open_any.fullmatch(req) {
        let rest = group(&m, 1);
        let quoted = quoted(rest);
        if quoted.is_some() || !rest.chars().any(text::is_space) {
            // `quoted or rest`: an empty quoted body falls back to the literal.
            let name = quoted.as_deref().filter(|q| !q.is_empty()).unwrap_or(rest);
            let mut link = freefall_links::instant_link(name.to_string())?;
            // A dictated sentence ends in a full stop: "Open Amazon.com." Retry an
            // unquoted bare name without one trailing period, and keep the result
            // only when it is an https link to a host with a real TLD.
            if quoted.is_none()
                && rest.ends_with('.')
                && !rest.contains(['/', '#', '?'])
                && link.as_deref().is_none_or(|l| !l.starts_with("https://"))
                && let Some(retry) =
                    freefall_links::instant_link(rest[..rest.len() - 1].to_string())?
                && retry.starts_with("https://")
            {
                link = Some(retry);
            }
            if let Some(link) = link {
                return Ok(Some(intent("open", &[("text", json!(link))])));
            }
        }
    }
    let replaced = req.replace('’', "'");
    let s = strip(rstrip_chars(&replaced, " .!"));
    if s.is_empty() {
        return Ok(None);
    }
    let low = lower(s);
    // Split the verb on any whitespace run, not just a literal space (#422).
    let Some(verb_match) = RES.get_or_init(build).verb_split.match_(s) else {
        return Ok(None);
    };
    let verb = lower(group(&verb_match, 1));
    let rest = strip(group(&verb_match, 2));

    // Quoted words are text to act on, never a shortcut ("search 'undo'").
    if !s.contains(['"', '\'', '“', '”', '‘', '«', '»']) {
        // Dictation may send decomposed accents, which the phrases never match.
        let nfc_low = nfc(&low);
        let norm = strip(trim_start(&nfc_low));
        if let Some(m) = RES.get_or_init(build).shortcut.match_(norm)
            && let Some(name) = lastgroup(&m)
        {
            if BROWSER_ONLY.contains(&name.as_str()) && !is_browser(app)? {
                // Not here, and not as anything else either: "open the find bar"
                // must not become `open "find bar"`.
                return Ok(None);
            }
            return Ok(Some(intent(
                "press",
                &[("keys", json!(shortcut_keys(&name, platform)?))],
            )));
        }
    }

    if verb == "type" && !rest.is_empty() {
        let body: String = match quoted(rest) {
            Some(q) => q,
            None => {
                // Unquoted: literal text only when it does not read like a task.
                let r = RES.get_or_init(build);
                if r.article.match_(rest).is_some() || r.tasky.is_search(rest) {
                    return Ok(None);
                }
                rest.to_string()
            }
        };
        if body.is_empty()
            || len(&body) > MAX_TYPE_CHARS as usize
            || body.contains('\n')
            || !is_printable(&body)
        {
            return Ok(None);
        }
        return Ok(Some(intent("type", &[("text", json!(body))])));
    }

    if verb == "open" && !rest.is_empty() {
        let r = RES.get_or_init(build);
        let the_my = r.the_my.sub(rest, 0, |_| String::new());
        let app_suffix = r.app_suffix.sub(strip(&the_my), 0, |_| String::new());
        let folder_suffix = r
            .folder_suffix
            .sub(strip(&app_suffix), 0, |_| String::new());
        let name = strip(&folder_suffix);
        if name.is_empty()
            || len(name) > MAX_OPEN_CHARS as usize
            || split(name).len() > 4
            || !r.open_name.match_(name).is_some()
            || r.article.match_(name).is_some()
            || r.tasky.is_search(name)
            || [
                "tab",
                "window",
                "it",
                "this",
                "that",
                "up",
                "a new tab",
                "new tab",
            ]
            .contains(&lower(name).as_str())
        {
            return Ok(None);
        }
        return Ok(Some(intent("open", &[("text", json!(name))])));
    }

    let r = RES.get_or_init(build);
    if let Some(m) = r.scroll.match_(&low) {
        let sign = if group(&m, 1) == "down" { 1 } else { -1 };
        let mut notches = DEFAULT_NOTCHES;
        let g2 = group(&m, 2);
        let g3 = group(&m, 3);
        if !g2.is_empty() {
            notches = int(g2).unwrap_or(0);
            if !(1..=MAX_NOTCHES).contains(&notches) {
                return Ok(None);
            }
        } else if !g3.is_empty() {
            notches = if g3.contains("lot") {
                8
            } else if g3 == "more" {
                DEFAULT_NOTCHES
            } else {
                1
            };
        }
        return Ok(Some(intent(
            "scroll",
            &[("dy", json!(sign * notches * NOTCH_PX))],
        )));
    }

    if let Some(m) = r.page_scroll.match_(&low) {
        let sign = if group(&m, 1) == "down" { 1.0 } else { -1.0 };
        if !group(&m, 2).is_empty() {
            return Ok(Some(intent("scroll", &[("pages", json!(sign * 0.5))])));
        }
        let g3 = group(&m, 3);
        let n = NUM
            .iter()
            .find(|(k, _)| *k == g3)
            .map_or_else(|| int(g3).unwrap_or(0), |(_, v)| *v);
        if !(1..=MAX_PAGES).contains(&n) {
            return Ok(None);
        }
        return Ok(Some(intent("scroll", &[("pages", json!(sign * n as f64))])));
    }

    if let Some(m) = r.page_key.match_(&low) {
        let pages = if group(&m, 1) == "down" { 1.0 } else { -1.0 };
        return Ok(Some(intent("scroll", &[("pages", json!(pages))])));
    }

    if r.another_page.match_(&low).is_some() {
        if let Some(repeat) = repeat_of(&ls, now, 1.0)? {
            return Ok(Some(repeat));
        }
        if low.starts_with("another") && !low.contains("page") && !low.contains("screen") {
            return Ok(None); // a bare "another" means nothing without a scroll just before
        }
        return Ok(Some(intent("scroll", &[("pages", json!(1.0))])));
    }

    if let Some(m) = r.tab.match_(&low) {
        let keys = if group(&m, 1) == "next" {
            json!(["control", "tab"])
        } else {
            json!(["control", "shift", "tab"])
        };
        return Ok(Some(intent("press", &[("keys", keys)])));
    }

    if let Some(m) = r.zoom.match_(&low) {
        let shortcut = if resolve_platform(platform)? == "macos" {
            "cmd"
        } else {
            "control"
        };
        let key = if group(&m, 1) == "in" { "=" } else { "-" };
        return Ok(Some(intent("press", &[("keys", json!([shortcut, key]))])));
    }

    if verb == "press" && !rest.is_empty() {
        let the_prefix = r.the_prefix.sub(rest, 0, |_| String::new());
        let key_suffix = r.key_suffix.sub(&the_prefix, 0, |_| String::new());
        let chord = strip(&key_suffix);
        let spaced = chord.replace('+', " ");
        let words: Vec<&str> = split(&spaced);
        if words.is_empty() || words.len() > 5 {
            return Ok(None);
        }
        let Some(keys) = parse_combo(&words.join("+"), false) else {
            return Ok(None);
        };
        return Ok(Some(intent("press", &[("keys", json!(keys))])));
    }

    if let Some(m) = r.click.match_(&low) {
        return Ok(Some(match group(&m, 1) {
            "double" => intent("click", &[("count", json!(2))]),
            "right" => intent("click", &[("button", json!("right"))]),
            _ => intent("click", &[]),
        }));
    }

    if let Some(m) = r.repeat.match_(&low)
        && let Some(repeat) = repeat_of(&ls, now, if group(&m, 2).is_empty() { 1.0 } else { 0.5 })?
    {
        return Ok(Some(repeat));
    }
    Ok(None)
}

/// Port of `plan_lines` (`rust/oracles/instant/instant.py:32`): `instant.plan`
/// over an Intent given as its fields.
pub fn plan_lines(
    intent: Value,
    width: i64,
    height: i64,
    pointer: Option<Vec<Value>>,
) -> Result<Vec<String>, String> {
    let f = intent
        .as_object()
        .ok_or("TypeError: Intent() argument after ** must be a mapping, not list")?;
    // `Intent(**fields)`: an unknown field is a TypeError; the rest default.
    const FIELDS: [&str; 9] = [
        "kind", "text", "keys", "dx", "dy", "button", "count", "scale", "pages",
    ];
    if let Some(k) = f.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return Err(format!(
            "TypeError: Intent.__init__() got an unexpected keyword argument {k:?}"
        ));
    }
    let get = |k: &str| f.get(k).cloned();
    let kind = get("kind")
        .ok_or("TypeError: Intent.__init__() missing 1 required positional argument: 'kind'")?;
    let text = get("text").unwrap_or_else(|| json!(""));
    let keys = get("keys").unwrap_or_else(|| json!([]));
    let dx = get("dx").unwrap_or_else(|| json!(0));
    let dy = get("dy").unwrap_or_else(|| json!(0));
    let button = get("button").unwrap_or_else(|| json!("left"));
    let count = get("count").unwrap_or_else(|| json!(1));
    let scale = get("scale").unwrap_or_else(|| json!(1.0));
    let pages = get("pages").unwrap_or_else(|| json!(0.0));
    if width <= 0 || height <= 0 {
        return Err("ValueError: no screen frame yet".to_string());
    }
    let pointer = match pointer {
        None => None,
        Some(p) => {
            if p.len() < 2 {
                return Err("TypeError: tuple index out of range".to_string());
            }
            let (x, y) = (as_f64(&p[0])?, as_f64(&p[1])?);
            if 0.0 <= x && x < width as f64 && 0.0 <= y && y < height as f64 {
                Some((x, y))
            } else {
                None
            }
        }
    };
    let (x, y) = pointer.unwrap_or(((width / 2) as f64, (height / 2) as f64));
    let n = |v: &Value| -> String {
        if v.is_i64() {
            v.to_string()
        } else {
            fmt_f64(as_f64(v).unwrap_or(f64::NAN))
        }
    };
    let k = kind.as_str().unwrap_or("");
    if k == "scroll" {
        let mut dy_out = dy.clone();
        if truthy(&pages) {
            let pages = as_f64(&pages)?;
            dy_out = json!(copysign(
                (NOTCH_PX).max(round(pages.abs() * height as f64 * PAGE_FRACTION)) as f64,
                pages,
            ) as i64);
        }
        return Ok(vec![format!(
            "scroll {} {} {} {}",
            n_x(x, width),
            n_y(y, height),
            n(&dx),
            n(&dy_out)
        )]);
    }
    if k == "repeat" {
        let s = as_f64(&scale)?;
        return Ok(vec![format!(
            "scroll {} {} {} {}",
            n_x(x, width),
            n_y(y, height),
            scaled(&dx, s)?,
            scaled(&dy, s)?
        )]);
    }
    if k == "press" {
        let keys = items(&keys).ok_or("TypeError: can only join an iterable")?;
        let parts: Vec<String> = keys
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or("TypeError: sequence item: expected str instance")
            })
            .collect::<Result<_, _>>()?;
        return Ok(vec![format!("press {}", parts.join("+"))]);
    }
    if k == "type" {
        let text = text
            .as_str()
            .ok_or("TypeError: quote() argument must be str, not int")?;
        return Ok(vec![format!("type {}", quote(text))]);
    }
    if k == "open" {
        let text = text.as_str().ok_or("TypeError: expected str")?;
        if let Some(error) = freefall_links::link_error(text.to_string())? {
            return Err(format!("ValueError: {error}"));
        }
        if len(text) > MAX_LINK_CHARS as usize {
            return Err(format!(
                "ValueError: open address exceeds {MAX_LINK_CHARS} characters"
            ));
        }
        return Ok(vec![format!("open {}", quote(text))]);
    }
    if k == "click" {
        let Some((x, y)) = pointer else {
            return Err("ValueError: Point at what to click, then hold the talk keys and say “click”: the pointer is not over the screen Freefall sees.".to_string());
        };
        if as_f64(&count)? == 2.0 {
            return Ok(vec![format!("double {} {}", n_x(x, width), n_y(y, height))]);
        }
        let right = if button.as_str() == Some("right") {
            " right"
        } else {
            ""
        };
        return Ok(vec![format!(
            "click {} {}{right}",
            n_x(x, width),
            n_y(y, height)
        )]);
    }
    Err(format!("ValueError: unknown instant command {}", repr(k)))
}

/// Port of `pointer_in_frame_flat` (`rust/oracles/instant/instant.py:41`):
/// a global point -> pixels of the frame, or None when outside it.
pub fn pointer_in_frame_flat(
    gx: Value,
    gy: Value,
    frame: Value,
    displays: Value,
) -> Result<Option<Vec<i64>>, String> {
    // The facade reads frame["meta"], ["width"] and ["height"] before the
    // function sees the frame; a missing one is an error either way.
    let frame = frame
        .as_object()
        .ok_or("TypeError: frame is not a mapping")?;
    let meta_value = frame.get("meta").ok_or("TypeError: 'meta'")?;
    let fw = as_f64(frame.get("width").ok_or("TypeError: 'width'")?)?;
    let fh = as_f64(frame.get("height").ok_or("TypeError: 'height'")?)?;
    // `isinstance(gx, (int, float))`: a string is not a number here.
    let (Some(gx), Some(gy)) = (number(&gx), number(&gy)) else {
        return Ok(None);
    };
    if !gx.is_finite() || !gy.is_finite() {
        return Ok(None);
    }
    let meta = meta_value
        .as_object()
        .ok_or("TypeError: 'NoneType' object has no attribute 'get'")?;
    let region = meta.get("region");
    let numeric: Option<[f64; 4]> = match region {
        Some(Value::Array(r)) if r.len() == 4 => {
            let nums: Vec<f64> = r.iter().filter_map(number).collect();
            if nums.len() == 4 {
                let mut v = [0.0f64; 4];
                v.copy_from_slice(&nums);
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    };
    let (ox, oy, w_pt, h_pt) = match numeric {
        Some(v) => (v[0], v[1], v[2], v[3]),
        None => {
            // `displays.get(...)`: None (or a non-dict) is an error either way.
            if !matches!(displays, Value::Object(_)) {
                return Err("TypeError: 'NoneType' object has no attribute 'get'".to_string());
            }
            // A Python dict with keys that are not strings arrives as
            // {"$dict": [[key, value], ...]}; `displays.get(display)` by equality.
            let find_display = |display: &Value| -> Option<Value> {
                match displays {
                    Value::Object(m) if m.len() == 1 && m.contains_key("$dict") => m["$dict"]
                        .as_array()?
                        .iter()
                        .find(|pair| {
                            pair.as_array().is_some_and(|p| {
                                p.len() == 2 && {
                                    let k = &p[0];
                                    (k == display)
                                        || (number(k)
                                            .zip(number(display))
                                            .is_some_and(|(x, y)| x == y))
                                }
                            })
                        })
                        .map(|pair| pair[1].clone()),
                    Value::Object(m) => display.as_str().and_then(|k| m.get(k).cloned()),
                    _ => None,
                }
            };
            let Some(d) = find_display(meta.get("display").unwrap_or(&Value::Null)).filter(truthy)
            else {
                return Ok(None);
            };
            let d = match d.as_object() {
                Some(d) => d,
                None => return Ok(None),
            };
            let (ox, oy, w, h) = match (d.get("origin"), d.get("width_pt"), d.get("height_pt")) {
                (Some(Value::Array(o)), Some(w), Some(h)) if o.len() >= 2 => {
                    (o[0].clone(), o[1].clone(), w.clone(), h.clone())
                }
                _ => return Ok(None),
            };
            let (Some(ox), Some(oy), Some(w), Some(h)) =
                (py_float(&ox), py_float(&oy), py_float(&w), py_float(&h))
            else {
                return Ok(None);
            };
            (ox, oy, w, h)
        }
    };
    if !(w_pt > 0.0 && h_pt > 0.0) {
        return Ok(None);
    }
    let (lx, ly) = (gx - ox, gy - oy);
    if !(0.0 <= lx && lx < w_pt && 0.0 <= ly && ly < h_pt) {
        return Ok(None);
    }
    Ok(Some(vec![(lx * fw / w_pt) as i64, (ly * fh / h_pt) as i64]))
}

// ---- the module's helpers -----------------------------------------------------

struct Res {
    exe_end: PyRe,
    polite: PyRe,
    please_suffix: PyRe,
    open_any: PyRe,
    verb_split: PyRe,
    tasky: PyRe,
    article: PyRe,
    open_name: PyRe,
    shortcut: PyRe,
    the_my: PyRe,
    app_suffix: PyRe,
    folder_suffix: PyRe,
    scroll: PyRe,
    page_scroll: PyRe,
    page_key: PyRe,
    another_page: PyRe,
    tab: PyRe,
    zoom: PyRe,
    the_prefix: PyRe,
    key_suffix: PyRe,
    click: PyRe,
    repeat: PyRe,
    browser_family: PyRe,
}

static RES: OnceLock<Res> = OnceLock::new();

fn build() -> Res {
    let plain = PyRe::plain;
    let ci = |p: &str| PyRe::new(p, i());
    Res {
        exe_end: plain(r"\.exe$"),
        polite: ci(POLITE),
        please_suffix: ci(PLEASE_SUFFIX),
        open_any: ci(r"open\s+(.+)"),
        verb_split: PyRe::new(r"^([^\s]+)(?:\s+(.*))?$", is()),
        tasky: ci(TASKY),
        article: ci(ARTICLE),
        open_name: plain(OPEN_NAME),
        shortcut: ci(SHORTCUT),
        the_my: ci(r"^(the|my)\s+"),
        app_suffix: ci(r"\s(app|application)$"),
        folder_suffix: ci(r"\sfolder$"),
        scroll: ci(SCROLL),
        page_scroll: ci(PAGE_SCROLL),
        page_key: ci(PAGE_KEY),
        another_page: ci(ANOTHER_PAGE),
        tab: ci(TAB),
        zoom: ci(ZOOM),
        the_prefix: ci(r"^(the\s+)"),
        key_suffix: ci(r"\s(key|keys)$"),
        click: ci(CLICK),
        repeat: ci(REPEAT),
        browser_family: plain(BROWSER_FAMILY),
    }
}

const BROWSER_ONLY: [&str; 5] = ["find", "back", "forward", "reload", "new_tab"];

/// `_shortcut_keys`: the chord for a shortcut phrase on a platform.
fn shortcut_keys(name: &str, platform: Option<String>) -> Result<Vec<String>, String> {
    let mac = resolve_platform(platform)? == "macos";
    let cmd = if mac { "cmd" } else { "control" };
    Ok(match name {
        "back" if mac => vec!["cmd", "["],
        "back" => vec!["alt", "left"],
        "forward" if mac => vec!["cmd", "]"],
        "forward" => vec!["alt", "right"],
        "find" => vec![cmd, "f"],
        "reload" => vec![cmd, "r"],
        "new_tab" => vec![cmd, "t"],
        "undo" => vec![cmd, "z"],
        _ => vec![],
    }
    .into_iter()
    .map(str::to_string)
    .collect())
}

/// `_quoted`: the text inside a matching pair of quotes, outer whitespace removed.
fn quoted(s: &str) -> Option<String> {
    let s = strip(s);
    let v: Vec<char> = s.chars().collect();
    if v.len() < 2 {
        return None;
    }
    let (a, b) = (v[0], v[v.len() - 1]);
    if a == b && matches!(a, '"' | '\'' | '“') || a == '“' && b == '”' {
        return Some(v[1..v.len() - 1].iter().collect());
    }
    None
}

/// `m.lastgroup`: the one alternative of `_SHORTCUT` that matched, by name.
/// The groups are plain and in `SHORTCUT_NAMES`' order (pycompat translates no
/// named groups).
fn lastgroup(m: &fancy_regex::Captures<'_, str>) -> Option<String> {
    (1..=SHORTCUT_NAMES.len())
        .find(|i| m.get(*i).is_some())
        .map(|i| SHORTCUT_NAMES[i - 1].to_string())
}

/// The repeat Intent when the last scroll ran within the window and moved.
fn repeat_of(
    ls: &Option<(Value, Value, Value)>,
    now: Option<f64>,
    scale: f64,
) -> Result<Option<Value>, String> {
    let (Some((t, dx, dy)), Some(now)) = (ls, now) else {
        return Ok(None);
    };
    let t = t
        .as_f64()
        .ok_or("TypeError: unsupported operand type(s) for -: 'float' and 'str'")?;
    let dt = now - t;
    if (0.0..=REPEAT_WINDOW_S).contains(&dt) && (truthy(dx) || truthy(dy)) {
        return Ok(Some(intent(
            "repeat",
            &[
                ("dx", dx.clone()),
                ("dy", dy.clone()),
                ("scale", json!(scale)),
            ],
        )));
    }
    Ok(None)
}

/// `_scaled`: `v` times `k`, at least one 40 px line, same direction.
fn scaled(v: &Value, k: f64) -> Result<String, String> {
    let v = as_f64(v)?;
    if v == 0.0 {
        return Ok("0".to_string());
    }
    let r = 40f64.max(round(v.abs() * k) as f64);
    Ok(format!("{}", copysign(r, v) as i64))
}

/// A JSON number (a bool is an int in Python) or a numeric string, as f64.
fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// Python `float()` over a JSON value (None where Python would raise).
fn py_float(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => text::float(s),
        _ => None,
    }
}

fn as_f64(v: &Value) -> Result<f64, String> {
    number(v).ok_or_else(|| "TypeError: a number is required".to_string())
}

fn as_obj(v: &Value) -> Result<&Map<String, Value>, String> {
    v.as_object()
        .ok_or_else(|| "TypeError: value is not a mapping".to_string())
}

fn field(o: &Map<String, Value>, key: &str) -> Result<Value, String> {
    o.get(key)
        .cloned()
        .ok_or_else(|| format!("TypeError: '{key}'"))
}

/// Python truthiness.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::Bool(true) => true,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        // A tuple arrives as {"$tuple": [...]}; it is truthy when it has items.
        Value::Object(o) if o.len() == 1 && o.contains_key("$tuple") => {
            o["$tuple"].as_array().is_some_and(|a| !a.is_empty())
        }
        Value::Object(o) => !o.is_empty(),
    }
}

/// The items of a Python sequence: a list is a JSON array, a tuple arrives as
/// `{"$tuple": [...]}`.
fn items(v: &Value) -> Option<&Vec<Value>> {
    match v {
        Value::Array(a) => Some(a),
        Value::Object(m) if m.len() == 1 && m.contains_key("$tuple") => m["$tuple"].as_array(),
        _ => None,
    }
}

/// Python `str.rstrip(chars)`.
fn rstrip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_end_matches(|c| chars.contains(c))
}

/// Python `str.lstrip("¡¿")`.
fn trim_start(s: &str) -> &str {
    s.trim_start_matches(['¡', '¿'])
}

fn copysign(x: f64, sign: f64) -> f64 {
    x.abs() * if sign.is_sign_negative() { -1.0 } else { 1.0 }
}

/// `f"{x}"` where x came from a pointer (int) or `width // 2` (int).
fn n_x(x: f64, _width: i64) -> String {
    if x.fract() == 0.0 && x.abs() < i64::MAX as f64 {
        format!("{}", x as i64)
    } else {
        fmt_f64(x)
    }
}

fn n_y(y: f64, _height: i64) -> String {
    if y.fract() == 0.0 && y.abs() < i64::MAX as f64 {
        format!("{}", y as i64)
    } else {
        fmt_f64(y)
    }
}

/// Python `str(float)`: shortest repr that round-trips, `.0` kept.
fn fmt_f64(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let s = format!("{x}");
    if s.contains(['.', 'e', 'E']) {
        s
    } else {
        format!("{s}.0")
    }
}

/// `Intent(kind, **fields)` as its fields, in the dataclass's order.
fn intent(kind: &str, fields: &[(&str, Value)]) -> Value {
    let mut m = Map::new();
    m.insert("kind".into(), json!(kind));
    let mut text = String::new();
    let mut keys: Vec<String> = Vec::new();
    let mut dx = json!(0);
    let mut dy = json!(0);
    let mut button = "left".to_string();
    let mut count = json!(1);
    let mut scale = json!(1.0);
    let mut pages = json!(0.0);
    for (k, v) in fields {
        match *k {
            "text" => text = v.as_str().unwrap_or("").to_string(),
            "keys" => {
                keys = v
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|s| s.as_str().unwrap_or("").to_string())
                    .collect()
            }
            "dx" => dx = v.clone(),
            "dy" => dy = v.clone(),
            "button" => button = v.as_str().unwrap_or("left").to_string(),
            "count" => count = v.clone(),
            "scale" => scale = v.clone(),
            "pages" => pages = v.clone(),
            _ => {}
        }
    }
    m.insert("text".into(), json!(text));
    // `Intent.keys` is a tuple; the bridge carries a tuple as {"$tuple": [...]}.
    m.insert("keys".into(), json!({ "$tuple": keys }));
    m.insert("dx".into(), dx);
    m.insert("dy".into(), dy);
    m.insert("button".into(), json!(button));
    m.insert("count".into(), count);
    m.insert("scale".into(), scale);
    m.insert("pages".into(), pages);
    Value::Object(m)
}
