//! `cet::min` on a `String`: the kind, at the field's type.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::min = 1)]
    name: String,
}

fn main() {}
