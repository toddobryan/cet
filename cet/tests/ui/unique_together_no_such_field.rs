//! `unique_together` naming a field the struct does not have: rustc's own error at the name, with its suggestion.
use facet::Facet;

#[derive(Facet)]
#[facet(cet::unique_together(name, nmber))]
struct Unit {
    name: String,
    number: u32,
}

fn main() {}
