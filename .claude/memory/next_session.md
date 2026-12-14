---
name: next-session
description: "HANDOFF. 2026-12-14: Password is Serialize too (REF_AND_REPR N, reverses E's Password half). 2026-12-13: Ref serde is the BARE KEY (REF_AND_REPR M, reverses W/X), pushed 9038f60. 2026-12-10: #[cet::serde] copies `default` (K); defaults SETTLED at home (L: struct default needs derive(Default), enum default refused); before that CET_STORAGE DONE"
metadata:
  type: project
---

## ▶ 2026-12-14: `Password` is `Serialize` too (REF_AND_REPR_DECISIONS N)

Reverses E's Password half + box 5 item 4. Cause: Dioxus 0.7.10 server fn
JSON args need `DeserializeOwned + Serialize` in the SERVER build too
(probed in apcsp: `login(.., password: cet::Password)` failed "Invalid
Arguments to ServerFn"), so client-only Serialize can't work. Todd chose
"give up": Serialize everywhere as a plain string; Debug `Password("***")`,
no Display/Deref stay the guard. Rejected: wasm32-only refusal (runtime
500, compiles everywhere), custom IntoRequest type. Todd asked Claude to
write it all (impl + docs + tests): serde_impls `serialize_str(expose())`;
golden ui-serde/password_written deleted; with_serde.rs: assert_tokens,
written-exactly, still-redacted-in-Debug, model-with-password round trip.
`just ci` green (187). apcsp follow-up (login takes cet::Password) is Todd's.

## ▶ 2026-12-13: `Ref`'s serde form is the bare key (REF_AND_REPR_DECISIONS M)

Reverses box 5 item 2, W and X. Cause: Dioxus writes a server fn PATH param
with Display and reads it with serde (DioxusLabs/dioxus#6243, filed by Todd
with repro github.com/toddobryan/dioxus-path-params-repro), so apcsp's
`Ref<Course>` path param got HTTP 500; also W's type_name form broke
sessions stored across builds. Todd rejected `type_identifier:key` (still
!= Display; X's RecordId look-alike). Claude wrote the tests first
(with_serde.rs Ref sections, serde_macro.rs ~518); Todd wrote the impl
(serialize_str / String::deserialize, `T: Facet` kept on Deserialize);
Claude wrote rustdoc, lib.rs, README, decision M. `just ci` green (184),
ui-serde golden unchanged. Committed + pushed as 9038f60.

## ▶ 2026-12-10: `#[cet::serde]` copies `default` (REF_AND_REPR_DECISIONS K)

Todd asked for it alongside Ithell reading `#[facet(default)]`. Todd
chose: STRUCT-level `#[facet(default)]` -> `#[serde(default)]` on EVERY
field (serde's container default would take the struct's Default; facet's
takes each field's type's), field w/o Default = serde compile error at its
type; `default = expr` REFUSED for now; hand-written `#[serde(default)]`
refused (J). ENUM-level not copied: facet-json fills no variant fields
from it. Pinned difference: `{}` -> facet-json gives the struct's whole
Default, serde per-field. 3 new ui-serde goldens. just ci green (187).
SETTLED at home (Todd, 2026-12-10; cet REF_AND_REPR_DECISIONS L):
facet is reflection only, so facet-json is NOT the reference; the meaning
is serde's (as cet::serde writes it) = Ithell's = each field's TYPE's
Default. `#[cet::serde]` now REFUSES a struct-level `#[facet(default)]`
without `#[derive(Default)]` (so the struct's Default is that same value,
and facet-json's `{}` agrees too), and REFUSES it on an enum (fills
nothing). Missing Vec/Map/Set stays refused (main never defaulted one
either: serde and SurrealValue both refused). `default = expr` stays
refused; if ever allowed, the derive rule needs rethinking.
apcsp: AssignmentSettings derives Default + `#[facet(default)]`,
AssignmentLatePolicy `#[default] Accept` (same values as main), 3 unit
tests in models assignment/tests.rs.

## 2026-12-07: CET_STORAGE DONE, boxes 1-9

Todd: "Commit and push and then do boxes 6 - 9." cet boxes 3-5 pushed
(e731963 last code commit). Box 6: formoxus MODEL_CONSTRAINTS_PLAN note +
2 memory copies. Box 7: ithell TableSpec reads FieldDescriptor +
StorageDescriptor, just ci green (191). Box 8 handoff in the plan (what
changed: D, rename in box 3, clippy note). Box 9: committed cet, ithell,
formoxus and pushed. Nothing open in cet; ithell's next is
with_conversion::<T,R>. Still open from earlier: publishing (now 5 crates).

## 2026-12-07: CET_STORAGE box 5 done, just ci green

Box 4 committed 36a36d6 (Todd: "commit and then do box 5"); nothing
pushed. Box 5 done, UNCOMMITTED: examples on cet_storage::, README "Storage
keys", CLAUDE.md layout + rules 1/3, notes atop CET_PLAN and
MODEL_CONSTRAINTS_PLAN, four memories revised (models_stay_plain now allows
vocabulary crates naming no consumer). Todd chose to DOCUMENT the clippy
duplicated_attributes false positive (cet-storage crate doc). NEXT: box 6
(formoxus docs/memory), box 7 (ithell; red until then).

## 2026-12-07: CET_STORAGE boxes 3 and 4 done, by Claude

Todd DELEGATED boxes 3 and 4 ("Go ahead and write Boxes 3 and 4,
committing after you finish 3"), a one-time delegation like earlier ones,
not a change to [[feedback-todd-owns-the-runtime]]. He also decided D:
verify refuses a repeated unique_together, any order. Box 3 committed
70dd8c8 (NOT pushed); it took the FieldDescriptor rename from box 4, since
box 2's tests call it. Box 4 done, UNCOMMITTED: cet's tests green,
cet-examples does NOT compile (apcsp.rs still cet::unique) until box 5, so
just ci red; ithell red until box 7. Found: clippy's duplicated_attributes
(default-on) flags a field named in two unique_together lists, even
different lists; devs will hit it. NEXT: box 5 (Claude), commit box 4.

## 2026-12-07: CET_STORAGE box 2 done

Wrote the tests, NO implementation (none of it has compiled):
cet-storage/tests/storage_descriptor.rs (19), compile_fail.rs + 10 ui cases
with expected messages in doc comments (no goldens, no Cargo.toml: the
crate is Todd's box 3). In cet: tests/descriptor.rs -> field_descriptor.rs
(FieldDescriptor, moved tests gone), key_on_a_variant now cet::min (golden
regenerated), unknown_key.stderr + new storage_key_in_cet hand-written with
the shorter key list (C). examples/tests/models.rs renamed only. So cet's
tests are RED until box 4, by plan. Plan box 2 lists it all; boxes 3/4 got
the messages and dev-deps. NEXT: Todd's boxes 3 and 4.

## 2026-12-07: cet-storage A-C decided

Todd: A cet-storage depends on cet (re-exports `cet::__error`), B crate
renamed from cet-datastore to cet-storage, readers
`cet_storage::StorageDescriptor` and `cet::FieldDescriptor` (rename of
`Descriptor`, + `FieldDescriptorError`), C no pointer arms. Files renamed
CET_STORAGE_DECISIONS.md / CET_STORAGE_PLAN.md, box 1 ticked. NEXT:
Claude's box 2 tests.

## 2026-12-07: cet-storage planned

Todd (in an ithell session): `unique`, `unique_together`, `readonly` and
`computed` mean something only for stored models, so they move to a new
crate in this workspace, `cet-storage` (his name; `use cet_storage as
ds` to shorten). Rule "models stay plain" revised: attributes from
vocabulary crates that name no consumer are fine; `ithell::`/`formoxus::`
are not. Claude wrote CET_STORAGE_DECISIONS.md + CET_STORAGE_PLAN.md (9
boxes), UNCOMMITTED. Checked: facet emits `ns::__attr!(@ns { ns } …)` as
written, and cet's grammar writes `Some("cet")` itself, so an alias works
if cet-storage writes `Some("cet_storage")`. NEXT: Todd decides A
(deps: facet + cet-macros, not cet), B (reader `cet_storage::StorageDescriptor`),
C (cet refuses old keys with a pointer); then Claude's box 2 tests.

## ▶ 2026-12-06 (latest): cet's REF_AND_REPR work is DONE and pushed

Nothing open in cet. Todd switched to ithell (2026-12-06), which can now
use `cet::Ref` and `#[cet::serde]`. cet is published only after ithell's
first table uses them ([[publishing-cet]]). ithell's own edits from these
sessions (B/H revised, boxes 1-2 ticked, the plan/decisions split) are
still uncommitted in ../ithell.

## ▶ 2026-12-05: A-J decided, Ref API agreed

Todd answered A-J; all in REF_AND_REPR_DECISIONS.md. B changed what ithell
had settled: the DATABASE makes keys. A new model has `id: Ref::default()`
(empty key); ithell leaves id and computed fields out on create (Todd's
sketch: `m.without_id()`), and refuses an empty key in any non-id `Ref`.
Any string is a key; its meaning is the reader's. Two new models' ids are
equal (accepted; compare structurally via facet). `has_key()` added. Claude
revised ithell's B and H to match (uncommitted in ../ithell).

API agreed by Todd: `new(impl Into<String>)`, `key()`, `has_key()`,
`Default`, Clone/PartialEq/Eq/Hash/Ord/Debug with no T bound, `Display`,
`FromStr<Err = Infallible>`. He asked for `T: Facet`: PROBED (finding 7) a
bound ON THE STRUCT breaks facet 0.46.5's derive (E0283), so recommended it
on new/Default/FromStr instead; he OK'd it. Box 3 DONE: 21 tests in
cet/tests/reftype.rs + 4 ui cases ref_*.rs (no .stderr yet: one quotes
ref.rs, so goldens come after Todd's box 4). I built a scratch stand-in
`Ref` to check them, AGAINST [[feedback-todd-owns-the-runtime]]; Todd called
it out, the stand-in is deleted and the rule strengthened. Box 4 DONE by Todd (reftype.rs; S settled:
Debug bounded on T: Facet, short name via SHAPE.type_name()); goldens
written, just ci green. Added .vscode/settings.json (copied from formoxus:
clippy as rust-analyzer's check). Box 5 scope AGREED (decisions file, under E,
items 1-8; T: --all-features in CI; U: tests/ui-serde/; V: Password readable
from any JSON). Todd wants Ref's serde form to carry T's name and check it;
W DECIDED std::any::type_name (docs: Ref's serde form
is only safe within one run/build; store something stable instead); X
DECIDED object {"type","key"} (nothing that looks like a RecordId). Box 5
DONE by Claude: cet/tests/with_serde.rs (21), tests/ui-serde/ (2) + runner
compile_fail_serde.rs, serde feature + deps in Cargo.toml, --all-features
in justfile AND ci.yml, CLAUDE.md rule 1. NO implementation written (see
[[feedback-todd-owns-the-runtime]]). 2026-12-06: Todd wrote all three
serde impls (serde_impls mod per type file); 20/21 with_serde pass, only
Ref's `expecting` text off; ui-serde goldens written and read; clippy's
unsafe_derive_deserialize hit facet+Deserialize models (allowed in the
test; trap 5, maybe #[cet::serde] adds the allow). Box 6 DONE, just ci green
(2026-12-06). Box 7 scope agreed (Y facet-json
dev-dep, Z macro adds the unsafe_derive_deserialize allow, AA tests in
cet). Wrote cet/tests/facet_and_serde_agree.rs + tests/common/mod.rs
(agree()): FOUND facet and serde rename_all differ (acronym variants under
every rule; lowercase/UPPERCASE fields). Recorded under H; asked Todd
(recommend: macro applies facet_macro_types::RenameRule per name and writes
explicit serde renames). Todd chose option 1
(facet's names everywhere, though he prefers serde's lowercase/UPPERCASE).
Box 7 DONE: serde_macro.rs (14) + 8 ui-serde cases with messages in doc
comments; plan box 8 spells out the macro for Todd. Todd asked Claude to
SET UP cet-serde-macros (done: crate, syn 3, cet feature + re-export,
signature + docs). Then Todd DELEGATED the body ("just go ahead and write
this", one-time, like box 4 of constraints): Claude wrote serde_impl.rs
(FacetKeys, Meta lists, edit in place). Box 8 DONE, just ci green, 151
tests, 8 goldens read. Unknown rename_all rule: left to facet's derive
(Todd). Box 9 DONE (docs, README, CLAUDE.md rules 1+3,
ithell boxes 1-2 ticked, uncommitted there). Todd then asked for the
mutation check (done, see [[mutation-checking]]; the reminder below is
SATISFIED) and to commit and push cet: DONE 2026-12-06 on main. ithell's
edits (B/H, boxes 1-2 ticked) are still UNCOMMITTED in ../ithell.

## 2026-12-05 (later): Ref<T> and the representation macro, planned

From an ithell session: ithell's decisions B, C, J put two things in cet,
needed before ithell can read a model. Written as TWO files (Todd's new
rule, [[feedback-decisions-and-plan-in-two-files]]):
`REF_AND_REPR_DECISIONS.md` (why, settled points, A-J open with
recommendations, traps) and `REF_AND_REPR_PLAN.md` (10 flat boxes).
Box 1 (Claude's probes) DONE the same session, six findings in the
decisions file: Ref<Self> derives and terminates; T from
`type_params[0]`, compared by `Shape.id` (pointers differ); PhantomData<fn()
-> T> works; transparent impossible (one field max, skip doesn't help);
macro below #[derive] is SILENTLY wrong; its #[serde] must go AFTER the
derive (legacy_derive_helpers). Next: Todd decides A-J (box 2). Notable: cet has NO serde today, so `Email` can't be in a
serde model yet (decision E: optional `serde` feature); the macro needs
`syn`, so its own proc-macro crate behind that feature (F). UNCOMMITTED,
along with a CLAUDE.md "Plans" entry.

The older section below still stands, including the reminder.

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
