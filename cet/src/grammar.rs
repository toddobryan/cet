//! The constraint grammar: what facet's derive calls for every
//! `#[facet(cet::…)]`.
//!
//! For `#[facet(cet::min = 1)]` on `number: u32`, the derive calls
//! `cet::__attr!(@ns { cet } min { number : u32 | 1 })`, with `@const` in
//! front when the struct has type or const parameters. On the struct itself,
//! `#[facet(cet::unique_together(a, b))]` arrives as
//! `unique_together { | a, b }`. The macro returns a `facet::Attr`, whose
//! payload facet stores in the shape, where `FieldDescriptor` reads it back.
//!
//! Every misuse that can be refused while the model compiles is, at the token
//! at fault: a key at the key, a value at the value, a kind at the field's
//! type. `__error!` (in `cet-macros`) is what puts an error on a token;
//! `compile_error!` written here would point at `#[derive(Facet)]`.
//!
//! What cannot be seen here, because each key is expanded alone, is refused
//! when the model is read: a key written twice, `min` above `max`.

/// Called by facet's derive for every `#[facet(cet::…)]`. Never called by
/// hand.
#[doc(hidden)]
#[macro_export]
macro_rules! __attr {
    // `$key` is passed twice: once to be matched, once for its span, which
    // the matching arm cannot capture.
    (@const @ns { $ns:path } $key:ident $($body:tt)*) => {
        $crate::__cet_key!(generic, $key, $key $($body)*)
    };
    (@ns { $ns:path } $key:ident $($body:tt)*) => {
        $crate::__cet_key!(plain, $key, $key $($body)*)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cet_key {
    // ----- On the struct -------------------------------------------------

    // Two names or more. Each is checked to be a field with `offset_of!`,
    // which is rustc's own "no field `nme` on type `User`" at the name, with
    // its suggestion. The pattern binds every name once, so a name given
    // twice is rustc's "identifier `a` is bound more than once" at the
    // second.
    ($g:ident, $k:ident, unique_together { | $first:ident, $($rest:ident),+ $(,)? }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "unique_together", &const {
            let _ = ::core::mem::offset_of!(Self, $first);
            $( let _ = ::core::mem::offset_of!(Self, $rest); )+
            #[allow(unused_variables)]
            let ($first, $($rest,)+) = ((), $( $crate::__cet_unit!($rest), )+);
            $crate::__private::Fields(&[
                ::core::stringify!($first), $( ::core::stringify!($rest), )+
            ])
        })
    };
    ($g:ident, $k:ident, unique_together { | $only:ident $(,)? }) => {
        $crate::__error!($only "`cet::unique_together` needs at least two fields; for one field, put `cet::unique` on it")
    };
    ($g:ident, $k:ident, unique_together { $(|)? }) => {
        $crate::__error!($k "`cet::unique_together` needs the fields it covers: `cet::unique_together(a, b)`")
    };
    ($g:ident, $k:ident, unique_together { $f:tt : $ty:ty $(| $($v:tt)*)? }) => {
        $crate::__error!($k "`cet::unique_together` goes on the struct, naming the fields: `#[facet(cet::unique_together(a, b))]`")
    };
    // A field's key on a struct, an enum or a variant (decision D).
    ($g:ident, $k:ident, $key:ident { $(| $($v:tt)*)? }) => {
        $crate::__cet_on_a_type!($key $k)
    };

    // ----- Values on a field ---------------------------------------------

    // A bound is a value of the field's type, with an `Option` peeled, so
    // `256` on a `u8` and `0.5` on a `u32` are rustc's own errors at the
    // value. On a field of another kind, `ordered::<$ty>()` is the error, at
    // the field's type (see `__private::KindBound`).
    ($g:ident, $k:ident, min { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_bound!(min, $ty, $v)
    };
    ($g:ident, $k:ident, max { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_bound!(max, $ty, $v)
    };
    ($g:ident, $k:ident, min_length { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_count!(min_length, text, $ty, $v)
    };
    ($g:ident, $k:ident, max_length { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_count!(max_length, text, $ty, $v)
    };
    ($g:ident, $k:ident, min_items { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_count!(min_items, collection, $ty, $v)
    };
    ($g:ident, $k:ident, max_items { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        $crate::__cet_count!(max_items, collection, $ty, $v)
    };
    // The regex is checked by `__pattern!`, at the literal, and anything but
    // a string literal is refused there too.
    ($g:ident, $k:ident, pattern { $f:tt : $ty:ty | $(=)? $v:expr }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "pattern", &const {
            $crate::__private::text::<$ty>();
            $crate::__pattern!($v)
        })
    };
    // The function's argument type is read off the function, and must be the
    // field's type or the type inside its `Option`. A function that takes
    // anything else is rustc's mismatch at the function's name.
    ($g:ident, $k:ident, check { $f:tt : $ty:ty | $(=)? $c:expr }) => {
        $crate::__cet_check!($g, $k, $ty, $c)
    };

    // ----- Flags on a field ----------------------------------------------

    ($g:ident, $k:ident, unique { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "unique", &())
    };
    ($g:ident, $k:ident, readonly { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "readonly", &())
    };
    // A computed field needs a `Default`, a placeholder for whoever builds
    // the model before the value exists (decision I).
    ($g:ident, $k:ident, computed { $f:tt : $ty:ty }) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "computed", &const {
            $crate::__private::computed::<$ty>();
        })
    };
    ($g:ident, $k:ident, unique { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet::unique` is a flag and takes no value: write `cet::unique`")
    };
    ($g:ident, $k:ident, readonly { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet::readonly` is a flag and takes no value: write `cet::readonly`")
    };
    ($g:ident, $k:ident, computed { $f:tt : $ty:ty | $($v:tt)+ }) => {
        $crate::__error!($($v)+ "`cet::computed` is a flag and takes no value: write `cet::computed`")
    };

    // ----- A value key with no value -------------------------------------

    ($g:ident, $k:ident, $key:ident { $f:tt : $ty:ty }) => {
        $crate::__cet_needs_a_value!($key $k)
    };

    // ----- Anything else -------------------------------------------------

    ($g:ident, $k:ident, $($rest:tt)*) => {
        $crate::__error!($k "unknown `cet` key; on a field: `min`, `max`, `min_length`, `max_length`, `pattern`, `min_items`, `max_items`, `check`, `unique`, `readonly`, `computed`; on a struct: `unique_together`")
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cet_bound {
    ($key:ident, $ty:ty, $v:expr) => {
        ::facet::Attr::new(
            ::core::option::Option::Some("cet"),
            ::core::stringify!($key),
            &const {
                $crate::__private::ordered::<$ty>();
                $crate::Bound::__new(
                    &const { $crate::__private::TypedBound::<$crate::__private::BoundOf<$ty>>($v) },
                )
            },
        )
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cet_count {
    ($key:ident, $kind:ident, $ty:ty, $v:expr) => {
        ::facet::Attr::new(
            ::core::option::Option::Some("cet"),
            ::core::stringify!($key),
            &const {
                $crate::__private::$kind::<$ty>();
                $crate::__private::count($v)
            },
        )
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cet_check {
    (generic, $k:ident, $ty:ty, $c:expr) => {
        $crate::__error!($k "`cet::check` cannot go on a field of a generic struct: its function cannot name the struct's type parameters")
    };
    (plain, $k:ident, $ty:ty, $c:expr) => {
        ::facet::Attr::new(::core::option::Option::Some("cet"), "check", &const {
            $crate::Check::__new(&const { $crate::__private::typed_check::<$ty, _>($c) })
        })
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cet_unit {
    ($name:ident) => {
        ()
    };
}

/// A field's key written on a struct, an enum or a variant: refused at the
/// key. Any other key there is unknown.
#[doc(hidden)]
#[macro_export]
macro_rules! __cet_on_a_type {
    (min $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (max $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (min_length $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (max_length $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (pattern $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (min_items $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (max_items $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (check $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (unique $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (readonly $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (computed $k:ident) => { $crate::__cet_on_a_type!(@refuse $k) };
    (@refuse $k:ident) => {
        $crate::__error!($k "this `cet` key goes on a field, not on a struct, an enum or a variant")
    };
    ($other:ident $k:ident) => {
        $crate::__error!($k "unknown `cet` key; on a struct: `unique_together`; on a field: `min`, `max`, `min_length`, `max_length`, `pattern`, `min_items`, `max_items`, `check`, `unique`, `readonly`, `computed`")
    };
}

/// A value key written as a flag: refused at the key, with an example.
#[doc(hidden)]
#[macro_export]
macro_rules! __cet_needs_a_value {
    (min $k:ident) => { $crate::__error!($k "`cet::min` needs a value: `cet::min = 1`") };
    (max $k:ident) => { $crate::__error!($k "`cet::max` needs a value: `cet::max = 10`") };
    (min_length $k:ident) => { $crate::__error!($k "`cet::min_length` needs a value: `cet::min_length = 1`") };
    (max_length $k:ident) => { $crate::__error!($k "`cet::max_length` needs a value: `cet::max_length = 30`") };
    (pattern $k:ident) => { $crate::__error!($k "`cet::pattern` needs a value: `cet::pattern = \"[a-z]+\"`") };
    (min_items $k:ident) => { $crate::__error!($k "`cet::min_items` needs a value: `cet::min_items = 1`") };
    (max_items $k:ident) => { $crate::__error!($k "`cet::max_items` needs a value: `cet::max_items = 10`") };
    (check $k:ident) => { $crate::__error!($k "`cet::check` needs a function: `cet::check = my_check`") };
    ($other:ident $k:ident) => {
        $crate::__error!($k "unknown `cet` key; on a field: `min`, `max`, `min_length`, `max_length`, `pattern`, `min_items`, `max_items`, `check`, `unique`, `readonly`, `computed`; on a struct: `unique_together`")
    };
}
