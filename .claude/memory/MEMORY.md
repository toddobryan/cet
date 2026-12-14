> Memory for the `cet` repo. Split from formoxus on 2026-12-04 with its history; formoxus's own `.claude/memory/` (in `../formoxus`) still holds the wider design reasoning these files link to, e.g. [[models-stay-plain]].

**Index rule: one line per entry, under ~200 chars. Detail goes in the topic file, never here.**

## Start here / how Todd works
Copied from formoxus's memory on 2026-12-04; where they say "formoxus", read "this repo" too.
- [**START HERE: next session**](next_session.md) — 2026-12-14: Password Serialize too (N); 2026-12-13: Ref serde = bare key (M, reverses W/X); 2026-12-10: #[cet::serde] copies `default` (K), defaults (L)
- [User role](user_role.md) — Todd writes core library code; I write tests, plans, memory, investigate; he edits the same files concurrently — re-read first
- [Todd owns the runtime](feedback_todd_owns_the_runtime.md) — RECURRING: NO scratch stand-in of code he will write, not even "to check tests"; plans give what, why, traps; no finished code unless he asks; tests ahead: NO implementation; docs + dev-facing messages are MINE
- [Show scope before writing code](feedback_show_scope_before_writing_code.md) — RECURRING: a "yeah" is not approval to write code; say what would change, then wait
- [Reply format](feedback_numbered_not_bulleted.md) — replies: NUMBERS for him to act on, LETTERS to respond to, no bullets
- [Decisions and plan in two files](feedback_decisions_and_plan_in_two_files.md) — FOO_DECISIONS.md (why) + FOO_PLAN.md (flat boxes), open side by side; never nest boxes
- [Plan task-list format](feedback_plan_task_list_format.md) — plans render in VS Code preview: `- [ ] **N.** …` + blank line before lists
- [Plans spell out the why](feedback_plans_spell_out_the_why.md) — steps Todd implements get full plain sentences, not telegraphic shorthand
- [Straight double quotes](feedback_straight_quotes.md) — emitted text quotes values with straight double quotes, never curly or single
- [Dev vs user](dev_vs_user_vocabulary.md) — "dev" builds an app, "user" uses that app; correct Todd when he slips
- [Check unpushed before push](feedback_check_unpushed_before_push.md) — `git log origin/main..HEAD` first; a push sends older unpushed commits too
- [No PR per change](no_pr_per_change.md) — commit/push only when told; memory rides along mid-work, but at END of a session commit+push it by default; `just hooks` once per clone
- [Hard to misuse, then docs](feedback_hard_to_misuse.md) — a wrong use that compiles: reshape the API so it takes effort; docs are the fallback
- [One function, not two](feedback_one_function_not_two.md) — extend an existing function over adding a near-duplicate
- [Raise parked gaps when built on](feedback_raise_parked_gaps_when_built_on.md) — new code on a path a known-limitation comment warns about: say so
- [Radical refactors on a branch](feedback_radical_refactors_on_a_branch.md) — big refactor on a branch: one breaking change beats many green steps
- [Models stay plain](models_stay_plain.md) — no consumer-named attributes (formoxus::, ithell::) on models; vocabulary crates naming no consumer (cet::, cet_storage::) may (revised 2026-12-07)
- [Publishing cet](publishing_cet.md) — DECIDED: publish after ithell box 10 uses Ref + #[cet::serde]; fix README + license packaging first; cet-storage after cet

## Gotchas
- [Toolchain pin & goldens](toolchain_pin_and_goldens.md) — 1.100.1 + rust-src pinned (bumped 2026-12-05, with apcsp); a golden flips on another stable OR missing rust-src
- [rust-version floor](rust_version_floor.md) — 1.100 (smallvec rc.1 via facet-reflect), no msrv job until the pin passes it; resolver 2 ignores rust-version
- [Mutation checking](mutation_checking.md) — cargo-mutants INSTALLED 2026-12-06, use it; cet's first check done, 1 equivalent survivor
- [Mutation restore keeps the mutant](mutation_restore_mtime.md) — restoring a file by moving a backup back leaves an old mtime; touch it
- [Scratch copies need their own target](scratch_copies_need_their_own_target.md) — a copy sharing the repo's `target` reads stale builds as fresh
- [facet 0.50 compatibility](facet_050_compatibility.md) — stay on 0.46.5 until 0.50 is stable; rc.7 changes `Attr` fields to methods (box 2)

## cet
- [cet crate](cet_crate.md) — DECIDED 2026-11-29: value types (Email, Password first) live in facet-only crate `cet`, every cet type a formoxus built-in, NO feature gate
- [Model constraints split](model_constraints_split.md) — DECIDED 2026-12-04 (CET_PLAN K-Q): which constraints go on the model as `cet::` / `cet_storage::` (2026-12-07), which on the type, which in `table!`/`form!`
- [cet constraints probe](cet_constraints_probe.md) — PROVEN 2026-11-25, RE-PROBED 2026-12-04: `__attr!` protocol (value `| 1`, no `=`), unique_together, generics, cet-macros; 0.50-rc.7 same; 2026-12-05: reader needs NO unsafe
- [Dev-defined constraints](dev_defined_constraints.md) — IDEA Todd 2026-12-05, undesigned: devs create their own constraint attributes; open questions in MODEL_CONSTRAINTS_PLAN "Later"
