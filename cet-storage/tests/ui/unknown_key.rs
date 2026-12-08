//! A misspelt key, at the key, listing the keys there are:
//!
//! ```text
//! unknown `cet_storage` key; on a field: `unique`, `readonly`, `computed`; on a struct: `unique_together`
//! ```
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet_storage::read_only)]
    joined: u64,
}

fn main() {}
