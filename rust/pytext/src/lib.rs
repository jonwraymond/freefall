//! Python `str` predicates that `freefall_pycompat` does not expose, exact over
//! every code point: `isdigit`, `isalpha`, `isalnum`, `isupper` and `islower`.
//!
//! Rust's `char` methods read other properties (`is_alphabetic` is the
//! Alphabetic property, with Roman numerals and marks Python does not count;
//! `is_numeric` is every number, where Python's `isdigit` leaves out the
//! fractions and circled digits), and they follow a newer Unicode than
//! Python 3.12. The brain's heuristics (`redact`'s "looks random" and "looks
//! base64") are written on Python's, so the tables are Python's own
//! (`tables.rs`, generated), not an approximation.
//!
//! `tests/fixtures/str_predicates.json` holds the same ranges for the parity
//! test, which walks every code point.

#![forbid(unsafe_code)]

mod tables;

pub use tables::holds;
pub mod unicodedata;

/// `str.isdigit()`: a decimal digit or a Numeric_Type Digit character.
pub fn is_digit(c: char) -> bool {
    tables::isdigit(c)
}

/// `str.isalpha()`: a letter (categories Lu, Ll, Lt, Lm, Lo).
pub fn is_alpha(c: char) -> bool {
    tables::isalpha(c)
}

/// `str.isalnum()`: a letter or a number (L*, Nd, Nl, No).
pub fn is_alnum(c: char) -> bool {
    tables::isalnum(c)
}

/// `str.isupper()` of one character: the Uppercase property.
pub fn is_upper(c: char) -> bool {
    tables::isupper(c)
}

/// `str.islower()` of one character: the Lowercase property.
pub fn is_lower(c: char) -> bool {
    tables::islower(c)
}

/// `str.isprintable()` of one character: not a control, format, surrogate,
/// private-use, unassigned, line or paragraph separator (the space is printable).
pub fn is_printable(c: char) -> bool {
    !tables::nonprintable(c)
}

/// `str.isprintable()` of a string (true when empty).
pub fn printable(s: &str) -> bool {
    s.chars().all(is_printable)
}

/// The decimal value of a digit code point (`unicodedata.digit`).
pub fn digit_value(c: char) -> Option<u8> {
    tables::digit_value(c)
}

/// `int()` over a string of decimal digits in any script ("٣" is 3); None where
/// Python would raise ValueError.
pub fn int_of_digits(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let mut n: i64 = 0;
    for c in s.chars() {
        n = n.checked_mul(10)?.checked_add(digit_value(c)? as i64)?;
    }
    Some(n)
}

/// `str.casefold()`: full Unicode case folding (Paßwort → passwort, ß → ss),
/// where Rust's `to_lowercase` keeps ß. Python's own mappings (`tables.rs`).
pub fn casefold(s: &str) -> String {
    tables::casefold(s)
}
