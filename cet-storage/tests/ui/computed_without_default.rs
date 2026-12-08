//! `computed` on a type with no `Default`, at the field's type:
//!
//! ```text
//! `cet_storage::computed` needs a placeholder value, and `Stamp` does not implement `Default`
//! ```
//!
//! with the note "a computed field is filled in after the model is built, so
//! whoever builds it first needs a value to start from".
use facet::Facet;

#[derive(Facet)]
struct Stamp(u64);

#[derive(Facet)]
struct Post {
    #[facet(cet_storage::computed)]
    created_at: Stamp,
}

fn main() {}
