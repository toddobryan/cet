//! `Ref::default` for a `T` that is not `Facet`: refused, like `new`.
use cet::Ref;

struct NotFacet;

fn main() {
    let _ = Ref::<NotFacet>::default();
}
