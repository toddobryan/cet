//! Shared by the tests that compare a model's serde form with its facet
//! form: `facet_and_serde_agree.rs` and `serde_macro.rs`.

use std::fmt::Debug;

use facet::Facet;
use googletest::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// `value` is written alike by serde (`serde_json`) and by facet
/// (`facet_json`), and each reads back what the other wrote.
///
/// Called from a `#[gtest]`, so a mismatch is reported with the rest of the
/// test's failures, naming the model.
#[allow(unreachable_pub)]
pub fn agree<T>(value: &T)
where
    T: for<'f> Facet<'f> + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let by_serde = serde_json::to_value(value).unwrap();
    let by_facet: serde_json::Value =
        serde_json::from_str(&facet_json::to_string(value).unwrap()).unwrap();
    expect_that!(by_serde, eq(&by_facet), "{value:?}: serde, then facet");

    // Not unwrapped: a read that fails is one more difference to report,
    // alongside the others, not a panic that hides them.
    let read_by_serde = serde_json::from_value::<T>(by_facet.clone());
    expect_that!(
        read_by_serde.map_err(|e| e.to_string()),
        ok(eq(value)),
        "{value:?}: serde reading facet's {by_facet}"
    );
    let read_by_facet = facet_json::from_str::<T>(&by_serde.to_string());
    expect_that!(
        read_by_facet.map_err(|e| e.to_string()),
        ok(eq(value)),
        "{value:?}: facet reading serde's {by_serde}"
    );
}
