//! `unique_together` on a field, at the key.
use facet::Facet;

#[derive(Facet)]
struct Unit {
    #[facet(cet::unique_together(name, number))]
    name: String,
    number: u32,
}

fn main() {}
