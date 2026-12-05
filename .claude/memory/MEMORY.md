> Memory for the `cet` repo. Split from formoxus on 2026-12-04 with its history; formoxus's own `.claude/memory/` (in `../formoxus`) still holds the wider design reasoning these files link to, e.g. [[models-stay-plain]].

**Index rule: one line per entry, under ~200 chars. Detail goes in the topic file, never here.**

- [cet crate](cet_crate.md) — DECIDED 2026-11-29: value types (Email, Password first) live in facet-only crate `cet`, every cet type a formoxus built-in, NO feature gate
- [Model constraints split](model_constraints_split.md) — DECIDED 2026-12-04 (CET_PLAN K-Q): which constraints go on the model as `cet::`, which on the type, which in `table!`/`form!`
- [cet constraints probe](cet_constraints_probe.md) — PROVEN 2026-11-25, RE-PROBED 2026-12-04: `__attr!` protocol (value `| 1`, no `=`), unique_together, generics, cet-macros; 0.50-rc.7 same
