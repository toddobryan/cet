//! Reading a model's constraints back: [`Descriptor`].
mod bound;
mod check;
mod descriptor;

pub use bound::Bound;
pub use check::Check;
pub use descriptor::{Constraints, Descriptor, DescriptorError, Problem};

// Named by `__attr!` through `cet::__private`.
pub use bound::{ErasedBound, TypedBound};
pub use check::{ErasedCheck, TypedCheck, typed_check};
