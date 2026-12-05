//! `0` on an `f64` is refused like any `let x: f64 = 0;`: write `0.0`.
use facet::Facet;

#[derive(Facet)]
struct Feedback {
    #[facet(cet::min = 0)]
    hours: f64,
}

fn main() {}
