//! A storage key written under `cet::`, where it was before it moved to
//! `cet-storage`: unknown, like any misspelling (CET_STORAGE_DECISIONS.md,
//! C). Pins that the old arms are gone, so the key cannot compile and then
//! be read by no one.
use facet::Facet;

#[derive(Facet)]
struct User {
    #[facet(cet::unique)]
    username: String,
}

fn main() {}
