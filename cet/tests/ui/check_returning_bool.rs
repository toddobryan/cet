//! A `check` must return `Result<(), String>`, the message being the `Err`.
use facet::Facet;

fn short(name: &String) -> bool {
    name.len() < 10
}

#[derive(Facet)]
struct User {
    #[facet(cet::check = short)]
    name: String,
}

fn main() {}
