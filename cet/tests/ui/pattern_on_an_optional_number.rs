//! `cet::pattern` on an `Option<u8>`: an `Option` has the kind of what it holds.
use facet::Facet;

#[derive(Facet)]
struct Room {
    #[facet(cet::pattern = "[0-9]+")]
    floor: Option<u8>,
}

fn main() {}
