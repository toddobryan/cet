//! A flag with a value, at the value.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::unique = true)]
    username: String,
}

fn main() {}
