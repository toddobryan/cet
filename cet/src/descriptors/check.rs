use std::{fmt, marker::PhantomData};

use facet::{Facet, Shape};
use facet_reflect::Peek;

/// A `cet::check = f`: the model's own rule for a field, a function
/// `fn(&A) -> Result<(), String>` whose `Err` text is the message.
///
/// What `A` may be, for a field of type `F`:
///
/// 1. `F` itself.
/// 2. On an `Option<T>`, `T`: the function is called only when there is a
///    value, like every other constraint (decision C). Taking the `Option`
///    itself, it sees `None` too, so it can require a value.
/// 3. On a `String`, `str`; on a `Vec<T>`, `[T]` (and the same inside an
///    `Option`). clippy's default `ptr_arg` lint flags a function taking
///    `&String` or `&Vec<T>`, so a check need not.
#[derive(Facet, Clone, Copy)]
pub struct Check {
    // A trait object for the same reason as `Bound`'s: one shape, read back
    // safely, no `unsafe`.
    #[facet(opaque)]
    inner: &'static dyn ErasedCheck,
}

impl Check {
    /// Called by `__attr!` with a `TypedCheck` it built in a `const`.
    #[doc(hidden)]
    pub const fn __new(inner: &'static dyn ErasedCheck) -> Self {
        Self { inner }
    }

    /// Runs the check on the field's value, `Option` and all: `Ok(())`
    /// without calling the function for an empty `Option`, when the function
    /// takes the type inside it.
    ///
    /// # Panics
    ///
    /// When `value` is not of the field's type: a reader passing another
    /// field's value, or the value inside an `Option` field.
    pub fn call(&self, value: Peek<'_, '_>) -> Result<(), String> {
        self.inner.call(value)
    }

    /// The field's type, which [`call`](Check::call) takes.
    pub fn field_type(&self) -> &'static Shape {
        self.inner.field_type()
    }
}

impl fmt::Debug for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Check(on {})", self.field_type())
    }
}

/// The typed side of a [`Check`]. Public only because `__attr!`'s expansion,
/// in the model's crate, names it.
#[doc(hidden)]
pub trait ErasedCheck: Sync {
    fn call(&self, value: Peek<'_, '_>) -> Result<(), String>;
    fn field_type(&self) -> &'static Shape;
}

/// The model's function, for a field of type `F`, taking `&A`. Built by
/// `__attr!` in a `const`, through [`typed_check`].
#[doc(hidden)]
pub struct TypedCheck<F: 'static, A: ?Sized + 'static> {
    check: fn(&A) -> Result<(), String>,
    field: PhantomData<fn() -> F>,
}

impl<F, A: ?Sized> fmt::Debug for TypedCheck<F, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TypedCheck")
    }
}

impl<F, A> ErasedCheck for TypedCheck<F, A>
where
    F: for<'f> Facet<'f> + CheckArg<A> + 'static,
    A: ?Sized + 'static,
{
    fn call(&self, value: Peek<'_, '_>) -> Result<(), String> {
        // `Peek::get` checks the value's shape is the field's.
        let field = value.get::<F>().unwrap_or_else(|_| {
            panic!(
                "a `cet` check on a field of type `{}` was called with a value of type `{}`",
                F::SHAPE,
                value.shape(),
            )
        });
        match field.arg() {
            Some(arg) => (self.check)(arg),
            None => Ok(()),
        }
    }

    fn field_type(&self) -> &'static Shape {
        F::SHAPE
    }
}

/// What a `check` on a field of type `Self` may take, and how the field's
/// value lends it: `None` for an empty `Option` whose function takes the
/// type inside it, which is then not called.
///
/// No two impls overlap: their `(Self, A)` pairs never unify.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`cet::check` on a `{Self}` field cannot take `&{A}`",
    note = "it takes `&{Self}`; on an `Option<T>`, `&T`; on a `String`, `&str`; on a `Vec<T>`, `&[T]`"
)]
pub trait CheckArg<A: ?Sized> {
    fn arg(&self) -> Option<&A>;
}

impl<T> CheckArg<T> for T {
    fn arg(&self) -> Option<&T> {
        Some(self)
    }
}

impl<T> CheckArg<T> for Option<T> {
    fn arg(&self) -> Option<&T> {
        self.as_ref()
    }
}

impl CheckArg<str> for String {
    fn arg(&self) -> Option<&str> {
        Some(self)
    }
}

impl CheckArg<str> for Option<String> {
    fn arg(&self) -> Option<&str> {
        self.as_deref()
    }
}

impl<T> CheckArg<[T]> for Vec<T> {
    fn arg(&self) -> Option<&[T]> {
        Some(self)
    }
}

impl<T> CheckArg<[T]> for Option<Vec<T>> {
    fn arg(&self) -> Option<&[T]> {
        self.as_deref()
    }
}

/// `__attr!` calls it with the field's type as `F` and `_` as `A`, so `A` is
/// read off the function, and `CheckArg` ties it to the field.
#[doc(hidden)]
pub const fn typed_check<F, A>(check: fn(&A) -> Result<(), String>) -> TypedCheck<F, A>
where
    F: CheckArg<A>,
    A: ?Sized,
{
    TypedCheck {
        check,
        field: PhantomData,
    }
}
