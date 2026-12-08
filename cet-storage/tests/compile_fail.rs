//! Compile-fail tests for `cet-storage`'s grammar: each `tests/ui/*.rs` is
//! a model with one misuse, and its `.stderr` pins rustc's output, span
//! included. Every error must point at the token at fault (the key, the
//! value, or the field's type) and say what to write instead. Each case's
//! doc comment says the message it expects, for the case without a golden.
//!
//! No model here is ever used (`fn main() {}`): every misuse is refused while
//! the model compiles.
//!
//! To regenerate after an intentional change:
//!
//! ```text
//! TRYBUILD=overwrite cargo test -p cet-storage --test compile_fail
//! ```
//!
//! then read the diff before committing.

#[test]
fn ui() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
