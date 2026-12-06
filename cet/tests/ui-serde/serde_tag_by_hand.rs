//! A `#[serde(tag)]` beside the macro, with no facet `tag` at all: still
//! refused, since the representation is written in facet's attributes only
//! (REF_AND_REPR_DECISIONS.md, J). At the `tag` key:
//!
//! "`#[cet::serde]` writes serde's `tag` from `#[facet(tag)]`; remove it from
//! `#[serde(…)]` and write it only in `#[facet(…)]`"
use facet::Facet;
use serde::Serialize;

#[cet::serde]
#[derive(Facet, Serialize)]
#[serde(tag = "type")]
#[repr(u8)]
enum Group {
    BigIdea { idea: u8 },
}

fn main() {}
