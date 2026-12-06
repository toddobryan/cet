//! A model field `Ref<T>` whose `T` is not `Facet`: refused by the model's
//! own derive, since `Ref<T>` is `Facet` only when `T` is.
use cet::Ref;
use facet::Facet;

struct NotFacet;

#[derive(Facet)]
struct Model {
    other: Ref<NotFacet>,
}

fn main() {}
