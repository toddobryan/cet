//! A model holding a `Password` that derives `Serialize`: refused, since a
//! `Password` is read and never written (REF_AND_REPR_DECISIONS.md, E).
use cet::Password;
use serde::Serialize;

#[derive(Serialize)]
struct SignUp {
    password: Password,
}

fn main() {}
