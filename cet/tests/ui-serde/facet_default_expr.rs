//! `#[facet(default = expr)]` beside the macro (REF_AND_REPR_DECISIONS.md,
//! K): serde's `default` takes a function, not an expression. At the key.
use facet::Facet;
use serde::Deserialize;

#[cet::serde]
#[derive(Facet, Deserialize)]
struct Settings {
    #[facet(default = 3)]
    rounds: u32,
}

fn main() {}
