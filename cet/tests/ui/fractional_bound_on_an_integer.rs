//! `0.5` on a `u32`, at the value.
use facet::Facet;

#[derive(Facet)]
struct Order {
    #[facet(cet::min = 0.5)]
    quantity: u32,
}

fn main() {}
