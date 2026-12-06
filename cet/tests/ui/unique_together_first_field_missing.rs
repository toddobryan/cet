//! `unique_together` whose FIRST field the struct does not have: the first
//! is checked as well as the rest, by rustc's own error at the name.
use facet::Facet;

#[derive(Facet)]
#[facet(cet::unique_together(nmae, number))]
struct Unit {
    name: String,
    number: u32,
}

fn main() {}
