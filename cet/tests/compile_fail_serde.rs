//! Compile-fail tests for cet's `serde` feature: each `tests/ui-serde/*.rs`
//! is one misuse, and its `.stderr` pins rustc's output, span included. Kept
//! apart from `tests/ui/` because these compile only with the feature on.
//!
//! To regenerate after an intentional change:
//!
//! ```text
//! TRYBUILD=overwrite cargo test -p cet --features serde --test compile_fail_serde
//! ```
//!
//! then read the diff before committing.
#![cfg(feature = "serde")]

#[test]
fn ui() {
    trybuild::TestCases::new().compile_fail("tests/ui-serde/*.rs");
}
