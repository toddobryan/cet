//! A `check` whose function takes another type, at the function.
use facet::Facet;

fn positive(n: &i64) -> Result<(), String> {
    if *n > 0 { Ok(()) } else { Err("positive, please".into()) }
}

#[derive(Facet)]
struct Order {
    #[facet(cet::check = positive)]
    quantity: u32,
}

fn main() {}
