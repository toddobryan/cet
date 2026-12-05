//! `cet::min_items` on a `String`.
use facet::Facet;

#[derive(Facet)]
struct Post {
    #[facet(cet::min_items = 1)]
    tags: String,
}

fn main() {}
