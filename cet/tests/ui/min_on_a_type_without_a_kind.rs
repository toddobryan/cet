//! `cet::min` on a type that never said what kind it is: `cet`'s own message, with the impl to write.
use facet::Facet;

#[derive(Facet)]
struct Minutes(u32);

#[derive(Facet)]
struct Quiz {
    #[facet(cet::min = Minutes(5))]
    time_limit: Minutes,
}

fn main() {}
