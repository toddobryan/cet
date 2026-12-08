# CET_STORAGE_DECISIONS: moving the storage keys into `cet-storage`

**Status: 2026-12-07. DECIDED by Todd: the move, A, B and C.** Written by Claude at Todd's request. The work is
`CET_STORAGE_PLAN.md`. ithell's side is `ITHELL_DECISIONS.md` AI in the
ithell repo, and its box 6 (the schema) waits on this.

## Why

`cet` holds what is true of a model's data wherever it lives. Four of its
keys are not like that: `unique`, `unique_together`, `readonly` and
`computed` mean something only once the model is stored somewhere. Todd,
2026-12-07: "I don't think readonly and computed make sense *unless* the
form is being used to deal with objects in a storage system. For bare
forms, they're really unnecessary." formoxus planned to read `readonly`
and `computed` (formoxus's `MODEL_CONSTRAINTS_PLAN.md` H and I), but only
because such a form edits stored records.

So they move to a crate of their own, `cet-storage`, in this workspace.
It names no consumer, so Ithell reads it and formoxus can too, and a
model that is never stored never sees it. Todd foresees more such crates,
one per kind of fact a dev declares on a model, all written in facet's
attribute the way `cet`'s keys are.

This changes a rule decided on 2026-11-25 (`models_stay_plain.md`): a
model may now carry attributes from several vocabulary crates, as long as
none is named for one consumer. `ithell::` and `formoxus::` stay ruled
out.

## Settled, not reopened here

1. **The name is `cet-storage`** (Todd; first `cet-datastore`, renamed
   the same day along with the readers, B), so the attribute is written
   `#[facet(cet_storage::unique)]`. A dev who wants it shorter writes
   `use cet_storage as ds;` and then `#[facet(ds::unique)]`, or renames
   it in `Cargo.toml`.
2. **What stays in `cet`:** `Email`, `Password`, `Ref<T>`, `min`, `max`,
   `min_length`, `max_length`, `pattern`, `min_items`, `max_items`,
   `check`, `Constrained` and its kinds, `Descriptor` (without the three
   flags), and `#[cet::serde]`.
3. **What the four keys mean does not change** (`MODEL_CONSTRAINTS_PLAN.md`
   and `CET_PLAN.md` N and O). `unique`, `readonly` and `computed` are
   flags on a field and take no value. `computed` needs the field's type
   to have a `Default`, as a placeholder until the value is computed
   (decision I). `unique_together(a, b, …)` goes on the struct, names two
   or more of its fields, none twice, each checked with `offset_of!` so a
   misspelling is rustc's own error at the name. A field key written on a
   struct, an enum or a variant is refused at the key. Every one of these
   errors moves with its key, with the same words but the new namespace.
4. **Nothing reads them yet except ithell's `TableSpec`,** in
   `with_computed` (a field must be `computed`), `with_index` (a `unique`
   field is already indexed) and `.build()` (a `computed` field needs an
   expression). formoxus has not built H or I, and apcsp has no `cet` keys
   on its models yet. So the move breaks no one but ithell, and now is the
   cheapest time to make it.

## What was checked

1. **An alias works.** facet's derive turns `#[facet(ds::unique)]` into
   `ds::__attr!(@ns { ds } unique { … })`, a path as written, so Rust
   resolves `ds` through the `use`. The namespace a reader filters on is
   not the one written but the one the grammar puts in the `Attr` it
   returns: `cet`'s writes `Some("cet")` itself in every arm. So
   `cet-storage`'s must write `Some("cet_storage")` the same way, and
   then a reader finds the keys whatever the dev called the crate.
2. **The grammar can see the name as written** (`@ns { ds }`), but its
   error messages go through `__error!`, which takes a string literal, so
   a message cannot easily include it. Messages name
   `cet_storage::unique` whatever the dev wrote; a dev who aliased the
   crate knows what they aliased.
3. **The four keys touch little.** In `cet`: their grammar arms and the
   lists of keys in three "unknown key" messages (`grammar.rs`), the three
   flags and `of_struct` (`descriptors/descriptor.rs`), `HasDefault`,
   `computed()` and `Fields` (`private.rs`), the crate doc's table
   (`lib.rs`), one comment in `cet-serde-macros`, and the tests below. In
   the examples: 36 uses in `examples/src/apcsp.rs` and two checks in
   `examples/tests/models.rs`.
4. **Tests that move:** in `cet/tests/descriptor.rs`, the flags' and
   `unique_together`'s tests (about six); in `cet/tests/ui/`,
   `computed_without_default` and the five `unique_together_*` cases, plus
   the flag cases in `value_on_a_flag` and `key_on_a_variant`. The
   "unknown key" golden in `unknown_key.stderr` changes, since it lists
   the keys.

## Decisions for Todd

**A. `cet-storage` depends on `cet`, never on `cet-macros` directly.
DECIDED (Todd, 2026-12-07):** "cet is the bare minimum. Let's not make
anybody depend on cet-macros directly. They should always get it through
cet." Claude had proposed `facet` and `cet-macros` alone. So its grammar
reaches `__error!` through `cet`'s hidden re-export, re-exported again
from `cet-storage` (`#[doc(hidden)] pub use cet::__error;`) so that its
`macro_rules!` can say `$crate::__error!` and a model never names `cet`
for it. It is published after `cet`, with the shared version.

**B. The readers are `cet_storage::StorageDescriptor` and
`cet::FieldDescriptor`. DECIDED (Todd, 2026-12-07).** Claude had proposed
`Stored`; Todd first chose `cet_storage::Storage`, but `ithell::Storage`
already names the model-to-`Value` mapping, and ithell's schema code reads
both. So the new reader is `StorageDescriptor`, and `cet`'s `Descriptor` is
renamed `FieldDescriptor` to match, which only `cet` itself, its examples
and ithell's `table.rs` use (formoxus does not). Its error follows:
`DescriptorError` becomes `FieldDescriptorError`, and the new one is
`StorageDescriptorError`.

```rust
pub struct StorageDescriptor {
    pub unique: bool,
    pub readonly: bool,
    pub computed: bool,
}

impl StorageDescriptor {
    /// A field's `cet_storage` keys.
    pub fn of(field: &Field) -> Result<StorageDescriptor, StorageDescriptorError>;
    /// The struct's `unique_together` lists, in the order written.
    pub fn unique_together(shape: &Shape) -> Vec<&'static [&'static str]>;
    /// Every field's errors in `shape` and the types it holds, for a test.
    pub fn verify(shape: &'static Shape) -> Result<(), Vec<StorageDescriptorError>>;
}
```

The only error `of` can find is a key written twice, the one problem the
grammar cannot see (each key is expanded alone). `StorageDescriptorError` says it as
`cet`'s does: "`` `created_at`: `cet_storage::readonly` is written twice ``".
A key this version does not know panics, as `cet`'s does, since it means
two versions in one build.

**C. No pointer from `cet`'s old keys. DECIDED (Todd, 2026-12-07):**
"We're the only ones who've used them at this point, and we know what we
should do." `#[facet(cet::unique)]` becomes "unknown `cet` key", like any
other misspelling. Claude had proposed four arms naming the new crate.

**D. `verify` refuses a `unique_together` written twice. DECIDED (Todd,
2026-12-07),** raised by Claude while writing box 2's tests. The grammar
cannot see it, since each list is expanded alone. Two lists naming the same
fields in another order are the same rule, so they are refused too, with a
message that names both as written:
"`` `Seat`: `cet_storage::unique_together(row, number)` covers the same
fields as `cet_storage::unique_together(number, row)` ``". The same list
twice is "`` `Seat`: `cet_storage::unique_together(row, number)` is written
twice ``". `unique_together()` still returns every list as written; only
`verify` finds the repeat, since it is the one call that reads a whole
model. So `StorageDescriptorError` names a field or a struct, and its
first member is `at`, not `cet`'s `field`.

## Traps

1. **The namespace in the `Attr`** (checked, point 1): every arm of
   `cet-storage`'s grammar writes `Some("cet_storage")` itself. Copying
   an arm from `cet` and leaving `Some("cet")` in it makes the key
   invisible to `StorageDescriptor` and visible to `cet`'s `Descriptor`, which then
   panics on a key it does not know. A test that reads each key through an
   alias catches it.
2. **Two namespaces in one attribute.** `#[facet(cet::max_length = 30,
   cet_storage::unique)]` must work, each key going to its own grammar.
   facet routes by namespace, so it should; a test says so.
3. **`unique_together` checks field names with `offset_of!(Self, …)`.**
   That works from any crate's macro, since `Self` is the model, but the
   check that the names are distinct binds them in a pattern, through
   `__cet_unit!`, which moves too. Every path the grammar emits is
   `$crate::…`, never `::cet::…`, since a model may rename `cet` (A).
4. **The trybuild goldens quote paths and spans.** The moved cases get new
   goldens from Todd's code, read before they are kept, as with every
   golden.
5. **ithell's tests write `cet::unique` and the rest** (`tests/table_spec.rs`)
   and its `TableSpec` reads `Descriptor`'s flags. Both change in the same
   change as the move, or ithell's CI, which clones cet, goes red.
