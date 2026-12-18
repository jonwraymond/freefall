"""The rust-anything oracle units under `rust/oracles/` keep their promises.

    .venv/bin/python -m pytest rust/oracles -q

`rust/PORT_MAP.md` says what each oracle covers. These tests hold the generated
pieces to the Python they were generated from, so a regenerated table that
drifts from `freefall` fails here and not in a port's recorded cases.
"""

from __future__ import annotations

import importlib.util
import pathlib
import os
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


def _regenerated(generator: str, committed: pathlib.Path, tmp_path: pathlib.Path) -> str:
    """What a table generator writes for `committed`, produced in a scratch directory.

    A test must never run a generator over the crate itself. A regeneration there
    silently replaces the file with the generator's raw output, and the next
    `git add` commits that: three crates lost their `cargo fmt` this way."""
    out = tmp_path / committed.name
    run = subprocess_run(
        [sys.executable, str(ROOT / "rust/oracles/tools" / generator), str(out)],
        cwd=ROOT, capture_output=True, text=True,
    )
    assert run.returncode == 0, run.stdout[-2000:] + run.stderr[-2000:]
    return out.read_text()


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
    rs = (ROOT / "rust/freefall-risk/src/patterns.rs").read_text()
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


def test_instant_patterns_rs_is_what_the_module_compiles(tmp_path: pathlib.Path) -> None:
    """`rust/instant-rs/src/port/patterns.rs` carries the grammar's regex sources,
    browser names, shortcut names and constants as the live module has them."""
    from freefall import commands
    from freefall import instant as live

    out = ROOT / "rust/instant-rs/src/port/patterns.rs"
    # Regenerated into scratch: the committed file is exactly what the generator writes.
    regenerated = _regenerated("instant_gen_patterns.py", out, tmp_path)
    assert regenerated == out.read_text()
    for name in ("TASKY", "ARTICLE", "OPEN_NAME", "POLITE", "PLEASE_SUFFIX", "SCROLL", "PAGE_SCROLL", "PAGE_KEY", "ANOTHER_PAGE", "TAB", "ZOOM", "CLICK", "SHORTCUT", "REPEAT", "BROWSER_FAMILY"):
        assert f"pub const {name}: &str = " in regenerated, name
    # pycompat translates no named groups: the shortcut phrases are plain groups in name order.
    assert "(?P<" not in regenerated
    assert 'pub const SHORTCUT_NAMES: [&str; 6] = ["find", "back", "forward", "reload", "new_tab", "undo"];' in regenerated
    assert f"pub const MAX_TYPE_CHARS: i64 = {commands.MAX_TYPE_CHARS};" in regenerated
    assert f"pub const MAX_LINK_CHARS: i64 = {commands.MAX_OPEN_CHARS};" in regenerated
    assert f"pub const REPEAT_WINDOW_S: f64 = {live.REPEAT_WINDOW_S};" in regenerated


def test_egress_oracle_is_the_live_module() -> None:
    """`egress_source.py` is the live module, verbatim but for three relative
    imports made absolute; the flat surface agrees with it on a live Config."""
    import dataclasses
    import importlib
    import os
    from unittest import mock

    from freefall import config
    from freefall.safety import egress as live

    copy = (ROOT / "rust/oracles/egress/egress_source.py").read_text()
    expected = (ROOT / "src/freefall/safety/egress.py").read_text()
    for rel, absolute in (
        ("from ..config import", "from freefall.config import"),
        ("from ..audio import local_speech", "from freefall.audio import local_speech"),
        ("from ..audio.stt import LOCAL_VENDOR", "from freefall.audio.stt import LOCAL_VENDOR"),
    ):
        expected = expected.replace(rel, absolute)
    assert copy == expected
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    sys.path.insert(0, str(ROOT / "rust/oracles/tools"))
    oracle = importlib.import_module("egress.egress")
    live_state = importlib.import_module("egress_oracle_hook")._state  # a live Config -> the flat state

    # Cfg.base_url is Config.base_url with the environment read passed in, under both settings.
    for cleartext in (False, True):
        with mock.patch.dict(os.environ, {"FREEFALL_ALLOW_CLEARTEXT_BASE_URL": "1" if cleartext else ""}):
            for urls in (
                {},
                {"ollama": "http://10.0.0.5:11434/v1"},
                {"ollama": "http://u:p@127.0.0.1:11434/v1"},
                {"ollama": "ftp://127.0.0.1:11434"},
                {"ollama": "http://127.0.0.1:abc/"},
                {"ollama": "http://[::1", "x": "http://127.0.0.1:8000/v1/"},
            ):
                live_cfg = config.Config(base_urls={**config.Config().base_urls, **urls})
                flat_cfg = oracle._cfg(live_state(live_cfg))
                for vendor in ("ollama", "x", "openai", "nemotron", None, ""):
                    if not isinstance(vendor, str):
                        continue
                    try:
                        want = live_cfg.base_url(vendor)
                    except ValueError as exc:
                        with pytest.raises(ValueError, match="^" + repr(str(exc)).strip("'\"")):
                            flat_cfg.base_url(vendor)
                        continue
                    assert flat_cfg.base_url(vendor) == want, (vendor, urls)

    # The flat functions agree with the live ones on the same Config.
    cfg = config.Config(provider="ollama:m", base_urls={"openai-compatible": "http://10.0.0.5:8000/v1"})
    state = live_state(cfg)
    for kind in ("provider", "decider", "live provider"):
        for spec in ("ollama:llama3", "local", "openai:gpt-5", "structured:ollama:m", "openai-compatible:x", "nemotron"):
            assert oracle.is_local_flat(kind, spec, state) is live.is_local(kind, spec, cfg), (kind, spec)
        assert oracle.configured_flat(kind, state) == list(live.configured(kind, cfg))
    assert oracle.stt_is_local_flat("openai-compatible:whisper-1", state) is live.stt_is_local("openai-compatible:whisper-1", cfg)
    mutated = dataclasses.replace(cfg)
    assert oracle.keep_local_flat(live_state(mutated))["notes"] == live.keep_local(cfg)
    for spec, allowed in (("openai:gpt-5", "openai"), ("openai:gpt-5", "*"), ("openai:gpt-5", "openai:gpt-4")):
        assert oracle.same_spec(spec, allowed) is live._same(spec, allowed)
    for host in ("localhost", "[::1]", "::ffff:127.0.0.1", "10.0.0.5", None, ""):
        assert oracle.is_loopback(host) is config._is_loopback(host)
    for spec in (" openai : gpt-5 ", "x", "", "a:b:c"):
        assert oracle.split_spec(spec) == list(config.split_spec(spec))


def test_egress_hook_agrees_with_the_live_module() -> None:
    """Upstream's egress tests run green through `egress_oracle_hook`, which replays
    every live call through the flat oracle and asserts the results agree."""
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_egress_allowlist.py", "tests/test_local_planner_keeps_jobs_local_1220.py", "tests/test_gemini_decider.py",
         "-p", "egress_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def test_egress_tables_rs_is_what_the_modules_have() -> None:
    """`rust/egress-rs/src/port/tables.rs` carries Config()'s defaults, its base-URL
    table (in the table's own order) and the egress sets as the live modules have them."""
    out = ROOT / "rust/egress-rs/src/port/tables.rs"
    before = out.read_text()
    subprocess_run([sys.executable, str(ROOT / "rust/oracles/tools/egress_gen_tables.py")], check=True, capture_output=True)
    assert before == out.read_text()
    from freefall import config
    from freefall.audio import local_speech
    from freefall.safety import egress

    d = config.Config()
    for name, value in (("DEFAULT_PROVIDER", d.provider), ("DEFAULT_DECIDER", d.decider), ("DEFAULT_STT", d.stt), ("DEFAULT_LIVE_PROVIDER", d.live_provider)):
        assert f'pub const {name}: &str = "{value}";' in before
    for vendor, url in d.base_urls.items():
        assert f'("{vendor}", "{url}"),' in before, vendor
    for name, value in (("OFFLINE_DECIDERS", egress.OFFLINE_DECIDERS), ("SELF_HOSTED", egress.SELF_HOSTED), ("OFFLINE_STT", egress.OFFLINE_STT)):
        assert f"pub const {name}: [&str; {len(value)}]" in before
    assert f"pub const LOCAL_SPEECH_MODELS: [&str; {len(local_speech.MODELS)}]" in before


def test_prompt_oracle_is_the_live_module() -> None:
    """`prompt_source.py` is `src/freefall/brain/prompt.py` with its four relative imports
    made absolute; the flat surface agrees with it for either own OS, which reaches both of
    the live module's reads (its bound `local_platform` and `resolve_platform(None)`)."""
    import importlib
    from types import SimpleNamespace
    from unittest import mock

    from freefall import platforms
    from freefall.brain import prompt as live

    copy = (ROOT / "rust/oracles/prompt/prompt_source.py").read_text()
    expected = (ROOT / "src/freefall/brain/prompt.py").read_text()
    for rel, absolute in (
        ("from ..commands import", "from freefall.commands import"),
        ("from ..platforms import", "from freefall.platforms import"),
        ("from ..types import Frame", "from freefall.types import Frame"),
        ("from ..audio.stt import language_name", "from freefall.audio.stt import language_name"),
    ):
        expected = expected.replace(rel, absolute)
    assert copy == expected
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("prompt.prompt")
    fields = {"display_id": 1, "width_pt": 1440.0, "height_pt": 900.0}
    frame = SimpleNamespace(width=1920, height=1080, t=1.5, display=SimpleNamespace(**fields))
    flat_frame = {"width": 1920, "height": 1080, "t": 1.5, "display": fields}
    for local in ("macos", "windows"):
        with mock.patch.object(live, "local_platform", lambda: local), mock.patch.object(platforms, "local_platform", lambda: local):
            context = dict(task="t", frame=frame, turn=1, max_turns=3, held="cmd", confirmed=["click 1 2"], feedback=[], notes=["n"], space="norm1000", cursor_px=(10, 10))
            assert oracle.build_context_flat("t", flat_frame, 1, 3, "cmd", ["click 1 2"], [], "", ["n"], None, [10, 10], None, False, "norm1000", None, False, False, None, local) == live.build_context(**context)
            for guide in (False, True):
                for platform in (None, "macos", "windows", "linux"):
                    assert oracle.system_prompt_flat("pixels", True, True, guide, platform, "pt-BR", True, True, True, local) == live.system_prompt("pixels", pointer=True, elements=True, guide=guide, platform=platform, language="pt-BR", app_client=True, draw=True, draw_visible=True)
    assert "(1440x900 px)" in oracle.build_context_flat("t", flat_frame, 1, 3, "", [], [], "", None, None, None, None, False, "pixels", None, False, False, None, "windows").split("\n")[1]
    assert "(1440x900 pt)" in oracle.build_context_flat("t", flat_frame, 1, 3, "", [], [], "", None, None, None, None, False, "pixels", None, False, False, None, "macos").split("\n")[1]
    # An unknown own OS fails where the live module fails, on each path.
    with pytest.raises(ValueError, match="unknown platform 'ab'$"):
        oracle.system_prompt_flat("pixels", False, False, False, None, "", False, True, False, "ab")
    with pytest.raises(KeyError, match="'ab'$"):
        oracle.system_prompt_flat("pixels", False, False, True, None, "", False, True, False, "ab")
    with pytest.raises(ValueError, match="unknown language 'e1': use an ISO 639-1 code"):
        oracle.system_prompt_flat("pixels", False, False, False, "linux", "e1", False, True, False, "macos")
    for marker in ("```", "<|im_start|>", "[/INST]", "---", "<system>", "<< SYS >>", "~~~"):
        plain = oracle.plain_note_flat(f"a {marker} b")
        assert marker not in plain and plain.startswith("a ") and plain.endswith(" b"), (marker, plain)
    # Heading and quote markers only count at the start of the note (`^` without re.M).
    assert oracle.plain_note_flat("# Title\n> quoted") == "Title > quoted"
    assert oracle.plain_note_flat("a # Title b") == "a # Title b"


def test_prompt_hook_agrees_with_the_live_module() -> None:
    """Upstream's prompt, guide, app-notes, coordinate and Windows-policy tests run green through `prompt_oracle_hook`, which replays every live call through the flat oracle."""
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_guide.py", "tests/test_app_notes.py", "tests/test_coordinates.py", "tests/test_windows_policy.py",
         "-p", "prompt_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def test_prompt_tables_rs_is_what_the_module_has() -> None:
    """`rust/prompt-rs/src/port/tables.rs` is a fresh render of the live module's constants."""
    out = ROOT / "rust/prompt-rs/src/port/tables.rs"
    before = out.read_text()
    subprocess_run([sys.executable, str(ROOT / "rust/oracles/tools/prompt_gen_tables.py")], check=True, capture_output=True)
    assert before == out.read_text()
    from freefall.audio import stt
    from freefall.brain import prompt as live

    for platform, prompt in live._PROMPTS.items():
        assert f'pub const PROMPT_{platform.upper()}: &str = "{prompt[:40]}' in before, platform
    for name in ("GUIDE_PROMPT", "GUIDE_PROMPT_V1", "DRAW_VISIBLE_NOTE", "OPEN_COMMAND_LINE", "MAC_OPEN_LINES", "MAC_SPOTLIGHT_LINE", "GRID_NOTE", "POINT_PROMPT", "ELEMENT_PROMPT"):
        assert f"pub const {name}: &str = " in before, name
    assert f"pub const LANGUAGES: [(&str, &str); {len(stt.LANGUAGES)}]" in before


def test_catalog_oracle_is_the_live_module() -> None:
    """`catalog_source.py` is `src/freefall/catalog.py` with its one relative import made
    absolute; the flat surface agrees with the live module, its quirks included."""
    import dataclasses
    import importlib

    from freefall import catalog as live

    copy = (ROOT / "rust/oracles/catalog/catalog_source.py").read_text()
    expected = (ROOT / "src/freefall/catalog.py").read_text().replace("from .config import Config", "from freefall.config import Config")
    assert copy == expected
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("catalog.catalog")
    openrouter = {"data": [{"id": "b", "name": "B", "architecture": {"input_modalities": ["image"], "output_modalities": ["text"]}, "supported_parameters": ["tools"], "context_length": "4096"}, {"id": "a"}, {"id": ""}, "junk", {"id": "c", "context_length": "x"}, {"id": "d", "architecture": {"output_modalities": ["image"]}}]}
    vercel = {"data": [{"id": "b", "type": "language", "tags": ["vision", "tool-use"]}, {"id": "a", "type": "embedding"}, {"id": "c", "type": "language", "modalities": {"output": ["image"]}}, {"id": "d", "type": "language", "context_window": "x"}]}
    for vendor, body in (("openrouter", openrouter), ("vercel", vercel)):
        assert oracle.parse_flat(vendor, body) == [dataclasses.asdict(m) for m in live.parse(vendor, body)]
    assert [m["id"] for m in oracle.parse_flat("openrouter", openrouter)] == ["a", "b"]
    with pytest.raises(RuntimeError, match="^openrouter catalog: no model list in the answer$"):
        oracle.parse_flat("openrouter", {"data": {}})
    assert oracle.parse_flat("openai", {"data": []}) == []  # no entry, so no parser lookup
    with pytest.raises(KeyError):
        oracle.parse_flat("openai", {"data": [{"id": "x"}]})
    with pytest.raises(AttributeError):
        oracle.parser_flat("openrouter", {"id": "x", "architecture": "text"})
    row = {"id": "x", "name": "X", "vision": True, "tools": False, "context": 0}
    assert oracle.valid_cached_model_flat(row) is True
    assert oracle.valid_cached_model_flat({**row, "vision": "false"}) is False
    assert oracle.valid_cached_model_flat({**row, "context": True}) is False
    # `vision and tools` hands back the operand it stopped on, not a bool.
    assert oracle.drives_freefall_flat({**row, "vision": 1, "tools": 0}) == 0
    assert oracle.drives_freefall_flat({**row, "vision": True, "tools": "yes"}) == "yes"
    cat = live.Catalog("openrouter", [live.Model("a", "A", True, False), live.Model("b", "B", True, True)], 101.0, "cache")
    fields = [dataclasses.asdict(m) for m in cat.models]
    assert oracle.filtered_flat(fields, True, True) == [dataclasses.asdict(m) for m in cat.filtered(vision=True, tools=True)]
    assert oracle.to_json_flat(cat.vendor, cat.fetched_at, cat.source, fields) == live.to_json(cat, cat.models)
    assert oracle.catalog_date_flat(0.0) == "1970-01-01 00:00 UTC"
    assert oracle.catalog_date_flat(-0.5) == "1969-12-31 23:59 UTC"
    with pytest.raises(OverflowError):
        oracle.catalog_date_flat(float("inf"))
    with pytest.raises(ValueError):
        oracle.catalog_date_flat(1e12)


def test_catalog_hook_agrees_with_the_live_module() -> None:
    """Upstream's three catalog test files run green through `catalog_oracle_hook`, which replays every live parse, cache-row check and JSON shape through the flat oracle."""
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_catalog_cache_rows.py", "tests/test_catalog_tested_metadata.py", "tests/test_catalog_writes.py",
         "-p", "catalog_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def test_questions_oracle_is_the_live_module() -> None:
    """`base_source.py` is `src/freefall/decide/base.py` with its one relative import made
    absolute; the flat questions carry the live constructors' fields."""
    import dataclasses
    import importlib

    from freefall.decide import base as live

    copy = (ROOT / "rust/oracles/questions/base_source.py").read_text()
    expected = (ROOT / "src/freefall/decide/base.py").read_text().replace("from ..types import Frame", "from freefall.types import Frame")
    assert copy == expected
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("questions.questions")
    assert oracle.addressed_to_agent_flat() == dataclasses.asdict(live.addressed_to_agent())
    assert oracle.step_done_flat() == dataclasses.asdict(live.step_done())
    assert oracle.needs_replan_flat() == dataclasses.asdict(live.needs_replan())
    for levels in (2, 5, 10, 0, -1):
        assert oracle.risk_flat(levels) == dataclasses.asdict(live.risk(levels))
    for options in ([], ["a"], ["Send", "Cancel", "日本語"]):
        assert oracle.target_flat(options) == dataclasses.asdict(live.target(options))
    assert list(oracle.target_flat(["a"])) == ["name", "kind", "instructions", "options", "levels"]


def test_questions_hook_agrees_with_the_live_module() -> None:
    """Upstream's local-decider and malformed-decision tests run green through `questions_oracle_hook`."""
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_local_decider.py", "tests/test_decide_malformed.py",
         "-p", "questions_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def test_app_notes_oracle_is_the_live_module() -> None:
    """`app_notes_source.py` is `src/freefall/app_notes.py` byte for byte; the flat checks agree
    with the live ones, `AppNotesError`'s message included."""
    import importlib

    import freefall.app_notes as live

    assert (ROOT / "rust/oracles/app_notes/app_notes_source.py").read_bytes() == (ROOT / "src/freefall/app_notes.py").read_bytes()
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("app_notes.app_notes")
    for name in ("Mail", "mail.app", " Mail.EXE ", "Mailspring", "İstanbul", "Mail.app.exe"):
        assert oracle.app_key_flat(name) == live.app_key(name)
    assert oracle.shown_name_hint_flat("Mail", [["Mail.app", "Courrier"]]) == live.shown_name_hint("Mail", [("Mail.app", "Courrier")]) == "Courrier"
    assert oracle.shown_name_hint_flat("Mail", [["Mail.app", "mail"]]) is None
    for name in ("Mail", "x" * 256, "x" * 257, "a\nb", ""):
        try:
            got = oracle.check_app_flat(name)
        except ValueError as flat_exc:
            try:
                live._check_app(name)
            except live.AppNotesError as exc:
                assert str(flat_exc) == str(exc)
            else:
                raise AssertionError(f"live returned where the oracle raises: {flat_exc}")
        else:
            assert got == live._check_app(name)
    for line in ("note", "x" * 200, "x" * 201, "a\u00adb"):
        try:
            got = oracle.check_line_flat(line)
        except ValueError as flat_exc:
            try:
                live._check_line(line)
            except live.AppNotesError as exc:
                assert str(flat_exc) == str(exc)
        else:
            assert got == live._check_line(line)


def test_app_notes_hook_agrees_with_the_live_module() -> None:
    """Upstream's app-notes tests run green through `app_notes_oracle_hook`."""
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_app_notes.py", "-p", "app_notes_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def _without_imports(text: str) -> str:
    return "".join(l for l in text.splitlines(keepends=True) if not l.startswith(("from .", "from freefall", "import freefall")))


def test_fastpath_oracle_is_the_live_modules() -> None:
    """`gate_source.py` and `commands_source.py` are the live modules with relative imports
    made absolute and nothing else; the flat functions agree with the live ones."""
    import importlib

    import freefall.commands as cmd
    import freefall.safety.gate as gate

    for copy, live in (("gate_source.py", "src/freefall/safety/gate.py"), ("commands_source.py", "src/freefall/commands.py")):
        text = (ROOT / "rust/oracles/fastpath" / copy).read_text()
        assert not any(l.startswith("from .") for l in text.splitlines()), copy
        assert _without_imports(text) == _without_imports((ROOT / live).read_text()), copy
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("fastpath.fastpath")
    for name in ("Search", "Password", "Digit 1", "Сard", "ユーザー名", "שם", "user id", "To", "ᵃᵇ"):
        assert oracle.fast_name_ok_flat(name) == gate.fast_name_ok(name), name
        assert oracle.sensitive_field_flat(name) == bool(gate.SENSITIVE_FIELD.search(name)), name
    for el in ({"role": "AXTextField", "title": "Search"}, {"role": "AXTextField", "title": "Password"}, {"role": "AXSearchField", "ancestor": "Toolbar"},
               {"role": "AXTextField", "title": "Search", "dialog": "Delete?"}, {"role": "AXTextField", "title": "Search", "subrole": "SecureTextField"}, {"title": "Search"}):
        assert oracle.fast_field_flat(el) == gate.SafetyGate.fast_field(el), el
        assert oracle.element_name_flat(el) == cmd.element_name(el), el
        assert oracle.element_names_flat(el) == cmd.element_names(el), el
        assert oracle.element_dialog_flat(el) == cmd.element_dialog(el), el
    assert gate.fast_name_ok("Search") and not gate.fast_name_ok("Сard") and not gate.fast_name_ok("Digit 1")


def test_fastpath_tables_and_hook(tmp_path: pathlib.Path) -> None:
    """`tables.rs` is exactly what the generator writes; upstream's fast-path test runs green through the hook."""
    tables = ROOT / "rust/freefall-fastpath/src/tables.rs"
    assert _regenerated("fastpath_gen_tables.py", tables, tmp_path) == tables.read_text()
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_gate_fast_path.py", "-p", "fastpath_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT, capture_output=True, text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]


def test_routines_oracle_is_the_live_module() -> None:
    """`routines_source.py` is `src/freefall/tasks/routines.py` with its relative imports made
    absolute and nothing else; the flat readers and the recording agree with the live ones."""
    import importlib

    import freefall.tasks.routines as live

    text = (ROOT / "rust/oracles/routines/routines_source.py").read_text()
    assert not any(l.startswith("from .") for l in text.splitlines())
    assert _without_imports(text) == _without_imports((ROOT / "src/freefall/tasks/routines.py").read_text())
    sys.path.insert(0, str(ROOT / "rust/oracles"))
    oracle = importlib.import_module("routines.routines")
    request = "find the quarterly report and open it"
    for value, limit in (("Open", 200), ("Bearer abcdefghijklmnop", 200), ("x" * 201, 200), ("", 512)):
        assert oracle.public_line_flat(value, limit) == live._public_line(value, limit)
    assert oracle.word_flat(request, 3) == live._word(request, 3) == "quarterly"
    # Seven words: every index from 1 to len(words) is in range, so 6 is "open", not an error.
    for good, word in ((1, "find"), (6, "open"), (7, "it")):
        assert oracle.word_flat(request, good) == live._word(request, good) == word
    # `type(index) is not int`: bool and float are refused even when they compare equal to a
    # valid index.
    for bad in (0, 8, -1, None, True, False, 1.0, "3"):
        for call in (lambda b=bad: oracle.word_flat(request, b), lambda b=bad: live._word(request, b)):
            try:
                call()
            except ValueError as exc:
                assert str(exc) == "invalid routine word"
            else:
                raise AssertionError(f"{bad!r} was accepted")
    step = {"action": "type", "role": "AXSearchField", "label": "Search", "word": 2}
    assert oracle.step_read_flat(step, request, "routine step 1") == {
        "action": "type", "role": "AXSearchField", "label": "Search", "word": 2,
    } == dict(**{f: getattr(live.Step.read(step, request), f) for f in ("action", "role", "label", "word")})
    for bad in ({"action": "press", "role": "AXWindow", "label": "Open"}, {"action": "press", "role": "AXButton", "label": "Open", "word": 2}, {"action": "press", "role": "AXButton"}):
        for call in (lambda b=bad: oracle.step_read_flat(b, request, "routine step 1"), lambda b=bad: live.Step.read(b, request, "routine step 1")):
            try:
                call()
            except ValueError as exc:
                message = str(exc)
        assert message.startswith("routine step 1: "), message
    new = oracle.recording_new_flat(request, "Preview")
    state = oracle.recording_acknowledge_flat(new, {"verb": "el_press", "args": {"element": {"role": "AXButton", "title": "Open"}}, "raw": "press #1"}, None)
    assert state["steps"] == [{"action": "press", "role": "AXButton", "label": "Open", "word": None}] and state["eligible"] is True
    assert oracle.recording_candidate_flat(state, "done") == {"request": request, "target": "Preview", "steps": [{"action": "press", "role": "AXButton", "label": "Open"}]}
    assert oracle.recording_candidate_flat(state, "partial") is None


def test_routines_tables_and_hook(tmp_path: pathlib.Path) -> None:
    """`tables.rs` is exactly what the generator writes; upstream's routine tests run green through the hook."""
    tables = ROOT / "rust/routines-rs/src/port/tables.rs"
    assert _regenerated("routines_gen_tables.py", tables, tmp_path) == tables.read_text()
    result = subprocess_run(
        [sys.executable, "-m", "pytest", "tests/test_routines.py", "tests/test_routine_steps.py", "tests/test_routine_errors.py",
         "-p", "routines_oracle_hook", "-q", "-p", "no:cacheprovider"],
        cwd=ROOT, capture_output=True, text=True,
        env={**os.environ, "PYTHONPATH": f"{ROOT / 'rust/oracles'}:{ROOT / 'rust/oracles/tools'}"},
    )
    assert result.returncode == 0, result.stdout[-2000:] + result.stderr[-2000:]
