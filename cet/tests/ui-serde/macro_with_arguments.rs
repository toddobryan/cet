//! `#[cet::serde(…)]` with arguments: it takes none, since everything it
//! needs is in `#[facet(…)]`. At the arguments:
//!
//! "`#[cet::serde]` takes no arguments; write the representation in
//! `#[facet(…)]`"
use facet::Facet;
use serde::Serialize;

#[cet::serde(rename_all = "snake_case")]
#[derive(Facet, Serialize)]
#[repr(u8)]
enum Group {
    BigIdea,
}

fn main() {}
