//! Every code point, every predicate: the Rust `isdigit`, `isalpha`, `isalnum`,
//! `isupper` and `islower` against the ranges Python reports (with `isdecimal`
//! for the digit arithmetic)
//! (`rust/oracles/tools/pytext_gen_fixture.py` writes the fixture).

use freefall_pytext::unicodedata::{is_mn, nfc, nfd, nfkc};
use freefall_pytext::{
    casefold, digit_value, holds, int_of_digits, is_alnum, is_alpha, is_digit, is_lower,
    is_printable, is_upper,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Table = Vec<(u32, u32)>;

fn fixture() -> Value {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/str_predicates.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn ranges(f: &Value, pred: &str) -> Table {
    f["ranges"][pred]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r[0].as_u64().unwrap() as u32, r[1].as_u64().unwrap() as u32))
        .collect()
}

fn code_points() -> impl Iterator<Item = char> {
    (0u32..=0x10FFFF).filter_map(char::from_u32)
}

#[test]
fn every_code_point_matches_python() {
    let f = fixture();
    let digit = ranges(&f, "isdigit");
    let alpha = ranges(&f, "isalpha");
    let alnum = ranges(&f, "isalnum");
    let upper = ranges(&f, "isupper");
    let lower = ranges(&f, "islower");
    assert!(
        digit.len() > 80 && alpha.len() > 600 && upper.len() > 600 && lower.len() > 600,
        "the fixture shrank"
    );
    let mut mismatches = 0;
    for c in code_points() {
        let cp = c as u32;
        for (pred, got, want) in [
            ("isdigit", is_digit(c), holds(&digit, cp)),
            ("isalpha", is_alpha(c), holds(&alpha, cp)),
            ("isalnum", is_alnum(c), holds(&alnum, cp)),
            ("isupper", is_upper(c), holds(&upper, cp)),
            ("islower", is_lower(c), holds(&lower, cp)),
        ] {
            if got != want {
                mismatches += 1;
                if mismatches <= 20 {
                    eprintln!("U+{cp:04X} {pred}: rust {got}, python {want}");
                }
            }
        }
    }
    assert_eq!(
        mismatches, 0,
        "{mismatches} predicate mismatches over the code point space"
    );
}

#[test]
fn digit_not_decimal_table_is_pythons() {
    let f = fixture();
    let want: BTreeSet<u32> = f["digit_not_decimal"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as u32)
        .collect();
    // Python: isdigit() and not isdecimal(). The decimal ranges are Python's
    // own (`isdecimal` in the fixture), the digit test the port's.
    let decimal = ranges(&f, "isdecimal");
    let got: BTreeSet<u32> = code_points()
        .filter(|&c| is_digit(c) && !holds(&decimal, c as u32))
        .map(|c| c as u32)
        .collect();
    assert_eq!(want.len(), 128);
    assert_eq!(got, want);
}

fn changes(f: &Value, key: &str) -> Vec<(u32, String)> {
    f[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r[0].as_u64().unwrap() as u32,
                r[1].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// Over every code point: the function equals the fixture's mapping where the
/// fixture has one, and the code point itself where it has none.
fn check_all(f: &Value, key: &str, what: &str, mut fun: impl FnMut(char) -> String) {
    let table: BTreeMap<u32, String> = changes(f, key).into_iter().collect();
    let mut mismatches = 0;
    for c in code_points() {
        let got = fun(c);
        let cp = c as u32;
        let want = table.get(&cp).cloned().unwrap_or_else(|| c.to_string());
        if got != want {
            mismatches += 1;
            if mismatches <= 15 {
                eprintln!("U+{cp:04X} {what}: rust {got:?}, python {want:?}");
            }
        }
    }
    assert_eq!(
        mismatches, 0,
        "{mismatches} {what} mismatches over the code point space"
    );
}

#[test]
fn every_code_point_casefolds_like_python() {
    check_all(&fixture(), "casefold", "casefold", |c| {
        casefold(&c.to_string())
    });
}

#[test]
fn every_code_point_normalizes_like_python() {
    let f = fixture();
    check_all(&f, "nfc", "NFC", |c| nfc(&c.to_string()));
    check_all(&f, "nfd", "NFD", |c| nfd(&c.to_string()));
    check_all(&f, "nfkc", "NFKC", |c| nfkc(&c.to_string()));
}

#[test]
fn mn_table_is_pythons() {
    let f = fixture();
    let want: BTreeSet<u32> = ranges(&f, "is_mn")
        .iter()
        .flat_map(|(a, b)| *a..=*b)
        .collect();
    let got: BTreeSet<u32> = code_points()
        .filter(|&c| is_mn(c))
        .map(|c| c as u32)
        .collect();
    assert_eq!(got, want);
}

#[test]
fn printable_table_is_pythons() {
    let f = fixture();
    // The table holds the surrogates too (Cs); a Rust `char` never does.
    let want: BTreeSet<u32> = ranges(&f, "nonprintable")
        .iter()
        .flat_map(|(a, b)| *a..=*b)
        .filter(|cp| !matches!(cp, 0xD800..=0xDFFF))
        .collect();
    let got: BTreeSet<u32> = code_points()
        .filter(|&c| !is_printable(c))
        .map(|c| c as u32)
        .collect();
    assert_eq!(got, want);
}

#[test]
fn digit_values_are_pythons() {
    let f = fixture();
    let table: Vec<(u32, u8)> = f["digit_values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r[0].as_u64().unwrap() as u32, r[1].as_u64().unwrap() as u8))
        .collect();
    let got: Vec<(u32, u8)> = code_points()
        .filter_map(|c| digit_value(c).map(|d| (c as u32, d)))
        .collect();
    assert_eq!(got, table);
    assert_eq!(int_of_digits("٣"), Some(3));
    assert_eq!(int_of_digits("１２"), Some(12));
    assert_eq!(int_of_digits(""), None);
    assert_eq!(int_of_digits("12a"), None);
}
