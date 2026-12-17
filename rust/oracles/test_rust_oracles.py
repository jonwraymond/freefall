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
    source = (ROOT / "rust" / "links-rs" / "src" / "port" / "tlds.rs").read_text(encoding="utf-8")
    match = re.search(r'pub const TLDS: &str = "(.*?)";', source, re.S)
    assert match, "the generated table is missing its TLDS string"
    names = match.group(1).split()
    assert len(names) == len(set(names)) == len(TLDS)
    assert set(names) == TLDS


def test_gen_tlds_script_writes_what_is_committed(tmp_path: pathlib.Path) -> None:
    """Re-running the generator must reproduce the committed file byte for byte."""
    script = ROOT / "rust" / "oracles" / "tools" / "gen_tlds.py"
    committed = (ROOT / "rust" / "links-rs" / "src" / "port" / "tlds.rs").read_text(encoding="utf-8")
    run = subprocess_run([sys.executable, str(script)], check=True, capture_output=True, text=True)
    assert "1284 TLDs" in run.stdout or f"{len(TLDS)} TLDs" in run.stdout
    regenerated = (ROOT / "rust" / "links-rs" / "src" / "port" / "tlds.rs").read_text(encoding="utf-8")
    assert regenerated == committed


def subprocess_run(*args, **kwargs):
    import subprocess

    return subprocess.run(*args, **kwargs)


def test_links_oracle_is_a_thin_wrapper_over_the_real_functions() -> None:
    oracle = load("links_oracle", ROOT / "rust" / "oracles" / "links" / "links.py")
    for name in ("example.com", "Notes.app", "mailto:a@b?subject=hi", "ftp://x", "https://example.org/a b"):
        assert oracle.instant_link(name) == open_links.instant_link(name)
        assert oracle.link_error(name) == open_links.link_error(name)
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
