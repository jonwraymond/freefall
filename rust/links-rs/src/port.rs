//! The port of `rust/oracles/links/` lives in `freefall-links` (`rust/freefall-links`),
//! a plain library so other ports can link it without a second `_native` PyO3
//! module; the generated bindings here call into it. Recorded with rust-anything
//! in this crate (`cases.jsonl`), gated 13/13.
pub use freefall_links::*;
