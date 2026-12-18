"""Write `rust/instant-rs/src/port/patterns.rs`: the instant grammar's regex
sources, browser names, shortcut names and constants, read from the live
module (never retyped).

    .venv/bin/python rust/oracles/tools/instant_gen_patterns.py [out.rs]
"""

from __future__ import annotations

import json
import pathlib
import re
import sys
import unicodedata

import freefall.commands as C
from freefall import instant as I

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "rust" / "instant-rs" / "src" / "port" / "patterns.rs"

PATTERNS = [
    ("TASKY", I._TASKY), ("ARTICLE", I._ARTICLE), ("OPEN_NAME", I._OPEN_NAME), ("POLITE", I._POLITE),
    ("PLEASE_SUFFIX", I._PLEASE_SUFFIX), ("SCROLL", I._SCROLL), ("PAGE_SCROLL", I._PAGE_SCROLL),
    ("PAGE_KEY", I._PAGE_KEY), ("ANOTHER_PAGE", I._ANOTHER_PAGE), ("TAB", I._TAB), ("ZOOM", I._ZOOM),
    ("CLICK", I._CLICK), ("SHORTCUT", I._SHORTCUT), ("REPEAT", I._REPEAT), ("BROWSER_FAMILY", I._BROWSER_FAMILY),
]


def raw(s: str) -> str:
    """A Rust string literal; control characters as `\\u{..}` escapes; named groups
    `(?P<name>` become plain groups in the same order (pycompat translates no
    named groups; `SHORTCUT_NAMES` carries the names and the port maps the
    matched group's index to one)."""
    s = re.sub(r"\(\?P<\w+>", "(", s)
    body = "".join(f"\\u{{{ord(c):X}}}" if unicodedata.category(c) in ("Cc",) else c for c in s)
    if "\\u{" in body:
        return json.dumps(body, ensure_ascii=False)
    hashes = "#"
    while f'"{hashes}' in body:
        hashes += "#"
    return f'r{hashes}"{body}"{hashes}'


def main() -> None:
    out = [
        "//! The instant grammar's regex sources, browser names, shortcut names and\n",
        "//! constants, as the Python module compiles them (`re.I` and `re.S` are\n",
        "//! applied by the port). Generated from `freefall.instant` by\n",
        "//! `rust/oracles/tools/instant_gen_patterns.py`; do not edit by hand.\n\n",
    ]
    for name, rx in PATTERNS:
        out.append(f"/// `{name}`.\n#[rustfmt::skip]\npub const {name}: &str = {raw(rx.pattern)};\n\n")
    names = ", ".join(f'"{n}"' for n in I._SHORTCUT_PHRASES)
    out.append(f"/// The shortcut phrases' names, in the order `_SHORTCUT` alternates them.\n")
    out.append(f"pub const SHORTCUT_NAMES: [&str; {len(I._SHORTCUT_PHRASES)}] = [{names}];\n\n")
    browsers = ", ".join(f'"{n}"' for n in sorted(I._BROWSER_NAMES))
    out.append("/// Browser app names as the clients report them, lowercased, without `.exe`.\n")
    out.append("#[rustfmt::skip]\n")
    out.append(f"pub const BROWSER_NAMES: [&str; {len(I._BROWSER_NAMES)}] = [{browsers}];\n\n")
    consts = [
        ("REPEAT_WINDOW_S", str(I.REPEAT_WINDOW_S)), ("NOTCH_PX", str(I.NOTCH_PX)), ("DEFAULT_NOTCHES", str(I.DEFAULT_NOTCHES)),
        ("MAX_NOTCHES", str(I.MAX_NOTCHES)), ("MAX_OPEN_CHARS", str(I.MAX_OPEN_CHARS)), ("PAGE_FRACTION", str(I.PAGE_FRACTION)),
        ("MAX_PAGES", str(I.MAX_PAGES)), ("MAX_TYPE_CHARS", str(C.MAX_TYPE_CHARS)), ("MAX_LINK_CHARS", str(C.MAX_OPEN_CHARS)),
    ]
    for name, val in consts:
        ty = "f64" if "." in val else "i64"
        out.append(f"/// `{name}`.\npub const {name}: {ty} = {val};\n")
    num = ", ".join(f'("{k}", {v})' for k, v in I._NUM.items())
    # `#[rustfmt::skip]`: a generated table stays as written, so the generator's output is what
    # the crate commits and `cargo fmt --check` is green without a reformat after every run.
    out.append(f"\n/// `_NUM`: number words a page count may use.\n#[rustfmt::skip]\npub const NUM: [(&str, i64); {len(I._NUM)}] = [{num}];\n")
    # An optional argument is the file to write (the tests write to scratch, never over the crate).
    target = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("".join(out))
    print(f"wrote {target}: {len(PATTERNS)} patterns, {len(I._BROWSER_NAMES)} browsers, {len(consts)} constants")


if __name__ == "__main__":
    main()
