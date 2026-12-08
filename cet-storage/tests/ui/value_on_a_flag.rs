//! A flag with a value, at the value:
//!
//! ```text
//! `cet_storage::unique` is a flag and takes no value: write `cet_storage::unique`
//! ```
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet_storage::unique = true)]
    username: String,
}

fn main() {}
