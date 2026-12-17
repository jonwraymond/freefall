//! The `unicodedata` calls the brain makes: the NFC, NFD and NFKC normal forms
//! and the Mn category, as Python's `unicodedata` has them.

#![forbid(unsafe_code)]

use unicode_normalization::UnicodeNormalization;

use crate::tables;

/// `unicodedata.normalize("NFC", s)`.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// `unicodedata.normalize("NFD", s)`.
pub fn nfd(s: &str) -> String {
    s.nfd().collect()
}

/// `unicodedata.normalize("NFKC", s)`.
pub fn nfkc(s: &str) -> String {
    s.nfkc().collect()
}

/// `unicodedata.category(c) == "Mn"`: a nonspacing mark.
pub fn is_mn(c: char) -> bool {
    tables::is_mn(c)
}
