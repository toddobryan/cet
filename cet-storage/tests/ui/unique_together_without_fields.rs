//! `unique_together` with no list, at the key:
//!
//! ```text
//! `cet_storage::unique_together` needs the fields it covers: `cet_storage::unique_together(a, b)`
//! ```
//!
//! New with the move: `cet` had this arm but no case for it.
use facet::Facet;

#[derive(Facet)]
#[facet(cet_storage::unique_together)]
struct Unit {
    name: String,
    number: u32,
}

fn main() {}
