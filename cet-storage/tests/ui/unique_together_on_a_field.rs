//! `unique_together` on a field, at the key:
//!
//! ```text
//! `cet_storage::unique_together` goes on the struct, naming the fields: `#[facet(cet_storage::unique_together(a, b))]`
//! ```
use facet::Facet;

#[derive(Facet)]
struct Unit {
    #[facet(cet_storage::unique_together(name, number))]
    name: String,
    number: u32,
}

fn main() {}
