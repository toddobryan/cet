//! A pattern that is not a literal cannot be checked, at the value.
use facet::Facet;

const PATTERN: &str = "[a-z]+";

#[derive(Facet)]
struct User {
    #[facet(cet::pattern = PATTERN)]
    username: String,
}

fn main() {}
