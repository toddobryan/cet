---
name: mutation-checking
description: "cargo-mutants INSTALLED by Todd 2026-12-06, use it for future mutation checks; the 2026-12-06 hand check of cet (60 mutants) and its two accepted survivors"
metadata:
  type: project
---

Todd installed `cargo-mutants` on 2026-12-06 "so we can use it in the
future". Use it (`cargo mutants -p cet --file …`, scoped to the code a
change touched) rather than a hand-written mutation script.

The first check of cet, 2026-12-06, was by hand (cargo-mutants was not yet
installed): 60 mutants over the reader, grammar, Email, Password, Ref and
`#[cet::serde]`. 50 killed at once; 8 survivors were test gaps and got
tests (equal min/max counts, Repeated's message, Check's Debug, a map's
values in verify, unique_together's first field, Ref parse not trimming,
a duplicate field in Ref's serde form, r# names and a variant's
rename_all through the macro). Two accepted survivors:

1. `Walk` skipping `Def::Option` is EQUIVALENT: facet gives `Option` a user
   enum shape, so the walk reaches its contents through `Some`.
2. `Email` serialized with `serialize_newtype_struct` instead of
   `serialize_str` is invisible through JSON; only a format that marks
   newtypes (RON, `serde_test`) would see it. No such dev-dependency yet.

Restoring a mutated file: write the original text back, don't move a
backup ([[mutation-restore-mtime]]).
