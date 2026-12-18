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

A port that another port needs is a **plain library crate**: two rust-anything
crates both define a `_native` PyO3 module, so linking one into the other
duplicates `PyInit__native`. The links port therefore lives in
`rust/freefall-links` (no PyO3) and `rust/links-rs/src/port.rs` is a 5-line
re-export; `links-rs` still replays its recorded cases through it, and
`instant-rs` depends on the library. Its gate's size line measures the re-export;
the port itself is 192 lines of Rust for 150 of Python.

The same move was made three more times as ports began to need each other:
`freefall-risk` (the decider's readings, `normalize`, `risky`, `risk_level`),
`freefall-redact` (`redact.py`'s scrubbing rules) and `freefall-fastpath` (the
gate's fast path) are plain libraries that `decide-local-rs`, `redact-rs` and
`fastpath-rs` re-export, and that `routines-rs` depends on directly.

Python's own tables are generated, never approximated: TLDs, the `str`
predicates, full case folding, the Mn category (`rust/oracles/tools/*gen*.py`).

## Ported — gate 13/13 each

| Crate | Source | Recorded cases (diff) | Gate size | Pushed |
|---|---|---|---|---|
| `rust/links-rs` (port in `rust/freefall-links`) | `open_links.py`, `tlds.py` — what "open Safari" may open | 3,334 (3334/3334) | 0.0x on the re-export; port 1.3x | `61d3981`; library + verbatim oracle `1ad8464` |
| `rust/redact-rs` (port in `rust/freefall-redact`) | `redact.py` — scrubbing credentials before text is shown or logged | 25,712 (25712/25712) | 0.2x on the re-export; the 390-line port is the plain library `rust/freefall-redact` (`09f348b`) | `cc5986b`, oracle `3f299a3`, library `09f348b` |
| `rust/stream-guard-rs` | `brain/stream_guard.py` — each streamed line runs once | 4,169 (4169/4169) | 1.6x | `e8fb394` |
| `rust/decide-local-rs` | `decide/local.py` — the offline heuristic decider (`--decider local`) | 22,957 (22957/22957) | 1.2x (the gate now measures the 169-line re-export; the 150-line text machinery lives in `rust/freefall-risk`, a plain library) | `1fb8647` |
| `rust/instant-rs` | `instant.py` — the commands that need no model ("scroll down", "next tab", "zoom in", "press cmd+t", "open Safari", "again"), their command lines on a frame and the pointer-in-frame test; `platforms.resolve_platform` | 6,045 (6045/6045) | 1.9x | `1ad8464`; its generated table was made rustfmt-stable in `ec6fbe1` (the gate was red on `fmt` at `1ad8464`) |
| `rust/egress-rs` | `safety/egress.py` — which providers and deciders a caller may pick: what stays on this computer (`is_local`, `stt_is_local`), `keep_local` / `keep_unnamed_local`, the allow-list `check`; plus `config.split_spec`, `config._is_loopback`, `config.check_base_url` | 3,025 (3025/3025) | 1.6x | `fc3a13e` |
| `rust/prompt-rs` | `brain/prompt.py` — the planner prompt assembled per OS, client and mode (`system_prompt`: the app client's `open` lines, the overlay and element sections, the pointer lane, the language hint) and the per-turn context (`build_context`: task, transcript, notes, the user's app notes, the screenshot line in pixels or on the 0-1000 grid, cursor, elements, held modifiers, confirmed commands, feedback, hints, the mode line) plus `plain_note`; the speech-to-text language table it reads | 3,133 (3133/3133) | 0.8x | `c330576` |
| `rust/catalog-rs` | `catalog.py`'s parsing — `parse` over OpenRouter and Vercel answers (which models drive Freefall: text output, image input, tools, context), `Catalog.filtered`, `Model.drives_freefall`, `_valid_cached_model`, `to_json` with its date line | 1,795 (1795/1795) | 1.9x | `0e4a92a` |
| `rust/questions-rs` | `decide/base.py`'s five standard questions (`addressed_to_agent`, `target`, `step_done`, `risk`, `needs_replan`) — the wording every backend sees, in one place | 67 (67/67) | 0.6x | `06ed2be` |
| `rust/app-notes-rs` | `app_notes.py`'s validation — `app_key` (how app names compare), `shown_name_hint`, and the `_check_app` / `_check_line` checks before a write; the rest of the module is locked file I/O | 514 (514/514) | 0.4x | `b4a79c3` |
| `rust/fastpath-rs` | the safety gate's fast path — `fast_name_ok` (a field name the fast path understands and that names nothing sensitive: digits, one letter, an unknown script, Latin mixed with Cyrillic, a risk word or a sensitive stem in any reading all fail closed), `SENSITIVE_FIELD`, `SafetyGate.fast_field`, and the `commands.py` element helpers it stands on (`element_name`, `element_names`, `element_dialog`); on `freefall-risk` | 4,687 (4687/4687) | 0.0x on the re-export; the 257-line port is the plain library `rust/freefall-fastpath` (`573c62e`) | `c959d10`, library `573c62e` |
| `rust/routines-rs` | `tasks/routines.py` — portable steps from an acknowledged task: the checks a recorded task passes before it is saved (`_public_line`, `_search_field`, `_word`, `_valid_goal`), the `Step` and `Routine` readers (`MAX_STEPS = 40`) and the `Recording` state machine (`new`, `acknowledge`, `candidate`); `Step.resolve` stays in Python (it rebuilds a command line through upstream's `lines` crate); on `freefall-risk`, `freefall-fastpath` and `freefall-redact` | 1,189 (1189/1189) | 2.1x | `3607c52`, tables `ec6fbe1` |

`commands.py` (581 lines) and `act/keys.py`'s `parse_combo` are **not
duplicated**: upstream's `clients/brain/lines` already has `commands.rs` and
`keys.rs` (`parse_combo(combo, windows_keys)`, `quote`), and `instant-rs` uses
them by path (`freefall-lines`), with the grammar's regexes and constants
generated from the module (`rust/oracles/tools/instant_gen_patterns.py`).

Shared crates the ports stand on:

- `rust/pyurl` — `urllib.parse.urlsplit`/`unquote` and `ipaddress.ip_address`
  as Python 3.12 has them, plus the loopback facts `config._is_loopback` reads
  (`ipv4_is_loopback`, `ipv6_loopback_and_mapped`); parity 230/92/128 cases from
  Python's own outputs (4 parity tests).
- `rust/pytext` — `str.isdigit/isalpha/isalnum/isupper/islower`, `str.casefold`,
  `unicodedata.normalize` (NFC/NFD/NFKC), `category == "Mn"`,
  `str.isprintable`, `str.printable()` and `int()` over Unicode decimal digits,
  exact over every code point against Python (7 parity tests). Rust's `char` methods read
  other properties under a newer Unicode; the crates that promised them
  (`unicode-general-category`, `caseless`, current `unicode-normalization`)
  fold U+1C89, U+A7CB, U+10D50… the Unicode 16 way.
- `rust/freefall-risk`, `rust/freefall-redact`, `rust/freefall-fastpath` —
  plain libraries with no PyO3 module (see above): the decider's text
  machinery and risk words, `redact.py`'s scrubbing rules, and the gate's
  fast path. Each keeps its recorded cases in the rust-anything crate that
  re-exports it (`decide-local-rs` 22957/22957, `redact-rs` 25712/25712,
  `fastpath-rs` 4687/4687), and `routines-rs` depends on all three.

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

1. **`safety/`** rules beyond the gate upstream ports and beyond the fast path
   (`safety/gate.py` is 2,118 lines; `fastpath-rs` carries its fast path):
   the confirm-before-send rules and the rest. Each needs the risk-word
   machinery, which is now in place as plain libraries (`freefall-risk`,
   `freefall-fastpath`, `freefall-redact`), so they can be recorded the way
   `routines-rs` was.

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
- pycompat's translator refuses named groups (`(?P<name>…)`): generate plain
  groups in the same order and map the matched group's index to the name
  (`m.lastgroup` in `instant-rs`).
- A Rust `Err` message starts with `Type: ` — the binding splits at `": "` to
  choose the exception class, so an unprefixed message becomes a `ValueError`
  and fails the type match. The bridge can raise only built-in classes: a custom
  exception is surfaced by its built-in base with the same message
  (`InstantError`, a `ValueError`, leaves `plan_lines` as `ValueError`).
- Python tuples cross the bridge as `{"$tuple": [...]}` both ways: unwrap on
  input (`Intent.keys` in `plan_lines`), emit on output (`match_flat`); dicts
  with non-string keys arrive as `{"$dict": [[key, value], …]}`.
- Mirror the facade's read order: `pointer_in_frame_flat` reads
  `frame["meta"]`, `["width"]`, `["height"]` before the function's own
  `isinstance` checks on the point, so a missing key raises first.
- `f"{dy}"` prints `360.0` for a float and `360` for an int: print the Intent's
  own value unless the port computed it (the pages → notch case).
- The driver compares nested objects in key order: a table the state echoes
  back (`Config().base_urls`) is generated in Python's own insertion order,
  never sorted.
- Python 3.12's `IPv6Address.is_loopback` answers through `ipv4_mapped`
  (`::ffff:127.0.0.1` is loopback); the parity fixture caught the assumption
  that only `::1` is.
- A `Config` read is data only when every environment read is passed in:
  `base_url` reads `FREEFALL_<VENDOR>_BASE_URL` *and*
  `FREEFALL_ALLOW_CLEARTEXT_BASE_URL`; upstream's tests set the first, so the
  state's `base_urls` is the effective table (`_effective_base_urls`).
- `Config.base_url` runs `check_base_url` first: a URL with credentials, a bad
  port or cleartext to another host raises there, and `_loopback_server` turns
  that into "not local" — the port must raise from the same place.
- A module reads the brain's own OS two ways — through the name it bound at
  import and through `resolve_platform(None)` — and the two disagree the moment
  anything patches one of them. A data-only surface passes that OS to both, and
  the oracle test says so: the first facade patched one read, and every
  Windows-brain context came out in `pt`.
- An unknown own OS fails differently per path, before the language hint runs:
  the planner prompt resolves the name again (`ValueError`), the Guide prompt
  looks it up in `PLATFORM_NAMES` (`KeyError`). Port the order, not the intent.
- `_NOTE_MARKERS`'s `^[#>\s]+` anchors at the start of the note only (no
  `re.M`): a heading mid-note is the user's own words. The marker loop is a
  fixed point — strip, re-split, until stable.
- `parse` catches `TypeError` and `ValueError` per entry and nothing else: a
  wrong-shaped architecture (`AttributeError`), an unknown vendor (`KeyError`)
  and an infinite context length (`OverflowError`) all propagate. Port the
  `except` list, not the intent.
- `CatalogError` is a `RuntimeError`; the flat surface raises the base class with
  the same message (the bridge raises built-ins), and the driver matches the
  exception name exactly — a `RuntimeError` for a recorded `CatalogError` is a
  mismatch, so the facade does the conversion, as the instant facade did for
  `InstantError`.
- The bridge passes the recorder's `$num` / `$int` codec objects through as
  dicts inside a `Value` parameter: a JSON body cannot carry Infinity or an
  integer past 64 bits, so such inputs are out of contract and not generated.
- `Model.drives_freefall` is `vision and tools` — the operand it stops on, not a
  bool; `Model(**fields)` has defaults for `context` and `tested` and CPython's
  own `**`-call errors, in its order (mapping, unexpected keyword, missing).
- A `@staticmethod` the hook wraps must be rebound as a `staticmethod`
  (`setattr(cls, name, wrapper)` makes it a plain method and every caller gains
  an implicit first argument); the facade calls it without a gate object.
- The bridge refuses to overwrite a crate in progress, so a keep list that
  misses a public name (an `async def` is one — grep `^(async def|def|class)`)
  leaves a generated binding with no port stub: move `port.rs` and `tables.rs`
  aside, remove the crate, re-bridge with the full list, restore.
- A generated table is emitted under `#[rustfmt::skip]`, so the generator's raw
  output is rustfmt-clean and is what the crate commits; the test regenerates
  into scratch and compares byte for byte. The earlier rule here (compare
  modulo whitespace, `cargo fmt` after every regeneration) shipped fmt-red
  commits three times: the test regenerated over the crate's own file and the
  next `git add` staged the unformatted output.
- The interpreter is part of a generated table. `~/.local/bin/python` is the
  system 3.13 (Unicode 15.1); put on `PATH` ahead of the venv after `activate`
  it answered for `python` in every gate command, and a regeneration under it
  added CJK Extension I (U+2EBF0..U+2EE5D) to the fastpath table — code points
  the venv (3.12.14, Unicode 15.0) and the recording do not have. The venv
  stays first on `PATH`; the byte-for-byte test fails on a table from another
  interpreter.
- Gate the tree that gets committed: a step between the gate and `git add` (a
  test run, a generator) can change what lands. `cargo fmt --check` over every
  crate on the clean committed state is cheap; the gate rerun there caught
  `instant-rs` red on `fmt` at its pushed commit.
- `unicodedata.category(ch) == "Nd"` and `unicodedata.name(ch).startswith(...)`
  are generated range tables from the source interpreter (64 Nd ranges, 129
  script ranges over the eight scripts the word lists cover): Rust's own `char`
  methods read other Unicode properties.
- The facade must be transparent. A first `shown_name_hint_flat` rewrote each
  pair with `tuple(pair)` before the live call, so a non-iterable pair raised
  `'NoneType' object is not iterable` from the facade before the module saw
  anything, and the port was written to the wrong error (23 mismatches). A list
  unpacks like a tuple; pass `running` through and the module's own `cannot
  unpack non-iterable int object` / `not enough values to unpack (expected 2,
  got N)` come out.
- `for bundle, shown in running` iterates a str by character and a dict by key,
  so a two-character string is a pair; `app_key` on a non-str raises at
  `.strip()` (`'int' object has no attribute 'strip'`).
- `_check_line` tests `isprintable()` before the length; `_check_app` tests both
  in one condition with one message. Lone surrogates are not generated (JSON
  cannot carry them; serde reads `\ud800` as U+FFFD, which is printable).
- A `dict` annotation bridges as `serde_json::Value`; `Any` as a bare `Value`
  the generated `lib.rs` cannot see. After `refresh` (which copies type text
  from `port.rs`), public signatures spell `serde_json::Value` in full.
- `Catalog.date`: `datetime.fromtimestamp` — NaN is `ValueError: Invalid value
  NaN (not a number)`; ±inf and anything past `time_t` are `OverflowError:
  timestamp out of range for platform time_t`; a year outside 1..9999 is
  `ValueError: year N is out of range`; years before 1000 print unpadded.
- Prompt text is data: every string the module carries is generated into
  `tables.rs` from the live module (the platform templates already formatted,
  the language table), and the oracle test re-renders the file.
- A dataclass `__init__` has CPython's errors in CPython's order, pinned
  before porting: an unexpected keyword is reported before a missing one,
  `Step(**{})` is `missing 1 required positional argument: 'action'` (only
  `action` is required; `role` and `label` default to `""`), and a Rust reader
  that said "missing 3 required positional arguments" cost 105 mismatches on
  the first `routine_payload_flat` diff. `RoutineError` is a `ValueError`; the
  flat surface raises that base class with the same message.
- `_word` wants `type(index) is int`: `True` and `1.0` are refused even
  though they compare equal to a valid index, and every index from 1 to
  `len(words)` is in range — a test that calls index 6 of a seven-word
  request "bad" is testing the test.
- A `classmethod` the hook wraps must be captured as `.__func__`: rebound as
  a plain function it gains the class argument on every call (`Routine.read()
  takes from 2 to 3 positional arguments but 4 were given`).
