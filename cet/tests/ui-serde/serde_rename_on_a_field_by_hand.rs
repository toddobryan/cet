//! A `#[serde(rename)]` on a field, beside the macro (REF_AND_REPR_DECISIONS.md,
//! J). At the `rename` key:
//!
//! "`#[cet::serde]` writes serde's `rename` from `#[facet(rename)]`; remove it
//! from `#[serde(…)]` and write it only in `#[facet(…)]`"
use facet::Facet;
use serde::Serialize;

#[cet::serde]
#[derive(Facet, Serialize)]
struct Student {
    #[serde(rename = "ID")]
    school_id: u32,
}

fn main() {}
