//! Real models written with `cet`'s constraints and `cet-storage`'s keys: a
//! cross-section of apcsp's ([`apcsp`]) and of formoxus's gallery
//! ([`formoxus`]).
//!
//! Each model's doc comment says where it comes from, which constraints the
//! original states today and where (a storage attribute, a `form!` entry, a
//! doc comment), and which are added only to show a key. Lines marked
//! DECISION point at a choice `cet` made that shows on that model; lines
//! marked NOT EXPRESSIBLE, at what the original says that `cet` cannot.
//!
//! `tests/models.rs` reads every model back through `cet::FieldDescriptor`
//! and `cet_storage::StorageDescriptor`, and checks each with both readers'
//! `verify`, the test an app would write.
//!
//! This crate depends on `facet`, `cet` and `cet-storage` and nothing else,
//! as a models crate does: no form library, no database.
pub mod apcsp;
pub mod formoxus;
