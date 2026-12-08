# CET_STORAGE_PLAN: moving the storage keys into `cet-storage`

**Status: 2026-12-07, not started.** The reasons and the open decisions (A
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

- [ ] **2.** (Claude) **The new crate's tests,** with no implementation.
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

- [ ] **3.** (Todd) **`cet-storage`.** A new workspace member with the
  shared version and lints, depending on `cet` (A) and re-exporting its
  `__error!` for the grammar. Its grammar is `cet`'s four arms, moved, each
  writing `Some("cet_storage")` (trap 1), with the flag-takes-no-value,
  key-on-a-type and unknown-key arms for its own four keys. `HasDefault`,
  `computed()`, `Fields` and `__cet_unit!` move with them. Then `StorageDescriptor`
  (B). Green after this: box 2's tests, and the moved goldens, written and
  read.

- [ ] **4.** (Todd) **Take them out of `cet`.** The four grammar arms and
  the keys' names in its "unknown key" messages; the three flags,
  `of_struct` and their `Keys` fields in `descriptor.rs`; the moved items
  in `private.rs`. No pointing arms (C). `Descriptor` becomes
  `FieldDescriptor` and `DescriptorError` `FieldDescriptorError` (B), and
  `descriptor.rs` may follow the name. Green after this:
  `cet`'s tests, with `unknown_key.stderr` and the other changed goldens
  rewritten and read.

- [ ] **5.** (Claude) **cet's docs, examples and memory.** The crate doc's
  table in `lib.rs` loses four rows and points at `cet-storage`, whose
  own crate doc gets them; `README.md`; `CLAUDE.md`'s layout and rule 3
  (a model's attributes come from vocabulary crates that name no
  consumer); the comment in `cet-serde-macros/src/serde_impl.rs`; the 36
  uses in `examples/src/apcsp.rs` and the two checks in
  `examples/tests/models.rs`; notes on `MODEL_CONSTRAINTS_PLAN.md` and
  `CET_PLAN.md` where they place these keys; and the memories
  `models_stay_plain`, `model_constraints_split`, `cet_crate` and
  `publishing_cet` (one more crate to publish).

- [ ] **6.** (Claude) **formoxus's docs and memory.** Its
  `MODEL_CONSTRAINTS_PLAN.md` H and I, `CONSTRAINTS_PLAN.md` and
  `ATTRIBUTES_PLAN.md` name `cet::readonly` and the rest; they become
  `cet_storage::`. formoxus's code reads none of them, so only its docs
  and its copies of the two memories change. `cargo check` in formoxus
  confirms nothing it uses from `cet` went away.

- [ ] **7.** (Claude, then Todd) **ithell.** Claude: `cet-storage` as a
  path dependency beside `cet`, and `tests/table_spec.rs`'s models written
  with `cet_storage::` keys. Todd: `TableSpec` reads `StorageDescriptor` where it
  read `Descriptor`'s flags, and `FieldDescriptor` where it read
  `Descriptor` (`with_computed`, `with_index`, `.build()`),
  and `unique_together` from `StorageDescriptor::unique_together` when box 6 needs
  it. Green after this: ithell's `just ci`.

- [ ] **8.** (Claude) **`just ci` green in cet and ithell, and the
  handoff.** Say which decisions changed while building, tick ithell's
  side (`ITHELL_DECISIONS.md` AI), and update both repos' memory.

- [ ] **9.** (Todd) **Commit,** cet first, then ithell, since ithell's CI
  clones cet.
