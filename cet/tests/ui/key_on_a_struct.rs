//! A field's key on a struct (decision D), at the key.
use facet::Facet;

#[derive(Facet)]
#[facet(cet::max_length = 40)]
struct Tag(String);

fn main() {}
