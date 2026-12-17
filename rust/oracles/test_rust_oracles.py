"""The rust-anything oracle units under `rust/oracles/` keep their promises.

    .venv/bin/python -m pytest rust/oracles -q

`rust/PORT_MAP.md` says what each oracle covers. These tests hold the generated
pieces to the Python they were generated from, so a regenerated table that
drifts from `freefall` fails here and not in a port's recorded cases.
"""

from __future__ import annotations

import importlib.util
import pathlib
import re
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from freefall import open_links  # noqa: E402
from freefall.tlds import TLDS  # noqa: E402


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def test_generated_tld_table_is_exactly_the_python_set() -> None:
    source = (ROOT / "rust" / "freefall-links" / "src" / "tlds.rs").read_text(encoding="utf-8")
    match = re.search(r'pub const TLDS: &str = "(.*?)";', source, re.S)
    assert match, "the generated table is missing its TLDS string"
    names = match.group(1).split()
    assert len(names) == len(set(names)) == len(TLDS)
    assert set(names) == TLDS


def test_gen_tlds_script_writes_what_is_committed(tmp_path: pathlib.Path) -> None:
    """Re-running the generator must reproduce the committed file byte for byte."""
    script = ROOT / "rust" / "oracles" / "tools" / "gen_tlds.py"
    committed = (ROOT / "rust" / "freefall-links" / "src" / "tlds.rs").read_text(encoding="utf-8")
    run = subprocess_run([sys.executable, str(script)], check=True, capture_output=True, text=True)
    assert "1284 TLDs" in run.stdout or f"{len(TLDS)} TLDs" in run.stdout
    regenerated = (ROOT / "rust" / "freefall-links" / "src" / "tlds.rs").read_text(encoding="utf-8")
    assert regenerated == committed


def subprocess_run(*args, **kwargs):
    import subprocess

    return subprocess.run(*args, **kwargs)


def test_links_oracle_is_the_live_modules() -> None:
    """`open_links_source.py` and `tlds_source.py` are the live modules, verbatim
    but for one import; the facade exposes the TLD table as a function."""
    import importlib

    from freefall import open_links  # noqa: E402

    live_links = (ROOT / "src/freefall/open_links.py").read_text()
    assert (ROOT / "rust/oracles/links/open_links_source.py").read_text() == live_links.replace(
        "from .tlds import TLDS\n", "from .tlds_source import TLDS\n"
    )
    assert (ROOT / "rust/oracles/links/tlds_source.py").read_bytes() == (ROOT / "src/freefall/tlds.py").read_bytes()
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("links.links")
    source = importlib.import_module("links.open_links_source")
    assert oracle.instant_link is source.instant_link and oracle.link_error is source.link_error
    for name in ("example.com", "Notes.app", "mailto:a@b?subject=hi", "ftp://x", "https://example.org/a b"):
        assert source.instant_link(name) == open_links.instant_link(name)
        assert source.link_error(name) == open_links.link_error(name)
    assert oracle.is_tld("com") and oracle.is_tld("SHOP") and not oracle.is_tld("example")
    for label in ("com", "org", "shop", "museum", "travel"):
        assert oracle.is_tld(label) is True
    # The table is ASCII only (see tlds.py): internationalized names never match.
    for label in ("Com ", "co.uk", "localhost", "", "xn--p1ai", "xn--55qx5d", "рф"):
        assert oracle.is_tld(label) is False


@pytest.mark.parametrize(
    "path",
    [
        "rust/links-rs/rust-anything.json",
        "rust/links-rs/cases.jsonl",
        "rust/freefall-links/src/lib.rs",
        "rust/freefall-links/src/tlds.rs",
        "rust/links-rs/src/port.rs",
        "rust/pyurl/src/lib.rs",
        "rust/pyurl/tests/fixtures/urllib_cases.json",
    ],
)
def test_port_artifacts_are_present(path: str) -> None:
    assert (ROOT / path).is_file(), path


# ---- stream guard --------------------------------------------------------------


def test_stream_guard_oracle_is_the_live_module() -> None:
    """`rust/oracles/stream_guard/stream_guard.py` is `freefall/brain/stream_guard.py`
    verbatim but for its one import (Delta, copied next to it in the same way)."""
    oracle = (ROOT / "rust/oracles/stream_guard/stream_guard.py").read_text()
    live = (ROOT / "src/freefall/brain/stream_guard.py").read_text()
    assert oracle == live.replace("from ..providers.base import Delta", "from .delta import Delta")

    base = (ROOT / "src/freefall/providers/base.py").read_text()
    delta_cls = re.search(r"class Delta\(str\):.*?return d\n", base, re.S).group(0)
    assert delta_cls in (ROOT / "rust/oracles/stream_guard/delta.py").read_text()


def test_stream_guard_guard_round_trips_the_real_class() -> None:
    """`guard.feed` (state in, state out) is `StreamGuard.feed` on the same state."""
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    from stream_guard import guard  # noqa: E402
    from freefall.brain.stream_guard import Delta, StreamGuard  # noqa: E402

    g = StreamGuard()
    state = guard.initial()
    chunks = ["plain\n", Delta("cli", 6, 0), Delta("ck 1 2\n", 9, 0), Delta("ck 1 2\n", 9, 0), Delta("scroll down\n", 0, 0)]
    for chunk in chunks:
        as_json = chunk if not isinstance(chunk, Delta) else {"text": str(chunk), "offset": chunk.offset, "attempt": chunk.attempt}
        out = guard.feed(state, as_json)
        # A live Delta object is accepted as its dict too (the oracle's module is a copy).
        assert guard.feed(state, chunk)["emit"] == out["emit"] or isinstance(chunk, str)
        assert out.pop("emit") == g.feed(chunk)
        assert out["text"] == g.text and out["got"] == g._got and out["diverged"] == g.diverged
        assert out["pending"] == [[o, s] for o, s in g._pending.items()]
        assert out["repeats"] == g.repeats and out["reordered"] == g.reordered and out["restarts"] == g.restarts
        assert guard.missing(out) == g.missing
        state = out
    assert guard.max_pending() == 256


@pytest.mark.parametrize(
    "path",
    [
        "rust/stream-guard-rs/cases.jsonl",
        "rust/stream-guard-rs/src/port.rs",
        "rust/redact-rs/cases.jsonl",
        "rust/redact-rs/src/port.rs",
        "rust/pytext/src/tables.rs",
        "rust/pytext/tests/fixtures/str_predicates.json",
    ],
)
def test_port_artifacts_are_present_more(path: str) -> None:
    assert (ROOT / path).is_file(), path


# ---- redact --------------------------------------------------------------------


def test_redact_oracle_module_is_the_live_module() -> None:
    """`rust/oracles/redact/redact_source.py` is `src/freefall/redact.py`, byte for byte."""
    oracle = (ROOT / "rust/oracles/redact/redact_source.py").read_bytes()
    assert oracle == (ROOT / "src/freefall/redact.py").read_bytes()


def test_redact_facade_is_the_live_module_with_the_values_passed_in() -> None:
    import importlib

    sys.path.insert(0, str(ROOT / "rust/oracles"))
    facade = importlib.import_module("redact.redact")
    from freefall import redact as live  # noqa: E402

    text = "Authorization: Bearer sk-abcdefghijklmnopqrstuvwx ok https://u:p@h/x?t=1"
    assert facade.redact_with(text, []) == live.redact(text)
    assert facade.redact_with(text, ["abcdefghijklmnop"]) == live.redact(text, ["abcdefghijklmnop"])
    assert facade.scrub_long_tokens is facade._r.scrub_long_tokens
    assert facade._r.scrub_long_tokens(text) == live.scrub_long_tokens(text)
    import types

    exc = type("ValueError", (Exception,), {})("bad key sk-abcdefghijklmnopqrstuvwx")
    exc.request = types.SimpleNamespace(url=types.SimpleNamespace(host="h"))
    assert facade.error_text_flat("ValueError", str(exc), "h", 300) == live.error_text(exc, 300)
    assert facade.error_text_flat("ValueError", str(exc), None, 20) == live.error_text(exc, 20)


# ---- local decider -------------------------------------------------------------


def test_decide_local_oracle_is_the_live_module() -> None:
    """`rust/oracles/decide_local/local_source.py` is `src/freefall/decide/local.py`
    verbatim but for its two relative imports, made absolute."""
    oracle = (ROOT / "rust/oracles/decide_local/local_source.py").read_text()
    live = (ROOT / "src/freefall/decide/local.py").read_text()
    assert oracle == live.replace(
        "from ..types import Frame\nfrom .base import Answer, Question\n",
        "from freefall.types import Frame\nfrom freefall.decide.base import Answer, Question\n",
    )


def test_decide_local_patterns_rs_is_what_the_module_compiles() -> None:
    """The generated Rust constants are the live regex sources and lookalikes."""
    import importlib

    from freefall.decide import local as live  # noqa: E402

    sys.path.insert(0, str(ROOT / "rust/oracles/tools"))
    gen = importlib.import_module("decide_local_gen_patterns")
    rs = (ROOT / "rust/decide-local-rs/src/port/patterns.rs").read_text()
    for name, rx in gen.NAMES:
        assert f"pub const {name}: &str = " in rs, name
    for a, b in live._LOOKALIKES.items():
        assert f"('{chr(a)}', '{b}')" in rs
    assert "BACKS_OUT" not in rs  # not this unit's surface


def test_decide_local_hook_agrees_with_the_live_module() -> None:
    """The facade's decide_flat is LocalDecider.decide without the clock."""
    import asyncio  # noqa: F401
    import importlib

    from freefall.decide.base import Question  # noqa: E402
    from freefall.decide.local import LocalDecider  # noqa: E402

    sys.path.insert(0, str(ROOT / "rust/oracles"))
    facade = importlib.import_module("decide_local.local")
    flat = [
        {"name": "addressed_to_agent", "kind": "predicate", "instructions": "", "options": None, "levels": None},
        {"name": "target", "kind": "choice", "instructions": "Which?", "options": ["Save As", "Open Recent"], "levels": None},
        {"name": "risk", "kind": "score", "instructions": "", "options": None, "levels": 4},
    ]
    out = facade.decide_flat(flat, "open the recent file and send it")
    real = asyncio.run(LocalDecider().decide([Question(**q) for q in flat], text="open the recent file and send it"))
    for a, r in zip(out, real):
        assert (a["probability"], a["choice"], a["probabilities"], a["score"]) == (r.probability, r.choice, r.probabilities, r.score)
    assert facade.decider_name() == LocalDecider.name == "local"

def test_instant_oracle_is_the_live_module() -> None:
    """`instant_source.py` and `platforms_source.py` are the live modules, verbatim
    but for five relative imports made absolute; the facade exposes flat data in
    and out."""
    import dataclasses
    import importlib

    from freefall import instant

    live = (ROOT / "src/freefall/instant.py").read_text()
    copy = (ROOT / "rust/oracles/instant/instant_source.py").read_text()
    expected = live
    for module in ("act.keys", "platforms", "commands", "open_links"):
        expected = expected.replace(f"from .{module} import", f"from freefall.{module} import")
    assert copy == expected, "instant_source.py must be instant.py with its relative imports made absolute"
    assert (ROOT / "rust/oracles/instant/platforms_source.py").read_text() == (ROOT / "src/freefall/platforms.py").read_text()
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("instant.instant")
    for phrase in ("scroll down", "next tab", "zoom in", "press cmd+t", "click", "type hello", "open Safari", "again"):
        got = oracle.match_flat(phrase)
        want = instant.match(phrase, last_scroll=None, now=100.0, platform="macos", app="Safari")
        assert got == (None if want is None else dataclasses.asdict(want)), phrase
    intent = instant.Intent("scroll", dy=360)
    assert oracle.plan_lines(dataclasses.asdict(intent), 640, 400) == instant.plan(intent, 640, 400)


def test_the_links_port_is_a_plain_library_the_other_ports_share() -> None:
    """Two rust-anything crates both define a `_native` PyO3 module, so the links
    port lives in `rust/freefall-links` and `links-rs` re-exports it."""
    port = (ROOT / "rust/links-rs/src/port.rs").read_text()
    assert "pub use freefall_links::*;" in port and "fn " not in port.replace("//! ", "")
    lib = (ROOT / "rust/freefall-links/src/lib.rs").read_text()
    assert "pub fn instant_link" in lib and "pub fn link_error" in lib
    assert "pyo3" not in lib and "pymodule" not in lib
    assert "pyo3" not in (ROOT / "rust/freefall-links/Cargo.toml").read_text()
    assert 'freefall-links = { path = "../freefall-links" }' in (ROOT / "rust/links-rs/Cargo.toml").read_text()
    assert 'freefall-links = { path = "../freefall-links" }' in (ROOT / "rust/instant-rs/Cargo.toml").read_text()


def test_instant_patterns_rs_is_what_the_module_compiles() -> None:
    """`rust/instant-rs/src/port/patterns.rs` carries the grammar's regex sources,
    browser names, shortcut names and constants as the live module has them."""
    from freefall import commands
    from freefall import instant as live

    out = ROOT / "rust/instant-rs/src/port/patterns.rs"
    before = out.read_text()
    subprocess_run([sys.executable, str(ROOT / "rust/oracles/tools/instant_gen_patterns.py")], check=True, capture_output=True)
    regenerated = out.read_text()
    assert before == regenerated
    for name in ("TASKY", "ARTICLE", "OPEN_NAME", "POLITE", "PLEASE_SUFFIX", "SCROLL", "PAGE_SCROLL", "PAGE_KEY", "ANOTHER_PAGE", "TAB", "ZOOM", "CLICK", "SHORTCUT", "REPEAT", "BROWSER_FAMILY"):
        assert f"pub const {name}: &str = " in regenerated, name
    # pycompat translates no named groups: the shortcut phrases are plain groups in name order.
    assert "(?P<" not in regenerated
    assert 'pub const SHORTCUT_NAMES: [&str; 6] = ["find", "back", "forward", "reload", "new_tab", "undo"];' in regenerated
    assert f"pub const MAX_TYPE_CHARS: i64 = {commands.MAX_TYPE_CHARS};" in regenerated
    assert f"pub const MAX_LINK_CHARS: i64 = {commands.MAX_OPEN_CHARS};" in regenerated
    assert f"pub const REPEAT_WINDOW_S: f64 = {live.REPEAT_WINDOW_S};" in regenerated
