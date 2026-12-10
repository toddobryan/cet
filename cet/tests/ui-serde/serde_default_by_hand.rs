//! A `#[serde(default)]` on a field, beside the macro (REF_AND_REPR_DECISIONS.md,
//! K): the macro writes it from `#[facet(default)]`. At the `default` key.
use facet::Facet;
use serde::Deserialize;

#[cet::serde]
#[derive(Facet, Deserialize)]
struct Settings {
    #[serde(default)]
    dark_mode: bool,
}

fn main() {}
