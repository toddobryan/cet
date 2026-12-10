//! The expansion of `#[cet::serde]`.
//!
//! The item is parsed, given the `#[serde(…)]` attributes its `#[facet(…)]`
//! ones imply, and quoted back; nothing else on it changes. What is written
//! where (`REF_AND_REPR_PLAN.md`, box 8):
//!
//! 1. On the item, after its last `#[derive(…)]`: `tag`, `content` and
//!    `untagged`, copied, and `#[allow(clippy::unsafe_derive_deserialize)]`.
//! 2. On each variant of an enum, and each named field of a struct or a
//!    struct variant: `rename`, either its own `#[facet(rename)]` or the
//!    name facet's `rename_all` rule makes of it. The rule is the
//!    container's for a struct's fields and an enum's variants, and a
//!    variant's own for that variant's fields, as in facet's derive.
//! 3. On each field, named or not, of a struct or a variant: `default`,
//!    when the field has `#[facet(default)]` or the struct holding it does.
//!    A missing field then gets the FIELD's type's `Default`, which is what
//!    serde's field `default` does and Ithell's read does; serde's on the
//!    struct would take the struct's `Default` instead, so it is never
//!    written there (`REF_AND_REPR_DECISIONS.md`, K). A struct's
//!    `#[facet(default)]` needs `#[derive(Default)]` below the macro, so
//!    the struct's `Default` is that same field-by-field value and every
//!    reader agrees (K, L). A field whose type has no `Default` is then a
//!    compile error, at that field. `#[facet(default)]` on an enum is
//!    refused: it fills in nothing (L). `#[facet(default = expr)]` is
//!    refused: serde's takes a function, not an expression.
//!
//! A refusal is a compile error followed by the item exactly as written, so
//! that the error is the only one: without the item, every use of the type
//! would add a "cannot find type".

use facet_macro_types::RenameRule;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, ExprLit, Fields, Ident, Item, Lit, LitStr, Meta, Path, Token};

const NO_ARGUMENTS: &str =
    "`#[cet::serde]` takes no arguments; write the representation in `#[facet(…)]`";
const NOT_A_MODEL: &str = "`#[cet::serde]` goes on a struct or an enum";
const DEFAULT_EXPR: &str = "`#[cet::serde]` copies `#[facet(default)]` to serde, but not \
     `default = …`: serde's takes a function, not an expression. Give the field's type a \
     `Default` that returns this value and write `#[facet(default)]`";
const ENUM_DEFAULT: &str = "`#[facet(default)]` on an enum fills in nothing, not even a \
     missing field of a variant. For the enum's `Default`, derive it and mark a variant \
     `#[default]`; to fill in a variant's missing field, write `#[facet(default)]` on that field";
const STRUCT_DEFAULT_WITHOUT_DERIVE: &str = "`#[facet(default)]` on a struct fills each missing \
     field with its type's `Default`, which is the struct's `Default` only when that is derived: \
     write `#[derive(Default)]` below `#[cet::serde]`. A hand-written `Default` is never used for \
     a missing field; for another value, give the field's type a `Default` that returns it";
const NO_SERDE_DERIVE: &str = "`#[cet::serde]` must be written above the `#[derive(…)]` that \
     names `Serialize` or `Deserialize`; it sees no such derive below it";

/// The serde keys this macro writes at each level, so a dev may not.
const CONTAINER_KEYS: &[&str] = &["tag", "content", "untagged", "rename_all", "default"];
const VARIANT_KEYS: &[&str] = &["rename", "rename_all"];
const FIELD_KEYS: &[&str] = &["rename", "default"];

pub(crate) fn do_serde(args: TokenStream, item: TokenStream) -> TokenStream {
    match expand(args, item.clone()) {
        Ok(expanded) => expanded,
        Err(error) => {
            let mut refused = error.to_compile_error();
            refused.extend(item);
            refused
        }
    }
}

fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(syn::Error::new_spanned(args, NO_ARGUMENTS));
    }
    let mut item: Item = syn::parse2(item)?;
    let mut errors = Errors::default();
    match &mut item {
        Item::Struct(model) => {
            let keys = container(&mut model.attrs, &mut errors)?;
            if let Some(key) = &keys.default
                && !model.attrs.iter().any(|attr| derives(attr, &["Default"]))
            {
                errors.push(syn::Error::new_spanned(key, STRUCT_DEFAULT_WITHOUT_DERIVE));
            }
            let rule = keys.rule();
            field_attrs(&mut model.fields, rule, keys.default.is_some(), &mut errors);
        }
        Item::Enum(model) => {
            let keys = container(&mut model.attrs, &mut errors)?;
            if let Some(key) = &keys.default {
                errors.push(syn::Error::new_spanned(key, ENUM_DEFAULT));
            }
            let rule = keys.rule();
            for variant in &mut model.variants {
                refuse_serde_keys(&variant.attrs, VARIANT_KEYS, &mut errors);
                let keys = FacetKeys::of(&variant.attrs, &mut errors);
                if let Some(name) = renamed(&variant.ident, keys.rename.clone(), rule) {
                    variant
                        .attrs
                        .push(syn::parse_quote!(#[serde(rename = #name)]));
                }
                let rule = keys.rule();
                field_attrs(&mut variant.fields, rule, false, &mut errors);
            }
        }
        other => return Err(syn::Error::new_spanned(other, NOT_A_MODEL)),
    }
    errors.finish()?;
    Ok(item.into_token_stream())
}

/// The item's own attributes: refuses a model without a serde derive below
/// the macro, and adds the container's `#[serde(…)]` and the clippy `allow`
/// after the last `#[derive(…)]`, where serde's derive sees them as its own
/// (box 1, finding 6). Returns the item's facet keys, for `rename_all`.
fn container(attrs: &mut Vec<Attribute>, errors: &mut Errors) -> syn::Result<FacetKeys> {
    if !attrs
        .iter()
        .any(|attr| derives(attr, &["Serialize", "Deserialize"]))
    {
        return Err(syn::Error::new(Span::call_site(), NO_SERDE_DERIVE));
    }
    refuse_serde_keys(attrs, CONTAINER_KEYS, errors);
    let keys = FacetKeys::of(attrs, errors);

    let mut serde_keys = Vec::new();
    if let Some(tag) = &keys.tag {
        serde_keys.push(quote!(tag = #tag));
    }
    if let Some(content) = &keys.content {
        serde_keys.push(quote!(content = #content));
    }
    if keys.untagged {
        serde_keys.push(quote!(untagged));
    }

    let mut added: Vec<Attribute> =
        vec![syn::parse_quote!(#[allow(clippy::unsafe_derive_deserialize)])];
    if !serde_keys.is_empty() {
        added.push(syn::parse_quote!(#[serde(#(#serde_keys),*)]));
    }
    let after_derives = attrs
        .iter()
        .rposition(|attr| attr.path().is_ident("derive"))
        .map_or(0, |last| last + 1);
    attrs.splice(after_derives..after_derives, added);
    Ok(keys)
}

/// Whether `attr` is a `#[derive(…)]` naming one of `traits`, by any path
/// (`serde::Serialize` too).
fn derives(attr: &Attribute, traits: &[&str]) -> bool {
    attr.path().is_ident("derive")
        && attr
            .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
            .is_ok_and(|paths| {
                paths.iter().any(|path| {
                    path.segments
                        .last()
                        .is_some_and(|last| traits.iter().any(|name| last.ident == name))
                })
            })
}

/// Gives each field its serde `default`, when it or its container
/// (`all_default`) has facet's, and each named field its serde `rename`. A
/// tuple's fields have no name to write.
fn field_attrs(
    fields: &mut Fields,
    rule: Option<RenameRule>,
    all_default: bool,
    errors: &mut Errors,
) {
    for field in fields.iter_mut() {
        refuse_serde_keys(&field.attrs, FIELD_KEYS, errors);
        let keys = FacetKeys::of(&field.attrs, errors);
        if let Some(key) = &keys.default_expr {
            errors.push(syn::Error::new_spanned(key, DEFAULT_EXPR));
        } else if keys.default.is_some() || all_default {
            // At the field's type, where serde's "`Default` is not
            // implemented" belongs.
            let span = field.ty.span();
            field
                .attrs
                .push(syn::parse_quote_spanned!(span=> #[serde(default)]));
        }
        let Some(ident) = &field.ident else {
            continue;
        };
        if let Some(name) = renamed(ident, keys.rename, rule) {
            field
                .attrs
                .push(syn::parse_quote!(#[serde(rename = #name)]));
        }
    }
}

/// The name serde should write: the item's own `rename`, else the rule
/// applied to its name without `r#`, as facet's derive does; `None` when
/// neither applies and the name stays as it is.
fn renamed(ident: &Ident, own: Option<LitStr>, rule: Option<RenameRule>) -> Option<LitStr> {
    own.or_else(|| {
        rule.map(|rule| LitStr::new(&rule.apply(&ident.unraw().to_string()), ident.span()))
    })
}

/// Refuses a `#[serde(…)]` key this macro writes at that level, at the key
/// (`REF_AND_REPR_DECISIONS.md`, J): the representation is written once, in
/// facet's attribute.
fn refuse_serde_keys(attrs: &[Attribute], keys: &[&str], errors: &mut Errors) {
    for meta in metas(attrs, "serde", errors) {
        if let Some(key) = keys.iter().find(|key| meta.path().is_ident(key)) {
            errors.push(syn::Error::new_spanned(
                meta.path(),
                format!(
                    "`#[cet::serde]` writes serde's `{key}` from `#[facet({key})]`; remove it \
                     from `#[serde(…)]` and write it only in `#[facet(…)]`"
                ),
            ));
        }
    }
}

/// Every key of every `#[NAME(…)]` in `attrs`. Read as `Meta`, which takes
/// all three shapes (`untagged`, `key = value`, `key(…)`), so the keys this
/// macro ignores (`cet::min = 1`, `cet_storage::unique_together(a, b)`,
/// `invariants = Email::is_valid`) need nothing to skip them.
fn metas(attrs: &[Attribute], name: &str, errors: &mut Errors) -> Vec<Meta> {
    let mut metas = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident(name)) {
        match attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) {
            Ok(list) => metas.extend(list),
            Err(error) => errors.push(error),
        }
    }
    metas
}

/// What the `#[facet(…)]` attributes on one item, variant or field say
/// about its representation. The same keys are read at every level; each
/// level uses those that apply to it.
#[derive(Default)]
struct FacetKeys {
    tag: Option<LitStr>,
    content: Option<LitStr>,
    untagged: bool,
    rename_all: Option<LitStr>,
    rename: Option<LitStr>,
    /// The key of a `default` with no value.
    default: Option<Path>,
    /// The key of a `default = expr`, which is refused.
    default_expr: Option<Path>,
}

impl FacetKeys {
    /// A value that is not a string is left for facet's derive to refuse.
    fn of(attrs: &[Attribute], errors: &mut Errors) -> Self {
        let mut keys = Self::default();
        for meta in metas(attrs, "facet", errors) {
            let path = meta.path();
            if path.is_ident("untagged") {
                keys.untagged = true;
                continue;
            }
            if path.is_ident("default") {
                match &meta {
                    Meta::Path(_) => keys.default = Some(path.clone()),
                    _ => keys.default_expr = Some(path.clone()),
                }
                continue;
            }
            let slot = if path.is_ident("tag") {
                &mut keys.tag
            } else if path.is_ident("content") {
                &mut keys.content
            } else if path.is_ident("rename_all") {
                &mut keys.rename_all
            } else if path.is_ident("rename") {
                &mut keys.rename
            } else {
                continue;
            };
            if let Meta::NameValue(name_value) = &meta
                && let Expr::Lit(ExprLit {
                    lit: Lit::Str(value),
                    ..
                }) = &name_value.value
            {
                *slot = Some(value.clone());
            }
        }
        keys
    }

    /// `rename_all`'s rule. A rule facet does not know gives `None`, and
    /// facet's derive refuses it, at the key, with the rules it knows: one
    /// error, rather than this macro's and facet's both (Todd, 2026-12-06).
    fn rule(&self) -> Option<RenameRule> {
        RenameRule::parse(&self.rename_all.as_ref()?.value())
    }
}

/// Every refusal found, so the dev sees all of them at once.
#[derive(Default)]
struct Errors(Option<syn::Error>);

impl Errors {
    fn push(&mut self, error: syn::Error) {
        match &mut self.0 {
            Some(errors) => errors.combine(error),
            None => self.0 = Some(error),
        }
    }

    fn finish(self) -> syn::Result<()> {
        self.0.map_or(Ok(()), Err)
    }
}
