//! A `rename_all` rule neither facet nor serde knows. The macro writes no
//! renames for it and lets facet's derive refuse it, at the key, with the
//! rules it knows: one error rather than two (Todd, 2026-12-06).
use facet::Facet;
use serde::Serialize;

#[cet::serde]
#[derive(Facet, Serialize)]
#[facet(rename_all = "Title Case")]
#[repr(u8)]
enum Group {
    BigIdea,
}

fn main() {}
