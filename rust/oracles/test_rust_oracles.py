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
