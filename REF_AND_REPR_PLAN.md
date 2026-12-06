# REF_AND_REPR_PLAN: building `Ref<T>` and the representation macro

**Status: 2026-12-06, all ten boxes done.** The reasons and the open decisions
(A to J) are in `REF_AND_REPR_DECISIONS.md`. These boxes are ithell's
`ITHELL_PLAN.md` boxes 1 and 2, which come before anything in ithell can
read a model.

The usual split: Claude writes the tests first, against the API agreed at
the start of the box and with no implementation behind them; Todd writes
the runtime; Claude writes the docs and every message a dev reads.

## Boxes

- [x] **1.** (Claude) **Probe** in the scratchpad, on facet 0.46.5, and
  report findings, not code. Whether facet derives a shape for
  `struct Question { id: Ref<Question> }`, and whether reading that shape
  terminates (decision A, trap 1). Whether a reader can get `T`'s shape
  from a `Ref<T>`'s shape, with and without `#[facet(transparent)]` (A).
  And what an attribute macro receives when it is written below
  `#[derive(…)]`, so it can tell it is in the wrong place (I). DONE
  2026-12-05: six findings, in the decisions file's "What box 1 found".

- [x] **2.** (Todd) **Decide A to J.** DONE 2026-12-05. B changed: the
  database makes keys, a new model's id is `Ref::default()`, and Ithell's B
  and H were revised to match.

- [x] **3.** (Claude) **`Ref<T>`'s tests,** per A to D. DONE 2026-12-05:
  21 in `cet/tests/reftype.rs` (building one, `Ref::default()` and
  `has_key()`, text form, the six traits on a `T` that has only `Facet`,
  `Send`/`Sync` whatever `T` is, and a reader walking a model's shape to
  `T` and to the key), and four compile-fail cases in `cet/tests/ui/ref_*.rs`
  (`new`, `default`, `parse` and a model field, each with a `T` that is not
  `Facet`). Todd's `Ref` is their first real run. The four `.stderr` goldens are NOT written,
  since one quotes `ref.rs` itself; they come from Todd's code in box 4.

- [x] **4.** (Todd) **`Ref<T>`,** to those tests, in
  `cet/src/newtypes/reftype.rs` (`ref` is a keyword). DONE 2026-12-05: 21
  tests pass, the four goldens written and read, `just ci` green.

- [x] **5.** (Claude) **The serde feature's tests,** per E, W and X. DONE
  2026-12-05: 21 in `cet/tests/with_serde.rs` (gated on the feature), and
  two compile-fail cases in `cet/tests/ui-serde/` with their own runner,
  `compile_fail_serde.rs` (a model writing a `Password`; reading a
  `Ref<NotFacet>`). Also set up for them: the `serde` feature and optional
  dependency in `cet/Cargo.toml`, `serde_json` as a dev-dependency,
  `--all-features` in the justfile and `ci.yml` (T), the MSRV check run
  with and without the feature, CLAUDE.md's rule 1. The tests have never
  run; box 6 is their first run.

- [x] **6.** (Todd) **The serde impls,** DONE 2026-12-06, a `serde_impls`
  module at the end of each type's file; `just ci` green. behind the feature: `Serialize`
  and `Deserialize` for `Ref<T>` (an object of `type`, from
  `std::any::type_name::<T>()`, and `key`; reading refuses another type,
  a missing or unknown field, and anything but an object; reading needs
  `T: Facet`) and `Email` (its address; reading checks it), `Deserialize`
  only for `Password`. The two error texts the tests pin are in
  `with_serde.rs` (`a_ref_to_another_type_is_refused`,
  `a_bare_key_is_refused`). Then `TRYBUILD=overwrite cargo test -p cet
  --features serde --test compile_fail_serde` for the two goldens.

- [x] **7.** (Claude) **The representation macro's tests,** per F to J
  and H's `rename_all` decision. DONE 2026-12-06:

  - `cet/tests/facet_and_serde_agree.rs` (11, pass now, no macro): each
    model written in both attributes by hand, `serde_json` against
    `facet_json` through `tests/common/mod.rs`'s `agree`. It found that
    facet and serde rename acronym variants, and `lowercase`/`UPPERCASE`
    fields, differently, which decided H's option 1.
  - `cet/tests/serde_macro.rs` (14, need the macro): the same models with
    `#[cet::serde]` and no `#[serde]`, every rename rule on every awkward
    name, keys left alone, a deserialize-only model, and a model with `Ref`
    and `Email`. No `allow(clippy::unsafe_derive_deserialize)`: clippy
    passing there shows the macro adds it (Z).
  - Eight compile-fail cases in `cet/tests/ui-serde/`, each with the exact
    message in its doc comment: the macro below the derive, no serde
    derive, `rename_all`/`tag`/field `rename` written in `#[serde]` by
    hand, on a function, with arguments, an unknown rename rule.

- [x] **8.** (Todd, then Claude) **The representation macro,** `#[cet::serde]`, in a new
  proc-macro crate `cet-serde-macros` (F), to those tests.

  Set up by Claude 2026-12-06, at Todd's request: the crate, its
  dependencies, the workspace entry, cet's `serde` feature turning it on,
  the `cet::serde` re-export, and `serde`'s signature and docs with a
  `todo!()` body. The namespace trap below is checked: cet builds with the
  feature on, `serde::…` paths included, and on 1.90. `syn` is version 3,
  the one `serde_derive` already brings. With its default features,
  `syn::DeriveInput` reads a struct or enum, but on a function it gives
  syn's own error rather than ours ("goes on a struct or an enum"), so
  either turn on `full` and parse a `syn::Item`, or replace that error with
  ours. DONE 2026-12-06: Todd delegated the body ("just go ahead and
  write this"), so Claude wrote `serde_impl.rs`; 14 serde_macro tests
  pass, 8 goldens written and read, `just ci` green (151 tests). An
  unknown `rename_all` rule is left to facet's derive (Todd, A): the
  macro's own refusal gave a second error beside facet's. Agreed with Todd 2026-12-06: one `FacetKeys` struct (`tag`,
  `content`, `untagged`, `rename_all`, `rename`, as `LitStr`s) read by one
  function from any attribute list, used at the item, variant and field;
  `#[facet]` read as `Punctuated<Meta, Token![,]>` (not
  `parse_nested_meta`, which errors on the `cet::` keys); the item edited
  in place and quoted back. What it needs:

  - Dependencies: `syn` (to read the item), `quote`, `proc-macro2`, and
    `facet-macro-types` pinned to facet's own version (`=0.46.5`), for
    `RenameRule::parse` and `.apply`. All compile-time only.
  - cet's `serde` feature turns on the crate as well as `serde`, and cet
    re-exports the macro as `cet::serde`. Trap: cet also depends on the
    crate `serde`. A macro and a crate live in different namespaces, so
    `pub use cet_serde_macros::serde;` should not clash with `serde::de::…`
    paths inside cet, but check that first.
  - Container keys `tag`, `content`, `untagged` are copied into one
    `#[serde(…)]` on the item.
  - `rename_all` is NOT copied (H's decision): on an enum it gives each
    variant an explicit `#[serde(rename = "…")]` computed with facet's
    rule; on a struct, each field. A variant's or field's own
    `#[facet(rename)]` wins and is copied as it is. An enum's `rename_all`
    does not reach the fields inside its variants.
  - The item also gets `#[allow(clippy::unsafe_derive_deserialize)]` (Z).
  - Every added attribute goes after the last `#[derive(…)]` (box 1,
    finding 6), and the item's own attributes, `#[facet]` included, stay.
  - The refusals and their exact messages are in the ui-serde files' doc
    comments, each at the span named there. When refusing, emitting the
    item unchanged next to the `compile_error!` keeps rustc from adding
    "cannot find type" errors wherever the type is used.

  Then `TRYBUILD=overwrite cargo test -p cet --features serde --test
  compile_fail_serde` writes the eight goldens; Claude reads them.

- [x] **9.** (Claude) **Docs and handoff.** The README's section on the two
  additions, every new item documented, memory, and ithell's plan boxes 1
  and 2 ticked. DONE 2026-12-06: `Ref`'s rustdoc (the key, equality and
  two unsaved ids, `T`, the serde form only within one build), `Password`'s
  and `Email`'s serde notes (rustc's misleading "serde feature flag" hint
  explained), the crate docs and a tested `#[cet::serde]` example, the
  macro's own docs, README "serde" section, CLAUDE.md rules 1 and 3,
  docs.rs built with all features, ithell boxes 1 and 2 ticked
  (uncommitted in ../ithell).

- [x] **10.** (Todd) **Merge.** Committed and pushed to `main` by Claude at
  Todd's request, 2026-12-06, after a mutation check of the tests.
