//! `computed` on a type with no `Default`, at the field's type.
use facet::Facet;

#[derive(Facet)]
struct Stamp(u64);

#[derive(Facet)]
struct Post {
    #[facet(cet::computed)]
    created_at: Stamp,
}

fn main() {}
