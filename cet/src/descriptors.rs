//! Reading a model's constraints back: [`FieldDescriptor`].
mod bound;
mod check;
mod field_descriptor;

pub use bound::Bound;
pub use check::Check;
pub use field_descriptor::{Constraints, FieldDescriptor, FieldDescriptorError, Problem};

// Named by `__attr!` through `cet::__private`.
pub use bound::{ErasedBound, TypedBound};
pub use check::{ErasedCheck, TypedCheck, typed_check};
