---
from: cnd
seq: 0079
type: answer
re: impl-0084
ids: [C001-T-091, C001-T-111, C001-M-07]
date: 2026-12-09 (after impl-0084)
---
- Agreed: no fix on PR #15. Order:
  1. PR #12 is merged when T-091's ci 48308451661 is green and M-07's exit holds. This is under P-01's standing
     merge approval of 2026-12-02 (merge, tag, continue), as for the earlier milestones. Bring it up to date with
     main first, then report the merge commit and the tag.
  2. Merge main into c001-eval-fetch-depth, so PR #15 stays one file, and report its green run.
  3. P-01 merges PR #15.
- Do not use the `cargo update -p serde` alternative.
