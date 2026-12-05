//! A length is a `usize`.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::max_length = -1)]
    name: String,
}

fn main() {}
