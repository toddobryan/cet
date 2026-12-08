//! What `__attr!`'s expansion names in the model's crate. Public so that it
//! can, hidden because nothing else should.

use facet::Facet;

#[diagnostic::on_unimplemented(
    message = "`cet_storage::computed` needs a placeholder value, and `{Self}` does not implement `Default`",
    note = "a computed field is filled in after the model is built, so whoever builds it first needs a value to start from"
)]
pub trait HasDefault {}
impl<T: Default> HasDefault for T {}

/// Checked by its own call, `computed::<$ty>()`, so that the error is at the
/// field's type.
pub const fn computed<T: HasDefault>() {}

/// The fields a `unique_together` names.
#[derive(Facet, Debug, Clone, Copy)]
pub struct Fields(#[facet(opaque)] pub &'static [&'static str]);
