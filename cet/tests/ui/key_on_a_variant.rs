//! A field's key on an enum variant, at the key.
use facet::Facet;

#[derive(Facet)]
#[repr(u8)]
enum Section {
    #[facet(cet::unique)]
    Drawn { how_many: u8 },
}

fn main() {}
