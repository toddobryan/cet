//! `#[cet::serde]`, the attribute that gives a model's serde form the
//! representation its facet form already has.
//!
//! A dev never depends on this crate. `cet` re-exports the attribute as
//! `cet::serde` when its `serde` feature is on.
//!
//! A model says how it is represented once, in `#[facet(…)]`. Without this
//! attribute it would have to say it again in `#[serde(…)]`, and the two
//! could drift apart. The attribute reads facet's keys and writes serde's:
//!
//! 1. `tag`, `content` and `untagged` on the item are copied as they are.
//! 2. `rename_all` is not copied, because facet and serde rename some names
//!    differently (acronyms such as `HTTPServer`, and fields under
//!    `lowercase` and `UPPERCASE`). Instead each variant or field it covers
//!    gets an explicit `#[serde(rename = "…")]`, computed with facet's own
//!    rule, so serde writes the name facet writes.
//! 3. A variant's or field's own `#[facet(rename = "…")]` is copied as it
//!    is, and wins over `rename_all`.
//! 4. `default` on a field is copied as it is; on a struct, it is copied
//!    onto each of its fields instead, because serde's container `default`
//!    takes a missing field from the struct's `Default` and facet's from
//!    the field's type's.
//!
//! See `REF_AND_REPR_DECISIONS.md`, decisions F to K, and box 8 of
//! `REF_AND_REPR_PLAN.md`.

mod serde_impl;

use proc_macro::TokenStream;

/// Copies the representation written in `#[facet(…)]` into `#[serde(…)]`.
///
/// Written above the `#[derive(…)]` that names `Serialize` or
/// `Deserialize`, because an attribute macro sees only the attributes below
/// it:
///
/// ```ignore
/// #[cet::serde]
/// #[derive(Facet, Serialize, Deserialize)]
/// #[facet(tag = "type", rename_all = "snake_case")]
/// #[repr(u8)]
/// enum QuestionGroup {
///     All { questions: Vec<String> },
///     BigIdea { idea: u8 },
/// }
/// ```
///
/// serde then writes `QuestionGroup::BigIdea { idea: 5 }` as
/// `{"type": "big_idea", "idea": 5}`, as facet does.
///
/// What it reads from `#[facet(…)]`:
///
/// - `tag`, `content` and `untagged` on the struct or enum, copied as they
///   are.
/// - `rename` on a variant or a field, copied as it is.
/// - `rename_all` on the struct or enum, and on a struct variant for its
///   fields. It is not copied: each name it covers gets its own
///   `#[serde(rename = "…")]`, made with facet's rule. facet and serde
///   split some names differently (`HTTPServer` is `http_server` to facet
///   and `h_t_t_p_server` to serde), and serde must write facet's. A
///   variant's or field's own `rename` wins over it.
/// - `default` on a field, copied as it is, and on a struct, copied onto
///   each of its fields, so serde fills a missing field with its type's
///   `Default`, as facet does (serde's own `default` on the struct would
///   take the struct's `Default` instead). A field whose type has no
///   `Default` is then a compile error. On an enum it is not copied: facet
///   fills in no variant's fields from it. `default = expr` is a compile
///   error, since serde's takes a function, not an expression.
///
/// It takes no arguments. Everything else on the item stays as written,
/// `#[facet(…)]` included, and so do the dev's own `#[serde(…)]` keys,
/// except the ones it writes: a `tag`, `content`, `untagged`, `rename_all`,
/// `rename` or `default` written in `#[serde(…)]` too is a compile error, since the
/// representation is said once, in facet's attribute. Written below the
/// derive, or on a type with no serde derive, it is an error as well,
/// rather than doing nothing without a word.
///
/// It also adds `#[allow(clippy::unsafe_derive_deserialize)]`: facet's
/// derive writes `unsafe` code for every model, which that pedantic lint
/// flags on a type that derives `Deserialize`, although serde cannot break
/// anything facet's code relies on.
#[proc_macro_attribute]
pub fn serde(args: TokenStream, item: TokenStream) -> TokenStream {
    serde_impl::do_serde(args.into(), item.into()).into()
}
