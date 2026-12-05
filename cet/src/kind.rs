//! What kind of value a field's type holds, which decides the constraints it
//! takes.
//!
//! Each constraint key fits one kind: `min` and `max` an [`Ordered`] value,
//! `min_length`, `max_length` and `pattern` [`Text`], and `min_items` and
//! `max_items` a [`Collection`]. A type has exactly one kind, because it has
//! at most one [`Constrained`] impl, so no field can take keys of two kinds.
//!
//! The kind is a type, not a `const`, so that a misfit is a trait error
//! rustc reports where the field's type is written, while the model is
//! type-checked, and on a generic struct whether or not the struct is ever
//! used. A `const` checked by an assert reported at `#[derive(Facet)]`, only
//! once a generic struct was used, and not at all when the value had already
//! failed to type-check (`MODEL_CONSTRAINTS_PLAN.md`, trap 5).

use std::collections::{BTreeSet, HashSet};

use crate::{Email, Password};

/// A type that takes value constraints: its kind, and the type a bound or a
/// `check` on it sees.
///
/// `cet` implements it for the standard types its readers render: the
/// integers from `i8` to `u64`, `f32` and `f64` ([`Ordered`]); `String`,
/// [`Email`] and [`Password`] ([`Text`]); `Vec`, `BTreeSet` and `HashSet`
/// ([`Collection`]); and an `Option` of any of them, which has the kind of
/// what it holds.
///
/// A type of your own opts in with one impl:
///
/// ```
/// #[derive(facet::Facet, Clone, Copy, Debug, PartialEq, PartialOrd)]
/// struct Minutes(u32);
///
/// impl cet::Constrained for Minutes {
///     type Kind = cet::kind::Ordered;
///     type Value = Self;
/// }
///
/// #[derive(facet::Facet)]
/// struct Quiz {
///     #[facet(cet::min = Minutes(5), cet::max = Minutes(90))]
///     time_limit: Minutes,
/// }
/// ```
///
/// An [`Ordered`] type's bounds are values of the type itself, so they must
/// be `const` expressions of it, as `Minutes(5)` is, and the type must be
/// `PartialOrd`. A [`Text`] or [`Collection`] type's bounds are counts.
#[diagnostic::on_unimplemented(
    message = "`{Self}` takes no value constraint: `cet` does not know whether it is a number, text or a collection",
    note = "a type of your own opts in with `impl cet::Constrained for {Self} {{ type Kind = …; type Value = Self; }}`"
)]
pub trait Constrained {
    /// [`Ordered`], [`Text`] or [`Collection`].
    type Kind: Kind;
    /// What a bound and a `check` see: the type itself, or for an `Option`,
    /// the type inside it. A constraint applies to the value when there is
    /// one, and never makes an optional field required (decision C).
    type Value;
}

/// One of the three kinds. Sealed: a new kind needs new keys, which only
/// `cet` can add.
pub trait Kind: sealed::Sealed {}

/// Numbers, and any type of your own with an order: `min`, `max`.
#[derive(Debug)]
pub struct Ordered;

/// Text: `min_length`, `max_length` (counted in characters) and `pattern`.
#[derive(Debug)]
pub struct Text;

/// Lists and sets: `min_items`, `max_items`.
#[derive(Debug)]
pub struct Collection;

impl Kind for Ordered {}
impl Kind for Text {}
impl Kind for Collection {}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Ordered {}
    impl Sealed for super::Text {}
    impl Sealed for super::Collection {}
}

macro_rules! constrained {
    ($kind:ident: $($t:ty),* $(,)?) => { $(
        impl Constrained for $t {
            type Kind = $kind;
            type Value = Self;
        }
    )* };
}

constrained!(Ordered: i8, i16, i32, i64, u8, u16, u32, u64, f32, f64);
constrained!(Text: String, Email, Password);

impl<T> Constrained for Vec<T> {
    type Kind = Collection;
    type Value = Self;
}

impl<T> Constrained for BTreeSet<T> {
    type Kind = Collection;
    type Value = Self;
}

impl<T, S> Constrained for HashSet<T, S> {
    type Kind = Collection;
    type Value = Self;
}

impl<C: Constrained> Constrained for Option<C> {
    type Kind = C::Kind;
    type Value = C::Value;
}
