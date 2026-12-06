//! A `#[serde(rename_all)]` written beside the macro: a second statement of
//! what `#[facet(rename_all)]` already says (REF_AND_REPR_DECISIONS.md, J).
//! Refused, at the `rename_all` key:
//!
//! "`#[cet::serde]` writes serde's `rename_all` from `#[facet(rename_all)]`;
//! remove it from `#[serde(…)]` and write it only in `#[facet(…)]`"
use facet::Facet;
use serde::Serialize;

#[cet::serde]
#[derive(Facet, Serialize)]
#[facet(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
enum Group {
    BigIdea,
}

fn main() {}
