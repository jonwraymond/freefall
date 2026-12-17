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
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "rust" / "pytext" / "tests" / "fixtures" / "str_predicates.json"
RS = ROOT / "rust" / "pytext" / "src" / "tables.rs"

PREDICATES = ("isdigit", "isalpha", "isalnum", "isupper", "islower")
# Also in the fixture, for the parity test's set arithmetic.
FIXTURE_ONLY = ("isdecimal",)
# In tables.rs: `unicodedata.category(c) == "Mn"`, the marks `strip_marks` drops.
TABLE_PREDICATES = PREDICATES + ("is_mn", "nonprintable")


def casefold_table() -> list[list]:
    """Every code point whose `str.casefold()` is not itself: [cp, folded]."""
    out = []
    for cp in range(sys.maxunicode + 1):
        c = chr(cp)
        f = c.casefold()
        if f != c:
            out.append([cp, f])
    return out


def nonprintable_ranges() -> list[list[int]]:
    """The code points where `str.isprintable()` is false for one character
    (categories Cc, Cf, Cs, Co, Cn, Zl, Zp; the space U+0020 is printable)."""
    out: list[list[int]] = []
    start: int | None = None
    for cp in range(sys.maxunicode + 1):
        bad = not chr(cp).isprintable()
        if bad and start is None:
            start = cp
        elif not bad and start is not None:
            out.append([start, cp - 1])
            start = None
    if start is not None:
        out.append([start, sys.maxunicode])
    return out


def digit_values() -> list[list[int]]:
    """Every code point with a decimal digit value: [cp, value] (`int()` reads them)."""
    return [[cp, unicodedata.digit(chr(cp))] for cp in range(sys.maxunicode + 1) if chr(cp).isdecimal()]


def normalization_changes(form: str) -> list[list]:
    """Every code point that `unicodedata.normalize(form)` changes: [cp, result]."""
    out = []
    for cp in range(sys.maxunicode + 1):
        c = chr(cp)
        n = unicodedata.normalize(form, c)
        if n != c:
            out.append([cp, n])
    return out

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

/// `str.casefold()` of one character: the code points Python's full case
/// folding maps it to when that is not itself ({count} mappings, sorted).
#[rustfmt::skip]
pub const CASEFOLD: &[(u32, &str)] = &[{entries}];

static CASEFOLD_PARSED: OnceLock<Vec<(u32, String)>> = OnceLock::new();

/// `str.casefold()`.
pub fn casefold(s: &str) -> String {
    let table = CASEFOLD_PARSED.get_or_init(|| CASEFOLD.iter().map(|(c, f)| (*c, f.to_string())).collect());
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match table.binary_search_by_key(&(c as u32), |(k, _)| *k) {
            Ok(i) => out.push_str(&table[i].1),
            Err(_) => out.push(c),
        }
    }
    out
}

/// `unicodedata.digit(c)`: the decimal value of a digit, when it is one
/// ({ndigits} code points, sorted). `int()` reads them all.
#[rustfmt::skip]
pub const DIGIT_VALUES: &[(u32, u8)] = &[{digits}];

/// The decimal value of a digit code point.
pub fn digit_value(c: char) -> Option<u8> {
    let cp = c as u32;
    DIGIT_VALUES
        .binary_search_by_key(&cp, |(k, _)| *k)
        .ok()
        .map(|i| DIGIT_VALUES[i].1)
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

ONE_TABLE = '''/// {doc}: {count} ranges.
#[rustfmt::skip]
pub const {const}: &str = "{compact}";

static {const}_PARSED: OnceLock<Vec<(u32, u32)>> = OnceLock::new();

/// {doc2}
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


def mn_ranges() -> list[list[int]]:
    """`unicodedata.category(c) == "Mn"`: the nonspacing marks, as ranges."""
    out: list[list[int]] = []
    start: int | None = None
    for cp in range(sys.maxunicode + 1):
        holds = unicodedata.category(chr(cp)) == "Mn"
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
    tables["is_mn"] = mn_ranges()
    tables["nonprintable"] = nonprintable_ranges()
    # The digits Python reads that are not decimal digits (Nd): superscripts,
    # subscripts and the like (Numeric_Type Digit), for the parity test.
    extra = [cp for cp in range(sys.maxunicode + 1) if chr(cp).isdigit() and not chr(cp).isdecimal()]
    cases = {
        "python": sys.version.split()[0],
        "ranges": tables,
        "digit_not_decimal": extra,
        "casefold": casefold_table(),
        "digit_values": digit_values(),
        "nfc": normalization_changes("NFC"),
        "nfd": normalization_changes("NFD"),
        "nfkc": normalization_changes("NFKC"),
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
    blocks = []
    for pred in TABLE_PREDICATES:
        compact = ",".join(f"{a:X}" if a == b else f"{a:X}-{b:X}" for a, b in tables[pred])
        block = ONE_TABLE
        if pred in PREDICATES:
            doc, doc2 = f"`str.{pred}()`", f"`str.{pred}()` over Python's own table."
        elif pred == "nonprintable":
            doc, doc2 = "Where `str.isprintable()` is false for one character", "A code point `str.isprintable()` reads as not printable, over Python\'s own table."
        else:
            doc, doc2 = '`unicodedata.category(c) == "Mn"`', "A nonspacing mark (category Mn), over Python\'s own table."
        for key, value in (("pred", pred), ("const", pred.upper()), ("compact", compact), ("count", str(len(tables[pred]))), ("doc", doc), ("doc2", doc2)):
            block = block.replace("{" + key + "}", value)
        blocks.append(block)
    cf = ",".join(f'({cp:#x},"{folded}")' for cp, folded in cases["casefold"])
    digits = ",".join(f'({cp:#x},{v})' for cp, v in cases["digit_values"])
    text = (
        TABLES_RS.replace("{tables}", "".join(blocks))
        .replace("{count}", str(len(cases["casefold"])))
        .replace("{entries}", cf)
        .replace("{ndigits}", str(len(cases["digit_values"])))
        .replace("{digits}", digits)
    )
    RS.write_text(text)
    print(
        f"wrote {OUT}: "
        + ", ".join(f"{pred} {len(tables[pred])} ranges" for pred in TABLE_PREDICATES + FIXTURE_ONLY)
        + f"; casefold {len(cases['casefold'])} mappings, NFC {len(cases['nfc'])}, NFD {len(cases['nfd'])}, NFKC {len(cases['nfkc'])} changes"
        + f", {len(extra)} digit-not-decimal code points; and {RS}"
    )


if __name__ == "__main__":
    main()
