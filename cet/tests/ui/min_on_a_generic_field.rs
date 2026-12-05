//! `min` on a `Vec<T>` in a generic struct that is never used: refused anyway.
use facet::Facet;

#[derive(Facet)]
struct Page<T> {
    #[facet(cet::min = 1)]
    items: Vec<T>,
}

fn main() {}
