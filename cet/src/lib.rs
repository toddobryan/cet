//! Value types and model constraints for plain [`facet`] models.
//!
//! A model that only derives `Facet` cannot say that a `String` is an email
//! address. A type can: `email: cet::Email` says it to every consumer of the
//! model at once, whether that is a form, a database layer or a serializer,
//! without the model depending on any of them. That is the test for a type
//! here: it means something without a form.
//!
//! The crate depends on `facet` and on as little else as it can, and each
//! type implements `Facet` itself. That is why these types live here rather
//! than in a crate of their own: a type without `Facet` cannot sit in a facet
//! model at all, and the orphan rule lets only facet or the type's own crate
//! add the impl, so an existing crate such as `email_address` cannot be used
//! as it is.
//!
//! [formoxus](https://github.com/toddobryan/formoxus) gives every type here
//! a field and a widget, so a model holding one becomes a form with nothing
//! more to write.
//!
//! # Constraints
//!
//! The rest of what is true of a model's data is written on the model, in
//! facet's attribute, under `cet::`:
//!
//! ```
//! use facet::Facet;
//!
//! fn no_spaces(name: &String) -> Result<(), String> {
//!     if name.contains(' ') { Err("no spaces, please".into()) } else { Ok(()) }
//! }
//!
//! #[derive(Facet)]
//! #[facet(cet::unique_together(course, number))]
//! struct Unit {
//!     #[facet(cet::max_length = 30, cet::check = no_spaces)]
//!     name: String,
//!     course: String,
//!     #[facet(cet::min = 1)]
//!     number: u32,
//!     #[facet(cet::min_items = 1, cet::max_items = 20)]
//!     topics: Vec<String>,
//!     #[facet(cet::readonly, cet::computed)]
//!     created_at: u64,
//! }
//! ```
//!
//! | key | on | means |
//! |---|---|---|
//! | `min`, `max` | a number, or an ordered type of your own | the value's bounds, inclusive, of the field's own type |
//! | `min_length`, `max_length` | `String`, [`Email`], [`Password`] | the length in characters |
//! | `pattern` | text | a regular expression in HTML's syntax, matching the whole value, checked when the model compiles |
//! | `min_items`, `max_items` | `Vec`, `BTreeSet`, `HashSet` | how many items |
//! | `check` | any field | `fn(&T) -> Result<(), String>`, the model's own rule; not on a generic struct |
//! | `unique` | any field | no two records share the value |
//! | `readonly` | any field | set when the record is created, never changed |
//! | `computed` | a field whose type has a `Default` | never supplied by whoever creates the record |
//! | `unique_together(a, b, …)` | the struct | no two records share the combination |
//!
//! On an `Option`, a constraint applies to the value when there is one, and
//! never makes the field required. Which keys fit which field is
//! [`Constrained`]'s business, and a key that does not fit is a compile
//! error, at the field's type. So is a misspelt key, a value on a flag, a
//! regular expression that does not compile, and a `unique_together` field
//! the struct does not have.
//!
//! A reader (formoxus, a storage layer) reads them back with [`FieldDescriptor`].
//! What cannot be refused at compile time, `min` above `max` for one, is an
//! error from [`FieldDescriptor::of`]; [`FieldDescriptor::verify`] finds all of a
//! model's, for a test.
//!
//! # References between models
//!
//! [`Ref<T>`](Ref) is a model's own id and its link to another model: a key,
//! typed by the model it names, with no database in it. A new model's id is
//! `Ref::default()`, with no key, until a storage layer saves it.
//!
//! # serde
//!
//! With the `serde` feature (off by default), [`Email`] and [`Ref`] are
//! `Serialize` and `Deserialize`, and [`Password`] is `Deserialize` only, so
//! a model holding them can cross the wire with serde. See each type for
//! its form; a `Ref`'s is only safe within one build of an app.
//!
//! The feature also brings `#[cet::serde]`, an attribute that writes
//! serde's attributes from facet's, so a model says how it is represented
//! once:
//!
//! ```
//! # #[cfg(feature = "serde")] {
//! use facet::Facet;
//! use serde::{Deserialize, Serialize};
//!
//! #[cet::serde]
//! #[derive(Facet, Serialize, Deserialize)]
//! #[facet(tag = "type", rename_all = "snake_case")]
//! #[repr(u8)]
//! enum QuestionGroup {
//!     All { questions: Vec<String> },
//!     BigIdea { idea: u8 },
//! }
//!
//! let json = serde_json::to_string(&QuestionGroup::BigIdea { idea: 5 }).unwrap();
//! assert_eq!(json, r#"{"type":"big_idea","idea":5}"#);
//! # }
//! ```
mod descriptors;
mod grammar;
pub mod kind;
mod newtypes;
mod private;

pub use descriptors::{Bound, Check, Constraints, FieldDescriptor, FieldDescriptorError, Problem};
pub use kind::Constrained;
pub use newtypes::{Email, EmailError, Password, Ref};

// The attribute macro, `#[cet::serde]`. A macro and the `serde` crate live
// in different namespaces, so this does not hide `serde::…` paths.
#[cfg(feature = "serde")]
pub use cet_serde_macros::serde;

// Reached as `$crate::__pattern!` and `$crate::__error!` from the
// constraint grammar's `__attr!`, so the model never names `cet-macros`.
#[doc(hidden)]
pub use cet_macros::{__error, __pattern};

/// What `__attr!`'s expansion names in the model's crate.
#[doc(hidden)]
pub mod __private {
    pub use crate::private::*;
}
