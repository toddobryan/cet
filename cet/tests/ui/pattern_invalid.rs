//! A regular expression that does not compile, at the literal, in `form!`'s words.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::pattern = "[a-")]
    username: String,
}

fn main() {}
