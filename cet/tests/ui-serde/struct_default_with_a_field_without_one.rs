//! `#[facet(default)]` on a struct, one of whose fields' types has no
//! `Default` (REF_AND_REPR_DECISIONS.md, K): every field gets serde's
//! `default`, so serde's error, at that field's type.
use facet::Facet;
use serde::Deserialize;

#[derive(Facet, Deserialize)]
#[repr(u8)]
enum LatePolicy {
    Accept,
}

#[cet::serde]
#[derive(Facet, Deserialize)]
#[facet(default)]
struct Settings {
    rounds: u32,
    late_policy: LatePolicy,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            rounds: 1,
            late_policy: LatePolicy::Accept,
        }
    }
}

fn main() {}
