//! `#[cet::serde]` on something that is neither a struct nor an enum. At the
//! item:
//!
//! "`#[cet::serde]` goes on a struct or an enum"
#[cet::serde]
fn not_a_model() {}

fn main() {}
