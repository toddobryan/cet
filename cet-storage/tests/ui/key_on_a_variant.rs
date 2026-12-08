//! A field's key on an enum variant, at the key:
//!
//! ```text
//! this `cet_storage` key goes on a field, not on a struct, an enum or a variant
//! ```
use facet::Facet;

#[derive(Facet)]
#[repr(u8)]
enum Section {
    #[facet(cet_storage::unique)]
    Drawn { how_many: u8 },
}

fn main() {}
