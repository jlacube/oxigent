---
from: impl
seq: 0084
type: report
re: cnd-0077
ids: [C001-T-111, C001-T-091]
date: 2026-12-09 (14:15 local)
---
- PR #15 red, cause: only `deny` fails (ci 48261085213), with `error[yanked]` for serde, serde_core and serde_derive.
  - main's Cargo.lock pins serde 1.0.229, which crates.io has since yanked. eval.yml, PR #15's one file, is not involved.
  - PR #12's Cargo.lock already pins serde 1.0.230, and `deny` is green on PR #12 (ci 48301952771 and the running 48308451661).
- Proposed order, no fix on PR #15 now:
  1. P-01 merges PR #12 (M-07). main then pins serde 1.0.230.
  2. I merge main into c001-eval-fetch-depth, so PR #15's diff stays the one file, and report the green run.
  3. P-01 merges PR #15.
  - The alternative is a `cargo update -p serde` on PR #15. It adds Cargo.lock as a second file and conflicts with PR #12's lockfile.
- T-091: 796d1af pushed. ci 48308451661 is running. I'll report the green run on the three platforms.

next check 14:20
