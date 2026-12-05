//! What `__attr!`'s expansion names in the model's crate. Public so that it
//! can, hidden because nothing else should. Every trait here exists to turn
//! a misuse into an error with `cet`'s own words at the field's type.

use facet::Facet;

use crate::Constrained;
use crate::kind::{Collection, Ordered, Text};

pub use crate::descriptors::{ErasedBound, ErasedCheck, TypedBound, TypedCheck, typed_check};

/// A field `min` and `max` fit: one of the [`Ordered`] kind.
///
/// Checked by its own call, `ordered::<$ty>()`, so that the error is at the
/// field's type. A bound's own type comes from [`BoundOf`], which does not
/// fail when this does, so a misfit is one error, not three.
#[diagnostic::on_unimplemented(
    message = "`cet::min` and `cet::max` need a number or another ordered type, and `{Self}` is not one",
    note = "a type of your own opts in with `impl cet::Constrained for {Self} {{ type Kind = cet::kind::Ordered; type Value = Self; }}`"
)]
pub trait IsOrdered {}
impl<T: Constrained<Kind = Ordered> + ?Sized> IsOrdered for T {}

/// The type a `min` or `max` on a field of type `T` is written as, chosen by
/// the field's kind: the field's type (with an `Option` peeled) when it is
/// [`Ordered`]. For the other kinds the bound is refused by `ordered::<T>()`
/// and never stored, so its type only has to take the value without a
/// second error: an `i64`, which takes the integer almost every misplaced
/// bound is.
pub trait KindBound<T: ?Sized> {
    type Bound;
}
impl<T: Constrained + ?Sized> KindBound<T> for Ordered {
    type Bound = T::Value;
}
impl<T: ?Sized> KindBound<T> for Text {
    type Bound = i64;
}
impl<T: ?Sized> KindBound<T> for Collection {
    type Bound = i64;
}

/// See [`KindBound`].
pub type BoundOf<T> = <<T as Constrained>::Kind as KindBound<T>>::Bound;

pub const fn ordered<T: IsOrdered + ?Sized>() {}

#[diagnostic::on_unimplemented(
    message = "`cet::min_length`, `cet::max_length` and `cet::pattern` need text, and `{Self}` is not text",
    note = "a type of your own opts in with `impl cet::Constrained for {Self} {{ type Kind = cet::kind::Text; type Value = Self; }}`"
)]
pub trait IsText {}
impl<T: Constrained<Kind = Text> + ?Sized> IsText for T {}

#[diagnostic::on_unimplemented(
    message = "`cet::min_items` and `cet::max_items` need a list or a set, and `{Self}` is not one",
    note = "a type of your own opts in with `impl cet::Constrained for {Self} {{ type Kind = cet::kind::Collection; type Value = Self; }}`"
)]
pub trait IsCollection {}
impl<T: Constrained<Kind = Collection> + ?Sized> IsCollection for T {}

#[diagnostic::on_unimplemented(
    message = "`cet::computed` needs a placeholder value, and `{Self}` does not implement `Default`",
    note = "a computed field is filled in after the model is built, so whoever builds it first needs a value to start from"
)]
pub trait HasDefault {}
impl<T: Default> HasDefault for T {}

pub const fn text<T: IsText + ?Sized>() {}
pub const fn collection<T: IsCollection + ?Sized>() {}
pub const fn computed<T: HasDefault>() {}

/// A length or an item count: a `usize`, so `-1` and `2.5` are rustc's own
/// errors at the value.
pub const fn count(n: usize) -> usize {
    n
}

/// The fields a `unique_together` names.
#[derive(Facet, Debug, Clone, Copy)]
pub struct Fields(#[facet(opaque)] pub &'static [&'static str]);
