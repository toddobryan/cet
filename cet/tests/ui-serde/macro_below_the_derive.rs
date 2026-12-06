//! `#[cet::serde]` below the `#[derive]` that names serde: by then serde's
//! derive has run without the attributes the macro adds, so the output would
//! be silently wrong (REF_AND_REPR_DECISIONS.md, I; box 1, finding 5).
//! Refused, at the macro:
//!
//! "`#[cet::serde]` must be written above the `#[derive(…)]` that names
//! `Serialize` or `Deserialize`; it sees no such derive below it"
use facet::Facet;
use serde::Serialize;

#[derive(Facet, Serialize)]
#[cet::serde]
#[facet(rename_all = "snake_case")]
#[repr(u8)]
enum Group {
    BigIdea,
}

fn main() {}
