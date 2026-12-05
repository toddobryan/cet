---
name: next-session
description: "HANDOFF. 2026-12-05: Claude WROTE cet box 4 + examples crate; Todd CONFIRMED all of decision O; MERGED to main (7dcaccf), CI all green. REMIND TODD: mutation-check the new tests together. NEXT: formoxus's half"
metadata:
  type: project
---

## ▶ 2026-12-05 (late): box 4 written by Claude, CONFIRMED, pushed

**REMIND TODD at the start of the next session: mutation-check the new
tests (`cet/tests/descriptor.rs`, `examples/tests/models.rs`) together.**
He asked to be reminded ("Remind me and we'll mutation check them later").
See [[mutation-restore-mtime]] when doing it.

Todd confirmed every item of decision O (2026-12-05), and decided a rule
across fields (Term's dates, IsAssignedTo's due date) is `ithell`'s, not a
struct-level `check` in `cet`. `probes/` deleted. Merged to `main` and
pushed (45f1fbe, then 7dcaccf: an `allow(clippy::duplicated_attributes)` on
the repeat test, which clippy 1.100 flags; the pinned 1.99 does not).
formoxus's CI now sees it. CI green on every job, latest stable included.

Todd: "I'm just not wrapping my brain around any of this. Go ahead and write
the cet module. Create an examples crate … highlight decisions you made.
Avoid unsafe as much as possible and focus on clear error messages that
happen as early as possible." So box 4 is Claude's this time (one explicit
delegation, not a standing change to [[feedback-todd-owns-the-runtime]]).

DONE, on branch `constraints`, NOTHING COMMITTED: `cet/src/{grammar,kind,
private}.rs`, `cet/src/descriptors/{bound,check,descriptor}.rs` (his
skeleton's names kept), 35 reader tests + 26 goldens in `cet/tests/`,
`examples/` (`cet-examples`: apcsp + formoxus models, tests/models.rs with a
small `Peek` reader), README constraints section, CLAUDE.md layout. `just
ci` green; formoxus `cargo check -p formoxus` still passes against it.

Every choice made for him is decision O in the plan (assoc-type kind not
his `const KIND`; `KindBound` for one error; `forbid(unsafe_code)`;
facet-reflect direct w/o `regex`; check may take `&str`/`&[T]`; check
refused on all generic structs; `Problem` enum incl. `Unordered`,
`Unreadable`; `Descriptor::verify`). He reviews those; expect pushback.

Still open: a whole-value validation walk (end of N); pedantic
`ref_option` on a check taking `&Option<T>`; formoxus's half (its box 2
tests can now compile).

## 2026-12-05 (earlier): waiting on Todd's types

The API question below is ANSWERED: `MODEL_CONSTRAINTS_PLAN.md` decision N
(`Descriptor::of(&Field) -> Result<Descriptor, ConstraintError>`, a
`Constraints` enum `Numeric`/`Text`/`Collection`, ONE trait with a `const
KIND` replacing A's three, `Bound`/`Check` wrapping the `unsafe`, duplicate
keys and min > max refused by `of`, several `unique_together`). Trap 5
is new. Todd said he writes the types "with the names I like", then I
write box 3's tests: re-read his code first and use HIS names, not N's.
Raised, not decided: a whole-value validation walk in `cet` (end of N).

2026-12-05 later: Todd was nervous about the `unsafe`s; PROBED: none needed
(N item 4); the probe is in `probes/no-unsafe-reader/` (README has a
table of every misuse error). Open for Todd: assoc-type kind vs his `const KIND` (trap 5),
`check` taking `&T` or `&Option<T>` (N item 4), `@const` refusing `check`.

## 2026-12-04: the first session in this repo started here

**Where things are.** `cet` became its own repo today (github.com/toddobryan/cet,
public, `main` pushed), extracted from formoxus with `git filter-repo`.
formoxus (`../formoxus`, branch `constraints`) depends on `../cet/cet` by
PATH until both are published; its CI clones this repo's `main` beside it.
So a change here is seen by formoxus at once locally, and by formoxus's CI
only once pushed to `main`. apcsp builds formoxus by path too, so it needs
this checkout as well.

**The plan.** `MODEL_CONSTRAINTS_PLAN.md` (this repo) is the grammar and the
reader; formoxus's `formoxus/MODEL_CONSTRAINTS_PLAN.md` is the half that
applies them. One set of decision letters A-M across both, all decided by
Todd 2026-12-04; each letter's text lives where its work is (the header of
each plan says which). `CET_PLAN.md` (the crate and Email/Password) is DONE.

**Done here:** box 1 (decisions), box 2 (probe; findings 1-9 in the plan are
the spec for box 4: the exact `__attr!` protocol, `| 1` with no `=`,
`@const` on generic structs, `offset_of!(Self, f)` for `unique_together`,
`__default` for `computed`, the reader's one `unsafe`), and `cet-macros`
(`__pattern!`, `__error!`, re-exported hidden from `cet`; 7 goldens).

**NEXT: box 3 (Claude), tests first.** Before writing any, show Todd the API
the tests will pin, since nothing names it yet beyond decision K's
`cet::Constraints::of(field: &facet::Field)` and `of_struct`: what `of`
returns (a struct with `min`/`max`/… fields? a list of keyed values?), how a
bound is exposed (a `Peek`), the trait names `Numeric`/`Text`/`Items` (A),
the payload types (`Fields` for `unique_together`). Then: a passing model
using every key, read back through the reader; trybuild goldens in
`cet/tests/ui/` for every misuse (box 2 list); `cet` gains `trybuild` as a
dev-dependency. Then box 4 is Todd's (grammar, traits, impls, reader).

The scratch probe (a working `__attr!`, traits, reader, a model crate) was
in a session scratchpad and may be gone; the plan's box 2 records what it
proved. Todd writes box 4 himself (`feedback_todd_owns_the_runtime.md`), so
do not hand him the probe as finished code unless he asks.

**Also open, in formoxus:** its box 2 (suite tests, compile once box 4
exists) and issue #18 (the startup shape walk) as the plan after.
