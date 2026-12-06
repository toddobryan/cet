//! Parsing a `Ref` to a `T` that is not `Facet`: refused, like `new`.
use cet::Ref;

struct NotFacet;

fn main() {
    let _ = "abc123".parse::<Ref<NotFacet>>();
}
