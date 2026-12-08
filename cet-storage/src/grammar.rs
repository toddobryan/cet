//! The grammar: what facet's derive calls for every `#[facet(cet_storage::…)]`.
//!
//! For `#[facet(cet_storage::unique)]` on `code: String`, the derive calls
//! `cet_storage::__attr!(@ns { cet_storage } unique { code : String })`,
//! with `@const` in front when the struct has type or const parameters. On
//! the struct itself, `#[facet(cet_storage::unique_together(a, b))]` arrives
//! as `unique_together { | a, b }`. The macro returns a `facet::Attr`, whose
//! payload facet stores in the shape, where `StorageDescriptor` reads it back.
//!
//! The derive writes the path as the dev did, so with `use cet_storage as
//! ds;` it calls `ds::__attr!(@ns { ds } …)`. The namespace a reader filters
//! on is not that one but the one each arm writes into the `Attr`, always
//! `"cet_storage"`, so the keys are found whatever the crate is called in
//! the model (`CET_STORAGE_DECISIONS.md`, trap 1). An arm that wrote `"cet"`
//! would hide its key from `StorageDescriptor` and show it to `cet`'s reader.
//!
//! Every misuse that can be refused while the model compiles is, at the token
//! at fault, through `cet`'s `__error!`. A key written twice, which no
//! expansion can see, is refused when the model is read.

/// Called by facet's derive for every `#[facet(cet_storage::…)]`. Never
/// called by hand.
#[doc(hidden)]
#[macro_export]
macro_rules! __attr {
    // `$key` is passed twice: once to be matched, once for its span, which
    // the matching arm cannot capture. No key here cares whether the struct
    // is generic, so `@const` is dropped.
    (@const @ns { $ns:path } $key:ident $($body:tt)*) => {
        $crate::__storage_key!($key $key $($body)*)
    };
    (@ns { $ns:path } $key:ident $($body:tt)*) => {
        $crate::__storage_key!($key $key $($body)*)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __storage_key {
    // ----- On the struct -------------------------------------------------

    // Two names or more. Each is checked to be a field with `offset_of!`,
    // which is rustc's own "no field `nme` on type `User`" at the name, with
    // its suggestion. `Self` is the model, whichever crate this expands in.
    // The pattern binds every name once, so a name given twice is rustc's
    // "identifier `a` is bound more than once" at the second.
    ($k:ident unique_together { | $first:ident, $($rest:ident),+ $(,)? }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet_storage"), "unique_together", &const {
            let _ = ::core::mem::offset_of!(Self, $first);
            $( let _ = ::core::mem::offset_of!(Self, $rest); )+
            #[allow(unused_variables)]
            let ($first, $($rest,)+) = ((), $( $crate::__storage_unit!($rest), )+);
            $crate::__private::Fields(&[
                ::core::stringify!($first), $( ::core::stringify!($rest), )+
            ])
        })
    };
    ($k:ident unique_together { | $only:ident $(,)? }) => {
        $crate::__error!($only "`cet_storage::unique_together` needs at least two fields; for one field, put `cet_storage::unique` on it")
    };
    ($k:ident unique_together { $(|)? }) => {
        $crate::__error!($k "`cet_storage::unique_together` needs the fields it covers: `cet_storage::unique_together(a, b)`")
    };
    ($k:ident unique_together { $f:tt : $ty:ty $(| $($v:tt)*)? }) => {
        $crate::__error!($k "`cet_storage::unique_together` goes on the struct, naming the fields: `#[facet(cet_storage::unique_together(a, b))]`")
    };

    // ----- Flags on a field ----------------------------------------------

    ($k:ident unique { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet_storage"), "unique", &())
    };
    ($k:ident readonly { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet_storage"), "readonly", &())
    };
    // A computed field needs a `Default`, a placeholder for whoever builds
    // the model before the value exists.
    ($k:ident computed { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet_storage"), "computed", &const {
            $crate::__private::computed::<$ty>();
        })
    };
    ($k:ident unique { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet_storage::unique` is a flag and takes no value: write `cet_storage::unique`")
    };
    ($k:ident readonly { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet_storage::readonly` is a flag and takes no value: write `cet_storage::readonly`")
    };
    ($k:ident computed { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet_storage::computed` is a flag and takes no value: write `cet_storage::computed`")
    };

    // ----- A field's key on a struct, an enum or a variant ---------------

    ($k:ident unique { $(| $($v:tt)*)? }) => {
        $crate::__storage_key!(@on_a_type $k)
    };
    ($k:ident readonly { $(| $($v:tt)*)? }) => {
        $crate::__storage_key!(@on_a_type $k)
    };
    ($k:ident computed { $(| $($v:tt)*)? }) => {
        $crate::__storage_key!(@on_a_type $k)
    };
    (@on_a_type $k:ident) => {
        $crate::__error!($k "this `cet_storage` key goes on a field, not on a struct, an enum or a variant")
    };

    // ----- Anything else -------------------------------------------------

    ($k:ident $($rest:tt)*) => {
        $crate::__error!($k "unknown `cet_storage` key; on a field: `unique`, `readonly`, `computed`; on a struct: `unique_together`")
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __storage_unit {
    ($name:ident) => {
        ()
    };
}
