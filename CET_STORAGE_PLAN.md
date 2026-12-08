# CET_STORAGE_PLAN: moving the storage keys into `cet-storage`

**Status: 2026-12-07, DONE: boxes 1 to 9.** The reasons and the open decisions (A
to C) are in `CET_STORAGE_DECISIONS.md`, all decided. ithell's box 6 (the schema) waits
on this.

The usual split: Claude writes the tests first, against the API agreed in
box 1 and with no implementation behind them; Todd writes the runtime;
Claude writes the docs and every message a dev reads.

## Boxes

- [x] **1.** (Todd) **Decide A to C** in the decisions file: what
  `cet-storage` depends on, the readers' names and shape
  (`StorageDescriptor`, `FieldDescriptor`), and whether `cet` points its
  old keys at the new crate. DONE 2026-12-07: `cet`, yes, no.

- [x] **2.** (Claude) **The new crate's tests,** with no implementation.
  `cet`'s own tests and examples say `FieldDescriptor` and
  `FieldDescriptorError` (B), so they fail to compile until box 4. The
  tests that move from `cet/tests/descriptor.rs` become
  `cet-storage/tests/storage_descriptor.rs`, reading `StorageDescriptor` instead of
  `Descriptor`'s flags. New ones: a key read back through an alias (`use
  cet_storage as ds;`), which is trap 1's guard; `cet` and
  `cet_storage` keys in one `#[facet(…)]` (trap 2); a key written twice;
  and `verify` finding an error inside a variant. The trybuild cases that
  move go to `cet-storage/tests/ui/` with no goldens yet, since a golden
  quotes the grammar's own file and comes from Todd's code (box 3).
  DONE 2026-12-07. None of it has compiled yet. What is there:

  1. `cet-storage/tests/storage_descriptor.rs`, 19 tests. Besides the ones
     above: `cet`'s `FieldDescriptor::of` reads a field carrying only
     `cet_storage` keys as empty, without panicking (trap 1 from `cet`'s
     side); a generic struct; the same key written once through the alias
     and once by name, refused as `cet_storage::computed`; and `verify`
     ignoring `cet`'s keys (crossed bounds are `FieldDescriptor`'s error,
     not this one's).
  2. `cet-storage/tests/compile_fail.rs` and ten cases in
     `cet-storage/tests/ui/`, each with the message it expects in its doc
     comment. Seven moved from `cet` with history (`git mv`); new are
     `key_on_a_variant`, `unknown_key` and `unique_together_without_fields`
     (an arm `cet` had but never tested).
  3. In `cet`: `tests/descriptor.rs` is now `tests/field_descriptor.rs`,
     says `FieldDescriptor` and has lost the moved tests (30 left).
     `key_on_a_variant` uses `cet::min` now, with its golden regenerated
     from today's code (same arm, same message). `unknown_key.stderr` is
     written by hand with the shorter list (box 4), and a new case,
     `storage_key_in_cet`, pins C: `cet::unique` is an unknown `cet` key.
  4. `examples/tests/models.rs` says `FieldDescriptor`; its two storage
     checks are still box 5's.

- [x] **3.** (Claude, delegated by Todd 2026-12-07) **`cet-storage`.** A new workspace member with the
  shared version and lints, depending on `cet` (A) and re-exporting its
  `__error!` for the grammar. Its grammar is `cet`'s four arms, moved, each
  writing `Some("cet_storage")` (trap 1), with the flag-takes-no-value,
  key-on-a-type and unknown-key arms for its own four keys. `HasDefault`,
  `computed()`, `Fields` and `__cet_unit!` move with them. Then `StorageDescriptor`
  (B). Green after this: box 2's tests, and the moved goldens, written and
  read.

  The tests need `facet`, `googletest` and `trybuild` as dev-dependencies
  (`cet` is already a dependency, by A). Every message the grammar emits is
  written out in the doc comment of the `tests/ui/` case that triggers it,
  including the `on_unimplemented` text for `computed`, so copy them from
  there. The unknown-key message is the same in each arm that gives it:
  "unknown `cet_storage` key; on a field: `unique`, `readonly`,
  `computed`; on a struct: `unique_together`".

  DONE 2026-12-07, by Claude at Todd's request, with two changes to the
  boxes. First, the rename to `FieldDescriptor` (B) moved here from box 4,
  since box 2's tests call it; `descriptor.rs` became
  `field_descriptor.rs`, and the examples' docs follow. Second, decision D
  (a repeated `unique_together`, refused by `verify`), with four tests.
  The ten goldens were written and read; each matches its case's doc
  comment. After this box, the only red test is `cet`'s `compile_fail`,
  whose `unknown_key` and `storage_key_in_cet` expect box 4's message.

- [x] **4.** (Claude, delegated by Todd 2026-12-07) **Take them out of `cet`.** The four grammar arms and
  the keys' names in its "unknown key" messages; the three flags,
  `of_struct` and their `Keys` fields in `descriptor.rs`; the moved items
  in `private.rs`. No pointing arms (C). `Descriptor` becomes
  `FieldDescriptor` and `DescriptorError` `FieldDescriptorError` (B), and
  `descriptor.rs` may follow the name. Green after this:
  `cet`'s tests, with `unknown_key.stderr` and the other changed goldens
  rewritten and read.

  With no struct keys left, all three "unknown `cet` key" messages in
  `grammar.rs` (the last arm of `__cet_key!`, `__cet_on_a_type!` and
  `__cet_needs_a_value!`) become one: "unknown `cet` key; on a field:
  `min`, `max`, `min_length`, `max_length`, `pattern`, `min_items`,
  `max_items`, `check`". `unknown_key.stderr` and `storage_key_in_cet.stderr`
  already expect it, written by hand, so a diff there is either a typo of
  mine or a message that drifted.

  DONE 2026-12-07, uncommitted. Both hand-written goldens matched, and no
  other golden changed. The crate doc in `lib.rs` lost its four rows and
  its example's storage keys here rather than in box 5, since its doctest
  would fail otherwise; it now points at `cet-storage`. Green: `cet`,
  `cet-storage` and both macro crates, tests, doctests, clippy both ways
  and docs. Red until box 5: `cet-examples`, whose `apcsp.rs` still writes
  the old keys, so `just ci` is red too. ithell, which builds `cet` by
  path, breaks the same way until box 7.

- [x] **5.** (Claude) **cet's docs, examples and memory.** The crate doc's
  table in `lib.rs` loses four rows and points at `cet-storage`, whose
  own crate doc gets them; `README.md`; `CLAUDE.md`'s layout and rule 3
  (a model's attributes come from vocabulary crates that name no
  consumer); the comment in `cet-serde-macros/src/serde_impl.rs`; the 36
  uses in `examples/src/apcsp.rs` and the two checks in
  `examples/tests/models.rs`; notes on `MODEL_CONSTRAINTS_PLAN.md` and
  `CET_PLAN.md` where they place these keys; and the memories
  `models_stay_plain`, `model_constraints_split`, `cet_crate` and
  `publishing_cet` (one more crate to publish).

  DONE 2026-12-07, uncommitted; `just ci` green (181 tests). The examples
  have 21 `cet_storage::` keys (the 36 counted before included other
  `cet::` mentions), depend on `cet-storage`, and verify every model with
  both readers. `cet-storage`'s crate doc tells devs to allow clippy's
  `duplicated_attributes` on a struct with two `unique_together` lists
  sharing a field (Todd, 2026-12-07: document it). The old plans get a
  note at the top rather than a rewrite.

- [x] **6.** (Claude) **formoxus's docs and memory.** Its
  `MODEL_CONSTRAINTS_PLAN.md` H and I, `CONSTRAINTS_PLAN.md` and
  `ATTRIBUTES_PLAN.md` name `cet::readonly` and the rest; they become
  `cet_storage::`. formoxus's code reads none of them, so only its docs
  and its copies of the two memories change. `cargo check` in formoxus
  confirms nothing it uses from `cet` went away.

  DONE 2026-12-07. Only `MODEL_CONSTRAINTS_PLAN.md` names the keys: a note
  at its top, and two lines saying box 5 reads `StorageDescriptor` and so
  brings `cet-storage` in. The `readonly` in `CONSTRAINTS_PLAN.md` and
  `ATTRIBUTES_PLAN.md` is HTML's attribute, not ours. The two memories are
  the cet ones, copied. `cargo check` passes.

- [x] **7.** (Claude, then Todd; all Claude's, delegated) **ithell.** Claude: `cet-storage` as a
  path dependency beside `cet`, and `tests/table_spec.rs`'s models written
  with `cet_storage::` keys. Todd: `TableSpec` reads `StorageDescriptor` where it
  read `Descriptor`'s flags, and `FieldDescriptor` where it read
  `Descriptor` (`with_computed`, `with_index`, `.build()`),
  and `unique_together` from `StorageDescriptor::unique_together` when box 6 needs
  it. Green after this: ithell's `just ci`.

  DONE 2026-12-07, ithell's `just ci` green (191 tests). `TableSpec`'s
  `FieldSpec` holds both readers; its `FieldDescriptor` is unread until
  box 6, behind an `expect(dead_code)`. `TableSpec::new` now panics with
  `cet-storage`'s reason for a storage key written twice, as it already did
  with `cet`'s, and two new tests pin both. `unique_together` is for box 6.

- [x] **8.** (Claude) **`just ci` green in cet and ithell, and the
  handoff.** Say which decisions changed while building, tick ithell's
  side (`ITHELL_DECISIONS.md` AI), and update both repos' memory.

  DONE 2026-12-07. What changed while building: decision D (a repeated
  `unique_together` refused by `verify`) is new, so
  `StorageDescriptorError` names a place (`at`), not a field; the rename to
  `FieldDescriptor` came in box 3 rather than box 4; `cet`'s crate doc
  changed in box 4, for its doctest; clippy's `duplicated_attributes`
  misfires on two `unique_together` lists sharing a field, documented in
  `cet-storage`'s crate doc (Todd's choice). A to C held as decided.

- [x] **9.** (Claude, at Todd's request) **Commit,** cet first, then ithell, since ithell's CI
  clones cet.
