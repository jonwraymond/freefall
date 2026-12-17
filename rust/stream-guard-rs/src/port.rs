//! The Rust port of `rust/oracles/stream_guard/` (`freefall.brain.stream_guard`):
//! run each streamed line once. The guard's state is a JSON object (see the
//! oracle module), so `feed` is a pure function of (state, chunk).
//!
//! Offsets are Python `str` offsets, code points, so every text is held as
//! `Vec<char>` and sliced like Python slices.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

/// `stream_guard.MAX_PENDING`: chunks waiting for a gap; beyond this the
/// stream is broken.
pub const MAX_PENDING: usize = 256;
const DIFFERENT: &str = "the same part of the reply arrived with different text";
const STARTED_OVER: &str = "the model started its reply over with different lines";

type Chars = Vec<char>;

/// Port of `initial` (`rust/oracles/stream_guard/guard.py:31`).
pub fn initial() -> Result<Value, String> {
    Ok(json!({
        "text": "", "attempt": 0, "got": "", "pending": [],
        "repeats": 0, "reordered": 0, "restarts": 0, "diverged": null,
    }))
}

/// Port of `feed` (`rust/oracles/stream_guard/guard.py:69`).
pub fn feed(state: Value, chunk: Value) -> Result<Value, String> {
    let mut g = Guard::restore(&state)?;
    let chunk = Chunk::parse(chunk)?;
    let emit = g.feed(chunk)?;
    let mut out = g.save();
    out.insert("emit".to_string(), Value::String(emit));
    Ok(Value::Object(out))
}

/// Port of `missing` (`rust/oracles/stream_guard/guard.py:87`).
pub fn missing(state: Value) -> Result<i64, String> {
    Ok(Guard::restore(&state)?.pending.len() as i64)
}

/// Port of `max_pending` (`rust/oracles/stream_guard/guard.py:92`).
pub fn max_pending() -> Result<i64, String> {
    Ok(MAX_PENDING as i64)
}

// ---- the guard, as it reads in Python --------------------------------------

struct Guard {
    text: Chars, // what was passed on: the reply as the parser sees it
    attempt: i64,
    got: Chars,                 // this attempt's text, contiguous from offset 0
    pending: Vec<(i64, Chars)>, // offset -> text, ahead of a gap, in arrival order
    repeats: i64,               // chunks dropped as already seen
    reordered: i64,             // chunks that waited for an earlier one
    restarts: i64,              // attempts after the first
    diverged: Option<String>,   // why the stream cannot be trusted
}

/// A chunk's number that is not one: Python only fails on it when compared.
enum Num {
    Int(i64),
    Bad,
}

impl Num {
    fn parse(v: &Value) -> Num {
        match v {
            Value::Number(n) => match n.as_i64() {
                Some(i) => Num::Int(i),
                None => Num::Bad,
            },
            Value::Bool(b) => Num::Int(i64::from(*b)),
            Value::String(_) => Num::Bad,
            _ => Num::Bad,
        }
    }
    fn get(&self) -> Result<i64, String> {
        match self {
            Num::Int(i) => Ok(*i),
            Num::Bad => Err("TypeError: '<' not supported between instances".to_string()),
        }
    }
}

enum Chunk {
    Plain(Chars),
    Delta { s: Chars, o: Num, attempt: Num },
}

impl Chunk {
    fn parse(v: Value) -> Result<Chunk, String> {
        match v {
            Value::String(s) => Ok(Chunk::Plain(s.chars().collect())),
            Value::Object(m) => Ok(Chunk::Delta {
                s: text_of(field(&m, "text")?)?,
                o: Num::parse(field(&m, "offset")?),
                attempt: Num::parse(field(&m, "attempt")?),
            }),
            _ => Err("TypeError: can only concatenate str (not \"NoneType\") to str".to_string()),
        }
    }
}

fn field<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    m.get(key).ok_or_else(|| format!("KeyError: '{key}'"))
}

/// `str(v)` where `Delta.__new__` applies it to the text.
fn text_of(v: &Value) -> Result<Chars, String> {
    Ok(match v {
        Value::String(s) => s.chars().collect(),
        Value::Number(n) => n.to_string().chars().collect(),
        Value::Bool(b) => if *b { "True" } else { "False" }.chars().collect(),
        Value::Null => "None".chars().collect(),
        _ => return Err("TypeError: str() argument must be a str".to_string()),
    })
}

/// Python's `str` field of the state (any failure is a TypeError later).
fn str_field(m: &Map<String, Value>, key: &str) -> Result<Chars, String> {
    match field(m, key)? {
        Value::String(s) => Ok(s.chars().collect()),
        _ => Err(format!("TypeError: '{key}' is not a str")),
    }
}

fn int_field(m: &Map<String, Value>, key: &str) -> Result<i64, String> {
    Num::parse(field(m, key)?).get()
}

impl Guard {
    fn restore(state: &Value) -> Result<Guard, String> {
        let m = state
            .as_object()
            .ok_or_else(|| "TypeError: state is not subscriptable".to_string())?;
        let pending = match field(m, "pending")? {
            Value::Array(pairs) => pairs
                .iter()
                .map(|p| -> Result<(i64, Chars), String> {
                    // `int(o)` for each `[offset, text]` pair
                    let pair = p.as_array().ok_or_else(|| {
                        "TypeError: cannot unpack non-iterable object".to_string()
                    })?;
                    let o = pair
                        .first()
                        .map(Num::parse)
                        .unwrap_or(Num::Bad)
                        .get()
                        .map_err(|_| {
                            "TypeError: int() argument must be a string or a number".to_string()
                        })?;
                    let s = match pair.get(1) {
                        Some(v) => text_of(v)?,
                        None => {
                            return Err(
                                "ValueError: not enough values to unpack (expected 2, got 1)"
                                    .to_string(),
                            );
                        }
                    };
                    Ok((o, s))
                })
                .collect::<Result<Vec<_>, String>>()?,
            _ => return Err("TypeError: 'pending' is not iterable".to_string()),
        };
        let diverged = match field(m, "diverged")? {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            _ => return Err("TypeError: 'diverged'".to_string()),
        };
        Ok(Guard {
            text: str_field(m, "text")?,
            attempt: int_field(m, "attempt")?,
            got: str_field(m, "got")?,
            pending,
            repeats: int_field(m, "repeats")?,
            reordered: int_field(m, "reordered")?,
            restarts: int_field(m, "restarts")?,
            diverged,
        })
    }

    fn save(&self) -> Map<String, Value> {
        let text: String = self.text.iter().collect();
        let got: String = self.got.iter().collect();
        let pending: Vec<Value> = self
            .pending
            .iter()
            .map(|(o, s)| json!([o, s.iter().collect::<String>()]))
            .collect();
        let mut m = Map::new();
        m.insert("text".into(), json!(text));
        m.insert("attempt".into(), json!(self.attempt));
        m.insert("got".into(), json!(got));
        m.insert("pending".into(), Value::Array(pending));
        m.insert("repeats".into(), json!(self.repeats));
        m.insert("reordered".into(), json!(self.reordered));
        m.insert("restarts".into(), json!(self.restarts));
        m.insert(
            "diverged".into(),
            match &self.diverged {
                Some(s) => json!(s),
                None => Value::Null,
            },
        );
        m
    }

    /// `StreamGuard.feed`: the new text to pass on ("" when the chunk adds
    /// nothing yet).
    fn feed(&mut self, chunk: Chunk) -> Result<String, String> {
        if self.diverged.is_some() {
            return Ok(String::new());
        }
        let (s, o, attempt) = match chunk {
            // A plain str carries no position: passes through unchanged.
            Chunk::Plain(s) => {
                self.got.extend(s);
                return Ok(self.emit());
            }
            Chunk::Delta { s, o, attempt } => (s, o, attempt),
        };
        let attempt = attempt.get()?;
        if attempt < self.attempt {
            self.repeats += 1; // a late chunk from an attempt that was replaced
            return Ok(String::new());
        }
        if attempt > self.attempt {
            self.attempt = attempt;
            self.restarts += 1;
            self.got.clear();
            self.pending.clear();
        }
        let o = o.get()?;
        if o < 0 {
            return Ok(self.stop("a chunk with a negative offset"));
        }
        let end = o + s.len() as i64;
        let have = self.got.len() as i64;
        if end <= have {
            if pyslice(&self.got, o, end) != s.as_slice() {
                return Ok(self.stop(DIFFERENT));
            }
            self.repeats += 1;
            return Ok(String::new());
        }
        if o > have {
            // `self._pending.get(o, s) != s`
            if self.pending.iter().any(|(k, v)| *k == o && v[..] != s[..]) {
                return Ok(self.stop(DIFFERENT));
            }
            if self.pending.iter().any(|(k, _)| *k == o) {
                self.repeats += 1;
                return Ok(String::new());
            }
            if self.pending.len() >= MAX_PENDING {
                return Ok(self.stop("too many chunks out of order"));
            }
            self.pending.push((o, s));
            self.reordered += 1;
            return Ok(String::new());
        }
        if pyslice(&self.got, o, have) != &s[..(have - o) as usize] {
            return Ok(self.stop(DIFFERENT));
        }
        self.got.extend_from_slice(&s[(have - o) as usize..]);
        self.drain();
        Ok(self.emit())
    }

    /// `_drain`: take the pending chunks that now follow the text, in order.
    fn drain(&mut self) {
        while !self.pending.is_empty() {
            let have = self.got.len() as i64;
            let mut ready: Vec<i64> = self
                .pending
                .iter()
                .filter(|(o, _)| *o <= have)
                .map(|(o, _)| *o)
                .collect();
            if ready.is_empty() {
                return;
            }
            ready.sort_unstable();
            for o in ready {
                let Some(i) = self.pending.iter().position(|(k, _)| *k == o) else {
                    return;
                };
                let (_, s) = self.pending.remove(i);
                let have = self.got.len() as i64;
                if o + s.len() as i64 <= have {
                    if pyslice(&self.got, o, o + s.len() as i64) != s.as_slice() {
                        self.stop(DIFFERENT);
                        return;
                    }
                    continue;
                }
                if pyslice(&self.got, o, have) != &s[..(have - o) as usize] {
                    self.stop(DIFFERENT);
                    return;
                }
                self.got.extend_from_slice(&s[(have - o) as usize..]);
            }
        }
    }

    /// `_emit`: the part of this attempt beyond what already ran, once this
    /// attempt agrees with everything that ran.
    fn emit(&mut self) -> String {
        if self.diverged.is_some() {
            return String::new();
        }
        let n = self.text.len();
        if self.got.len() <= n {
            if self.text[..self.got.len()] != self.got[..] {
                return self.stop(STARTED_OVER);
            }
            return String::new();
        }
        if self.got[..n] != self.text[..] {
            return self.stop(STARTED_OVER);
        }
        let new: String = self.got[n..].iter().collect();
        self.text = self.got.clone();
        new
    }

    fn stop(&mut self, why: &str) -> String {
        self.diverged = Some(why.to_string());
        self.pending.clear();
        String::new()
    }
}

/// `s[a:b]` over code points, with Python's negative indices and clamping.
fn pyslice(s: &[char], a: i64, b: i64) -> &[char] {
    let n = s.len() as i64;
    let at = |i: i64| i.clamp(-n, n) + if i < 0 { n } else { 0 };
    let (a, b) = (at(a), at(b));
    if a >= b {
        &[]
    } else {
        &s[a as usize..b as usize]
    }
}
