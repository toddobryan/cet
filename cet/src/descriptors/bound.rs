use std::{cmp::Ordering, fmt};

use facet::Facet;
use facet_reflect::Peek;

/// A `cet::min` or `cet::max`, as the model wrote it: a value of the field's
/// own type (with an `Option` peeled), compared through facet.
///
/// A reader that only compares uses [`partial_cmp`](Bound::partial_cmp). One
/// that needs the value itself (an HTML attribute, a JSON schema, a test
/// data generator) uses [`peek`](Bound::peek).
#[derive(Facet, Clone, Copy)]
pub struct Bound {
    // A trait object, so that `Bound` has one shape whatever type the bound
    // is, and the reader can read it back with the safe, shape-checked
    // `Attr::get_as::<Bound>()`. No `unsafe` anywhere (decision N).
    #[facet(opaque)]
    inner: &'static dyn ErasedBound,
}

impl Bound {
    /// Called by `__attr!` with a `TypedBound` it built in a `const`.
    #[doc(hidden)]
    pub const fn __new(inner: &'static dyn ErasedBound) -> Self {
        Self { inner }
    }

    /// The bound's value.
    pub fn peek(&self) -> Peek<'static, 'static> {
        let inner: &'static dyn ErasedBound = self.inner;
        inner.peek()
    }

    /// How the bound compares with `value`, read as `bound.cmp(value)`: a
    /// `min` is broken by a value it is `Greater` than, a `max` by one it is
    /// `Less` than. `None` when the two have no order, as with a NaN.
    ///
    /// # Panics
    ///
    /// When `value` is not of the bound's type. The usual cause is passing
    /// an optional field's `Option` where the value inside it belongs: a
    /// bound on an `Option<u32>` is a `u32` (decision C), and an empty value
    /// has nothing to compare.
    pub fn partial_cmp(&self, value: Peek<'_, '_>) -> Option<Ordering> {
        self.inner.partial_cmp(value)
    }
}

impl fmt::Debug for Bound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bound({:?})", self.peek())
    }
}

/// The typed side of a [`Bound`]. Public only because `__attr!`'s expansion,
/// in the model's crate, names it. `Sync` because `facet::Attr::new` needs
/// its payload to be.
#[doc(hidden)]
pub trait ErasedBound: Sync {
    fn peek(&self) -> Peek<'_, 'static>;
    fn partial_cmp(&self, value: Peek<'_, '_>) -> Option<Ordering>;
}

/// A bound of type `B`, built by `__attr!` in a `const` and stored behind
/// `&'static dyn ErasedBound`.
#[doc(hidden)]
#[derive(Debug)]
pub struct TypedBound<B>(pub B);

impl<B> ErasedBound for TypedBound<B>
where
    B: for<'f> Facet<'f> + PartialOrd + Sync,
{
    fn peek(&self) -> Peek<'_, 'static> {
        Peek::new(&self.0)
    }

    fn partial_cmp(&self, value: Peek<'_, '_>) -> Option<Ordering> {
        // `Peek::get` checks the value's shape is `B`'s: where a wrong value
        // (an `Option`, a `u64` for a `u32`) is caught.
        let value = value.get::<B>().unwrap_or_else(|_| {
            panic!(
                "a `cet` bound of type `{}` was compared with a value of type `{}`; \
                 on an optional field, compare the value inside the `Option`",
                B::SHAPE,
                value.shape(),
            )
        });
        self.0.partial_cmp(value)
    }
}
