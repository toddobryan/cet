//! Reading a `Ref<T>` whose `T` is not `Facet`: refused, like every other
//! way to make a `Ref` (REF_AND_REPR_DECISIONS.md, A and E).
use cet::Ref;

struct NotFacet;

fn main() {
    let _ = serde_json::from_str::<Ref<NotFacet>>("{}");
}
