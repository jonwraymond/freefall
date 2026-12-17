# PORT_MAP — freefall's Python brain in Rust

Upstream `walidboulanouar/freefall` at `301ada2acee930cbfc0c39f4c65ed1cbb7081da7`
(2026-12-17). Fork `jonwraymond/freefall`, branch `rust/brain-port`. Every unit
below was ported with `rust-anything` (`analyze` → `bridge` → `record` → port →
`diff` → `gate`); nothing here duplicates the Rust upstream already writes
(`clients/brain/gate`, `clients/brain/lines`, `clients/brain/pycompat` — the
ports are built *on* `freefall_pycompat`).

## How a unit is recorded

`rust-anything analyze` works on a directory, so each unit is an oracle
directory under `rust/oracles/<name>/` holding **the module itself, verbatim**
(the only edits are relative imports made absolute, or one import pointed at a
copy of a tiny dependency class), plus a small **data-only surface** where the
source is a class, reads the environment or reads the clock:
state in, state out. `rust/oracles/test_rust_oracles.py` asserts every copy
against `src/freefall/` byte for byte, and that each data-only function agrees
with the live one. Upstream test flows are recorded through pytest hooks under
`rust/oracles/tools/` that replay every live call through the oracle and assert
the results agree. Generators live in `rust/oracles/tools/` too (the analyzer
counts any `def` in a unit's directory as an export).

Python's own tables are generated, never approximated: TLDs, the `str`
predicates, full case folding, the Mn category (`rust/oracles/tools/*gen*.py`).

## Ported — gate 13/13 each

| Crate | Source | Recorded cases (diff) | Gate size | Pushed |
|---|---|---|---|---|
| `rust/links-rs` | `open_links.py`, `tlds.py`, `instant.instant_link` | 3,541 (3541/3541) | 2.0x | `61d3981` |
| `rust/redact-rs` | `redact.py` — scrubbing credentials before text is shown or logged | 25,712 (25712/25712) | 1.1x | `cc5986b`, oracle `3f299a3` |
| `rust/stream-guard-rs` | `brain/stream_guard.py` — each streamed line runs once | 4,169 (4169/4169) | 1.6x | `e8fb394` |
| `rust/decide-local-rs` | `decide/local.py` — the offline heuristic decider (`--decider local`) | 22,957 (22957/22957) | 1.2x | `1fb8647` |

Shared crates the ports stand on:

- `rust/pyurl` — `urllib.parse.urlsplit`/`unquote` and `ipaddress.ip_address`
  as Python 3.12 has them (parity 230/92/107 cases from Python's own outputs).
- `rust/pytext` — `str.isdigit/isalpha/isalnum/isupper/islower`, `str.casefold`,
  `unicodedata.normalize` (NFC/NFD/NFKC) and `category == "Mn"`, exact over
  every code point against Python (5 parity tests). Rust's `char` methods read
  other properties under a newer Unicode; the crates that promised them
  (`unicode-general-category`, `caseless`, current `unicode-normalization`)
  fold U+1C89, U+A7CB, U+10D50… the Unicode 16 way.

Data-only surfaces (the API change `analyze` names for a class):

- `StreamGuard` → `feed(state, chunk) -> state + emit`, `missing(state)`;
  the state is a JSON object, offsets are code points.
- `LocalDecider.decide` → `decide_flat(questions, text)`, `latency_ms` left out.
- `redact()` / `error_text()` read `configured_secrets()` and `proxy_passwords()`
  from the environment → `redact_with(text, values)`,
  `redact_provider_text_with`, `error_text_flat(name, detail, host, limit)`.

## Not sensible to port — and why

| Source | Why |
|---|---|
| `capture/gate.py` | Pillow-bound: `Image` objects cannot cross the JSON bridge and resize/JPEG results differ per library by nature. Only `fit_size` (banker's `round`, 3 lines) and the 2-line keep/changed decision are pure. |
| `capture/ring.py` | asyncio/threading glue around a `deque` (`call_soon_threadsafe`, `asyncio.timeout_at`); the Rust shape is a different concurrency primitive and a stateful object on a clock cannot be recorded through calls. Only `shows_after` (4 lines) is pure. |
| `capture/backends.py`, `capturer.py`, `displays*.py` | ScreenCaptureKit/mss/DDA capture, display enumeration: OS APIs. |
| `act/` (`ax.py`, `quartz.py`, `windows.py`, `executor.py`, `events.py`, `focus.py`, `interrupt*.py`, `mapping.py`, `backend.py`) | macOS (AX, Quartz) and Windows input injection and accessibility — the Rust `clients/brain/linux` and `clients/windows` are upstream's lane. `act/keys.py` and `platforms.py` are pure and belong with `instant.py` below. |
| `audio/` | microphone capture (`sounddevice`) and WAV decoding — device I/O. |
| `providers/` | async HTTP adapters to OpenAI, Anthropic, Gemini, OpenRouter, Ollama, Codex… — I/O; the parsing they do is small and transport-shaped. |
| `server/`, `mcp/`, `live/` | WebSocket brain server, MCP server, realtime sessions — async network I/O (59 async exports in `mcp/` alone; `analyze` marks all three blocked). |
| `brain/loop.py` (≈2,700 lines) | the async run loop over providers, tasks, gate and executor — 187 async sites; the pieces with logic that *can* be recorded (`stream_guard`, `prompt`, the gate) are ported or listed below. |
| `point/` | the optional Dexter-1 pointer lane: image encoding and HTTP to a model server. |
| `catalog.py` | HTTP model-list fetch plus a file cache (`network (cache write failed)` in the README). |
| `clock.py` | JSONL timing logs on disk (`runs/`), `replay`/`bench` reporting. |
| `app_notes.py` | `~/.freefall/app-notes.json` read/write; its validation (10 apps × 5 notes, per-app matching) is pure and could be a data-only unit later. |
| `app/` (Swift), `clients/windows`, `clients/linux` | already native upstream. |

## Sensible, not yet ported (in the order worth doing them)

1. **`instant.py` (366 code lines) with `commands.py` (581), `act/keys.py`
   `parse_combo`, `platforms.py`** — the no-model command grammar ("scroll
   down", "next tab", "zoom in", "press cmd+t") and the command parser the
   planner's lines go through. All pure (0 I/O imports); upstream's
   `clients/brain/lines` parses planner lines in Rust already, so `commands.py`
   should be checked against it first. `instant_link`/`link_error` are ported.
2. **`brain/prompt.py` (310)** — the system prompt assembly (pure string work,
   0 I/O imports).
3. **`safety/egress.py` (120)** — the loopback-only Whisper server checks
   (pure URL validation; stands on `freefall_pyurl`).
4. **`tasks/routines.py` (≈300)** — the task list state machine.
5. **`decide/base.py`** question builders (`Question` dataclass constructors) and
   the remaining `decide/` pure helpers; the remote deciders are HTTP.
6. **`safety/`** rules beyond the gate upstream ports (confirm-before-send
   predicates that are pure).
7. `app_notes.py`'s validation and `catalog.py`'s list parsing as data-only
   units, if the brain's Rust consumers want them.

## Corrections the replays forced (for whoever continues)

- `freefall_pycompat::text::suffix(s, n)` is `s[n:]`, not the last *n* code
  points.
- pycompat's translator refuses `\S`; write `[^\s]`, which it expands to
  Python's exact `\s` class.
- CPython 3.12's `sum()` over floats is Neumaier-compensated; a naive sum moves
  results by an ulp.
- `x or default` gives the default for `0` and `""`, not only `None`.
- A verbatim copy's `isinstance(obj, Class)` is against the copy's class: rebuild
  live objects from their fields before feeding a copied module.
