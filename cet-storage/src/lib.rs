//! Storage keys for plain [`facet`] models, written beside
//! [`cet`](https://docs.rs/cet)'s constraints.
//!
//! `cet` says what is true of a model's data wherever it lives. The keys
//! here mean something only once the model is stored somewhere, so a model
//! that is never stored never sees them. Like `cet`'s, they name no
//! consumer: any storage layer reads them, and so does a form that edits
//! stored records.
//!
//! ```
//! use facet::Facet;
//!
//! #[derive(Facet)]
//! #[facet(cet_storage::unique_together(course, number))]
//! struct Unit {
//!     #[facet(cet_storage::unique, cet::max_length = 30)]
//!     slug: String,
//!     course: String,
//!     #[facet(cet::min = 1)]
//!     number: u32,
//!     #[facet(cet_storage::readonly, cet_storage::computed)]
//!     created_at: u64,
//! }
//!
//! let storage = cet_storage::StorageDescriptor::unique_together(Unit::SHAPE);
//! assert_eq!(storage, [["course", "number"].as_slice()]);
//! ```
//!
//! | key | on | means |
//! |---|---|---|
//! | `unique` | any field | no two records share the value |
//! | `readonly` | any field | set when the record is created, never changed |
//! | `computed` | a field whose type has a `Default` | never supplied by whoever creates the record; the `Default` stands in until it is computed |
//! | `unique_together(a, b, …)` | the struct | no two records share the combination |
//!
//! The flags take no value. A flag on a struct, an enum or a variant, a value
//! on a flag, a misspelt key, `computed` on a type with no `Default`, and a
//! `unique_together` naming fewer than two fields, a field twice or a field
//! the struct does not have, are all compile errors, at the token at fault.
//!
//! A crate may be renamed where it is used: after `use cet_storage as ds;`,
//! `#[facet(ds::unique)]` is the same key, read back the same way.
//!
//! # clippy and two `unique_together` lists
//!
//! clippy's `duplicated_attributes` lint, on by default, reads a field named
//! in two `unique_together` lists on one struct as an attribute written
//! twice, even when the lists differ, as `(row, number)` and `(row, number,
//! hall)` do. It is wrong there, and no macro can silence a lint on the
//! dev's own attribute, so allow it on the struct:
//!
//! ```
//! use facet::Facet;
//!
//! #[allow(
//!     clippy::duplicated_attributes,
//!     reason = "two `unique_together` lists share a field"
//! )]
//! #[derive(Facet)]
//! #[facet(
//!     cet_storage::unique_together(room, starts_at),
//!     cet_storage::unique_together(teacher, starts_at)
//! )]
//! struct Lesson {
//!     room: String,
//!     teacher: String,
//!     starts_at: u64,
//! }
//! ```
//!
//! A list that names the same fields as another, in any order, is a real
//! mistake, and [`StorageDescriptor::verify`] refuses it.
//!
//! A reader reads them back with [`StorageDescriptor`]. A key written twice
//! on a field is an error from [`StorageDescriptor::of`];
//! [`StorageDescriptor::verify`] finds all of a model's, a repeated
//! `unique_together` included, for a test.
mod grammar;
mod private;
mod storage_descriptor;

pub use storage_descriptor::{StorageDescriptor, StorageDescriptorError, StorageProblem};

// Reached as `$crate::__error!` from the grammar, so the model names neither
// `cet` nor `cet-macros` for it (CET_STORAGE_DECISIONS.md, A).
#[doc(hidden)]
pub use cet::__error;

/// What `__attr!`'s expansion names in the model's crate.
#[doc(hidden)]
pub mod __private {
    pub use crate::private::*;
}
