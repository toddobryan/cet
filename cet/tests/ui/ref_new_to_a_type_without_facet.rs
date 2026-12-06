//! `Ref::new` for a `T` that is not `Facet`: refused at `new`, since every
//! way to make a `Ref` needs `T: Facet` (REF_AND_REPR_DECISIONS.md, A and
//! finding 7).
use cet::Ref;

struct NotFacet;

fn main() {
    let _ = Ref::<NotFacet>::new("abc123");
}
