# cet

Value types and model constraints for plain [`facet`](https://facet.rs)
models. Split out of the formoxus repo on 2026-12-04 with its history
(`git filter-repo`), because formoxus and `ithell` (a storage layer, not yet
started) both read it, and neither should own it. formoxus is checked out
beside this repo as `../formoxus` and depends on `cet` by path until
publishing.

## Workspace layout

```
cet/         — the types (`Email`, `Password`), the constraint grammar
               (`__attr!` in grammar.rs, `Constrained` and its kinds in
               kind.rs) and its reader (`FieldDescriptor`, descriptors/)
cet-macros/  — proc macros the grammar calls: `__pattern!`, `__error!`; no syn
cet-serde-macros/ — `#[cet::serde]`, re-exported by `cet` with its `serde`
               feature; uses syn
cet-storage/ — the storage keys (`unique`, `readonly`, `computed`,
               `unique_together`) under `cet_storage::`, their grammar and
               their reader (`StorageDescriptor`); depends on `cet`
examples/    — `cet-examples`, unpublished: apcsp and formoxus models with
               constraints and storage keys, read back in tests/models.rs
```

## Rules a change here must keep

1. **A models crate depends on this one, so it stays small.** `facet`,
   `facet-reflect` (without its `regex` feature), `htmlmail` and
   `cet-macros`, nothing else, except `serde` and `cet-serde-macros`
   behind the optional `serde` feature (off by default). No form library,
   database or regex engine reaches a model through `cet` (`cet-macros`'
   `regress` and `cet-serde-macros`' `syn` run in the compiler only).
   `cet-storage` adds nothing to that: `facet` and `cet`, and it reaches
   `cet-macros` only through `cet` (`CET_STORAGE_DECISIONS.md` A).
2. **No reader owns `cet`.** A rule that is only formoxus's (wording,
   rendering) or only `ithell`'s belongs in that crate. `cet` says what is
   true of the data.
3. **The models stay plain.** Constraints are written
   `#[facet(cet::…)]` (decision M in the plan) and storage keys
   `#[facet(cet_storage::…)]`; there is no derive of ours. A model's
   attributes come only from vocabulary crates like these two, each for
   one kind of fact and named for no consumer: never `ithell::` or
   `formoxus::`. The one attribute macro, `#[cet::serde]` (behind the
   `serde` feature), adds nothing of its own: it writes serde's attributes
   from facet's.

## Plans

- `CET_PLAN.md`: the crate and its two types. DONE.
- `MODEL_CONSTRAINTS_PLAN.md`: the constraint grammar and reader. Its other
  half, how formoxus applies them, is `formoxus/MODEL_CONSTRAINTS_PLAN.md`
  in the formoxus repo; the two share decision letters.
- `REF_AND_REPR_DECISIONS.md` and `REF_AND_REPR_PLAN.md`: `Ref<T>` and the
  macro that copies a type's facet representation into serde, both needed
  by ithell before it can read a model (ithell's `ITHELL_PLAN.md` boxes 1
  and 2). DONE 2026-12-06. The decisions (why) and the plan (the boxes)
  are two files so both can be open at once.
- `CET_STORAGE_DECISIONS.md` and `CET_STORAGE_PLAN.md`: moving `unique`,
  `unique_together`, `readonly` and `computed` into a new crate,
  `cet-storage` (Todd, 2026-12-07; ithell's `ITHELL_DECISIONS.md` AI).
  A to D decided; boxes 1 to 5 done 2026-12-07, formoxus and ithell next.

## How Todd works

The same as in formoxus (its `CLAUDE.md` and `.claude/memory/`): Todd writes
the core library code; Claude writes tests first, plans, docs and memory,
and investigates. Plans give what, why and traps, not finished code, unless
Todd asks. Commit and push only when told. Replies: numbers for Todd to act
on, letters for him to answer.

## Testing

`googletest` (`#[gtest]`, `expect_that!`) throughout. trybuild goldens pin
compile errors, spans included, in `cet-macros/tests/ui/`,
`cet/tests/ui/`, `cet-storage/tests/ui/` and `cet/tests/ui-serde/` (the
`serde` feature's, run only with it on); regenerate with `TRYBUILD=overwrite`, then read the diff.
The toolchain is pinned (`rust-toolchain.toml`) because goldens depend on
it; keep it equal to formoxus's.

`just ci` runs fmt, clippy, tests and docs, all with `--all-features`
(no MSRV check while the floor, 1.100, equals the pin); `.github/workflows/ci.yml`
repeats the same commands, so change both together. Run `just hooks`
once per clone for the pre-commit fmt check.

## `.claude/memory/`

Start at its `MEMORY.md`. Write new memories there and to the session
auto-memory.
