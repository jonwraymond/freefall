"""Write `rust/decide-local-rs/src/port/patterns.rs`: the local decider's regex
sources and lookalike letters, read from the live module (never retyped).

    .venv/bin/python rust/oracles/tools/decide_local_gen_patterns.py
"""

from __future__ import annotations

import json
import pathlib
import unicodedata

from freefall.decide import local as L

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "rust" / "decide-local-rs" / "src" / "port" / "patterns.rs"

NAMES = [
    ("RISKY", L.RISKY),
    ("MILD", L.MILD),
    ("IMPERATIVE", L.IMPERATIVE),
    ("RISKY_I18N", L.RISKY_I18N),
    ("RISKY_I18N_PLAIN", L.RISKY_I18N_PLAIN),
    ("IMPERATIVE_I18N", L.IMPERATIVE_I18N),
    ("IMPERATIVE_I18N_PLAIN", L.IMPERATIVE_I18N_PLAIN),
    ("INVISIBLE", L._INVISIBLE),
    ("MARKED_SAFE", L._MARKED_SAFE),
]


def raw(s: str) -> str:
    r"""A Rust string literal; format and control characters as `\u{..}` escapes
    (clippy refuses invisible or direction-changing characters in a literal)."""
    body = "".join(
        f"\\u{{{ord(c):X}}}" if unicodedata.category(c) in ("Cf", "Cc", "Zl", "Zp") or c == "\u00ad" else c
        for c in s
    )
    if "\\" in body:
        return json.dumps(body, ensure_ascii=False)
    hashes = "#"
    while f'"{hashes}' in body:
        hashes += "#"
    return f'r{hashes}"{body}"{hashes}'


def main() -> None:
    lines = [
        "//! The local decider's regex sources and lookalike letters, as the Python\n",
        "//! module compiles them (`re.I` is applied by the port). Generated from\n",
        "//! `freefall.decide.local` by `rust/oracles/tools/decide_local_gen_patterns.py`;\n",
        "//! do not edit by hand.\n\n",
    ]
    for name, rx in NAMES:
        lines.append(f"/// `{name}`.\n#[rustfmt::skip]\npub const {name}: &str = {raw(rx.pattern)};\n\n")
    pairs = ", ".join(f"('{chr(a)}', '{b}')" for a, b in L._LOOKALIKES.items())
    lines.append(f"/// `str.maketrans` of Cyrillic and Greek letters drawn like Latin ones.\n")
    lines.append("#[rustfmt::skip]\n")
    lines.append(f"pub const LOOKALIKES: &[(char, char)] = &[{pairs}];\n")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("".join(lines))
    print(f"wrote {OUT}: {len(NAMES)} patterns, {len(L._LOOKALIKES)} lookalikes")


if __name__ == "__main__":
    main()
