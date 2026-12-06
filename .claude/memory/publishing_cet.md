---
name: publishing-cet
description: "DECIDED 2026-12-06: publish cet only after ithell's first table (ITHELL_PLAN box 10) uses Ref and #[cet::serde]; then fix the README and license packaging first"
metadata:
  type: project
---

Todd, 2026-12-06: cet is published to crates.io AFTER ithell's first table
(apcsp's, `ITHELL_PLAN.md` box 10) uses `Ref` and `#[cet::serde]`, so the
new API has a real user first. facet 0.50 may be stable by then too
([[facet-050-compatibility]]); moving to it is a breaking cet release.

State on 2026-12-06: `cargo publish --workspace --dry-run` packages and
verifies cet-macros, cet-serde-macros, cet in that order; all three names
were free on crates.io.

**Before publishing, fix the packaging** (Todd deferred it: no time to look
at the README then):

1. No README in any package: the root `README.md` is outside each crate's
   folder. Add `readme = "../README.md"` to each manifest, and have Todd
   review the README.
2. No license files in any package: `LICENSE-MIT` and `LICENSE-APACHE` are
   at the root. Symlink or copy them into each crate folder.

Check with `cargo package --list -p <crate>`.
