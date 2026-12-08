//! `unique_together` naming a field twice, at the second: rustc's own
//! "identifier `name` is bound more than once in the same pattern".
use facet::Facet;

#[derive(Facet)]
#[facet(cet_storage::unique_together(name, number, name))]
struct Unit {
    name: String,
    number: u32,
}

fn main() {}
