//! An ordered type of your own that is not `PartialOrd`.
use facet::Facet;

#[derive(Facet)]
struct Minutes(u32);

impl cet::Constrained for Minutes {
    type Kind = cet::kind::Ordered;
    type Value = Self;
}

#[derive(Facet)]
struct Quiz {
    #[facet(cet::max = Minutes(90))]
    time_limit: Minutes,
}

fn main() {}
