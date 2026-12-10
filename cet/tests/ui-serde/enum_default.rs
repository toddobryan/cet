//! `#[facet(default)]` on an enum (REF_AND_REPR_DECISIONS.md, L): it fills
//! in nothing, not even a variant's missing field, so it is refused, at the
//! key.
use facet::Facet;
use serde::Deserialize;

#[cet::serde]
#[derive(Facet, Deserialize, Default)]
#[facet(default)]
#[repr(u8)]
enum Solid {
    #[default]
    Dot,
    Square { side: u32, depth: u32 },
}

fn main() {}
