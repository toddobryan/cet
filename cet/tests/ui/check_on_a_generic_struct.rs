//! `check` on a generic struct (decision G), at the key.
use facet::Facet;

fn some(items: &Vec<String>) -> Result<(), String> {
    if items.is_empty() { Err("at least one".into()) } else { Ok(()) }
}

#[derive(Facet)]
struct Page<T> {
    #[facet(cet::check = some)]
    names: Vec<String>,
    items: Vec<T>,
}

fn main() {}
