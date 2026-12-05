//! `cet::max_length` on a `u32`: the kind, at the field's type.
use facet::Facet;

#[derive(Facet)]
struct Item {
    #[facet(cet::max_length = 3)]
    count: u32,
}

fn main() {}
