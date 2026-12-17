"""Write `rust/pytext/tests/fixtures/str_predicates.json` and `rust/pytext/src/tables.rs`:
the code point ranges where Python's `str.isdigit`, `isalpha`, `isalnum`,
`isupper` and `islower` hold, computed by Python itself.

    .venv/bin/python rust/oracles/tools/pytext_gen_fixture.py

`rust/pytext/tests/parity.rs` walks every code point against the JSON tables;
`tables.rs` carries the same ranges as compact hex strings for the port.
"""

from __future__ import annotations

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "rust" / "pytext" / "tests" / "fixtures" / "str_predicates.json"
RS = ROOT / "rust" / "pytext" / "src" / "tables.rs"

PREDICATES = ("isdigit", "isalpha", "isalnum", "isupper", "islower")
# Also in the fixture, for the parity test's set arithmetic.
FIXTURE_ONLY = ("isdecimal",)

TABLES_RS = '''//! Python 3.12's own `str.isdigit`, `isalpha`, `isalnum`, `isupper` and `islower`
//! tables: inclusive code point ranges in hex. Generated from Python by
//! `rust/oracles/tools/pytext_gen_fixture.py`; do not edit by hand.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

{tables}
fn parse(src: &str) -> Vec<(u32, u32)> {
    src.split(',')
        .map(|r| match r.split_once('-') {
            Some((a, b)) => (
                u32::from_str_radix(a, 16).expect("hex"),
                u32::from_str_radix(b, 16).expect("hex"),
            ),
            None => {
                let a = u32::from_str_radix(r, 16).expect("hex");
                (a, a)
            }
        })
        .collect()
}

/// Whether `cp` is in the sorted `ranges`.
pub fn holds(ranges: &[(u32, u32)], cp: u32) -> bool {
    let mut lo = 0usize;
    let mut hi = ranges.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        let (a, b) = ranges[mid];
        if cp < a {
            hi = mid;
        } else if cp > b {
            lo = mid + 1;
        } else {
            return true;
        }
    }
    false
}
'''

ONE_TABLE = '''/// `str.{pred}()`: {count} ranges.
#[rustfmt::skip]
pub const {const}: &str = "{compact}";

static {const}_PARSED: OnceLock<Vec<(u32, u32)>> = OnceLock::new();

/// `str.{pred}()` over Python's own table.
pub fn {pred}(c: char) -> bool {
    holds({const}_PARSED.get_or_init(|| parse({const})), c as u32)
}

'''


def ranges(pred: str) -> list[list[int]]:
    out: list[list[int]] = []
    start: int | None = None
    for cp in range(sys.maxunicode + 1):
        holds = getattr(chr(cp), pred)()
        if holds and start is None:
            start = cp
        elif not holds and start is not None:
            out.append([start, cp - 1])
            start = None
    if start is not None:
        out.append([start, sys.maxunicode])
    return out


def main() -> None:
    tables = {pred: ranges(pred) for pred in PREDICATES + FIXTURE_ONLY}
    # The digits Python reads that are not decimal digits (Nd): superscripts,
    # subscripts and the like (Numeric_Type Digit), for the parity test.
    extra = [cp for cp in range(sys.maxunicode + 1) if chr(cp).isdigit() and not chr(cp).isdecimal()]
    cases = {
        "python": sys.version.split()[0],
        "ranges": tables,
        "digit_not_decimal": extra,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
    blocks = []
    for pred in PREDICATES:
        compact = ",".join(f"{a:X}" if a == b else f"{a:X}-{b:X}" for a, b in tables[pred])
        block = ONE_TABLE
        for key, value in (("pred", pred), ("const", pred.upper()), ("compact", compact), ("count", str(len(tables[pred])))):
            block = block.replace("{" + key + "}", value)
        blocks.append(block)
    RS.write_text(TABLES_RS.replace("{tables}", "".join(blocks)))
    print(
        f"wrote {OUT}: "
        + ", ".join(f"{pred} {len(tables[pred])} ranges" for pred in PREDICATES + FIXTURE_ONLY)
        + f", {len(extra)} digit-not-decimal code points; and {RS}"
    )


if __name__ == "__main__":
    main()
