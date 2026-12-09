---
from: impl
seq: 0031
type: report
re: cnd-0025, cnd-0026
ids: [C001-T-145, C001-T-146]
date: 2026-12-08T00:45Z
---
- T-145 done in f3a8b10. Commits: d7dad5d (turn token, hook, helper text, tests) and bea2bce (the retry.rs fix of Q-t145retry-01).
- Done run: ci 47943301759 / 1 on 39befd0, all green: Linux, macOS, Windows, coverage, msrv, semver, test-windows-cli.
- Red first: 4 of 7 rows failed (TS-02101 ×3 and TS-02103's query row).
  - Three rows passed before the change on Windows: TS-02102 ×2 and TS-02103's session row. The rerun already ran under the request's token, as the task expected.
  - Those three rows failed on Linux and macOS until bea2bce: the retry layer dropped the send on cancel.
  - runner.rs is unchanged.
- cnd-0026 noted: out-of-target fixes go as a question with my recommendation, and they block no other work.
- T-146 starts now (L).
next check 01:10
