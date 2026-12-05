//! `unique_together` naming a field twice, at the second.
use facet::Facet;

#[derive(Facet)]
#[facet(cet::unique_together(name, number, name))]
struct Unit {
    name: String,
    number: u32,
}

fn main() {}
