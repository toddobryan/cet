//! `unique_together` with one field: use `unique`.
use facet::Facet;

#[derive(Facet)]
#[facet(cet::unique_together(name))]
struct Unit {
    name: String,
}

fn main() {}
