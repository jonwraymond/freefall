"""Write `rust/links-rs/src/port/tlds.rs` from `freefall.tlds.TLDS`.

    .venv/bin/python rust/oracles/tools/gen_tlds.py

The table is kept as the Python module keeps it: one space-separated string,
verbatim. `rust/oracles/test_rust_oracles.py` checks the string still matches
the Python set exactly.
"""

from __future__ import annotations

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))

from freefall import tlds  # noqa: E402

OUT = ROOT / "rust" / "links-rs" / "src" / "port" / "tlds.rs"

HEADER = '''//! The IANA root-zone top-level domains of `freefall.tlds`, kept as that
//! module keeps them: one space-separated string. Generated from the Python
//! table by `rust/oracles/tools/gen_tlds.py`; do not edit by hand.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

/// `freefall.tlds.TLDS` before the `frozenset`: `{count}` names.
#[rustfmt::skip]
pub const TLDS: &str = "{table}";

/// `label in TLDS` for a label already lowercased as Python lowercases it.
pub fn contains(label: &str) -> bool {
    static SORTED: OnceLock<Vec<&'static str>> = OnceLock::new();
    SORTED
        .get_or_init(|| {
            let mut names: Vec<&'static str> = TLDS.split_whitespace().collect();
            names.sort_unstable();
            names
        })
        .binary_search(&label)
        .is_ok()
}
'''


def main() -> None:
    source = pathlib.Path(tlds.__file__).read_text(encoding="utf-8")
    # The module builds `TLDS = frozenset("""...""".split())`; take that string verbatim.
    start = source.index('"""', source.index("frozenset(")) + 3
    end = source.index('"""', start)
    # `.split()` reads any run of whitespace as one separator, so the line
    # breaks of the Python source carry no meaning: write the names on one line.
    table = " ".join(source[start:end].split())
    assert set(table.split()) == set(tlds.TLDS), "the string in tlds.py is not the set the module exports"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(HEADER.replace("{count}", str(len(tlds.TLDS))).replace("{table}", table))
    print(f"wrote {OUT}: {len(tlds.TLDS)} TLDs")


if __name__ == "__main__":
    main()
