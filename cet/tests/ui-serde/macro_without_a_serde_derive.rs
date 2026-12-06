//! `#[cet::serde]` on a type that derives no serde trait: nothing for it to
//! do, and the same error as when it is written below the derive
//! (REF_AND_REPR_DECISIONS.md, I).
//!
//! "`#[cet::serde]` must be written above the `#[derive(…)]` that names
//! `Serialize` or `Deserialize`; it sees no such derive below it"
use facet::Facet;

#[cet::serde]
#[derive(Facet)]
#[facet(rename_all = "snake_case")]
#[repr(u8)]
enum Group {
    BigIdea,
}

fn main() {}
