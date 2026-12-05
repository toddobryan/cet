//! A bound is the field's type: `256` does not fit a `u8`, at the value.
use facet::Facet;

#[derive(Facet)]
struct Rating {
    #[facet(cet::max = 256)]
    stars: u8,
}

fn main() {}
