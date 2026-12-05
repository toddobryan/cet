//! A key that needs a value, written as a flag: at the key, with an example.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::max_length)]
    username: String,
}

fn main() {}
