//! `#[facet(default)]` on a struct whose `Default` is written by hand
//! (REF_AND_REPR_DECISIONS.md, L): a missing field gets its type's
//! `Default`, never the hand-written value, so it is refused, at the key.
use facet::Facet;
use serde::Deserialize;

#[cet::serde]
#[derive(Facet, Deserialize)]
#[facet(default)]
struct Settings {
    rounds: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { rounds: 3 }
    }
}

fn main() {}
