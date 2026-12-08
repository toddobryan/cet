//! `unique_together` with one field, at the field:
//!
//! ```text
//! `cet_storage::unique_together` needs at least two fields; for one field, put `cet_storage::unique` on it
//! ```
use facet::Facet;

#[derive(Facet)]
#[facet(cet_storage::unique_together(name))]
struct Unit {
    name: String,
}

fn main() {}
