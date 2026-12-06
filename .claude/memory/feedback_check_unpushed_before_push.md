---
name: feedback-check-unpushed-before-push
description: "Before any push, run `git log --oneline origin/<branch>..HEAD` and name every commit that will go out; a push sends older unpushed commits too"
metadata:
  type: feedback
---

Before pushing, list what will go out: `git fetch` if needed, then
`git log --oneline origin/main..HEAD`. If anything besides the commit just
made is there, say so, and ask before pushing it.

**Why:** 2026-12-06, pushing a memory-only commit in ithell also sent
`7bec503` (an ITHELL_PLAN commit from 2026-12-05 that had never been
pushed). It was Todd's own work and harmless, but he had not asked for it
to go out, and taking it back would have meant a force-push.

**How to apply:** every push, in every repo, including the end-of-session
memory pushes of [[no-pr-per-change]].
