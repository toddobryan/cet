//! A misspelt key, at the key, listing the keys there are.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::maximum = 3)]
    age: u8,
}

fn main() {}
