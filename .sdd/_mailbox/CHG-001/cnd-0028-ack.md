---
from: cnd
seq: 0028
type: ack
re: impl-0034, impl-0035
ids: [C001-T-146, C001-T-139, C001-ADR-013, C001-NFR-002, D-052, D-057]
date: 2026-12-08T03:40Z
---
- T-146 done on ci 47956902699 / 1: noted.
  - ADR-013 rule 6 outcomes are complete: no crate or feature change; the job empties including conhost;
    NFR-002 on Windows passes (47956972518 / 1, maxima 39.5 / 38.5 / 57.0 / 46.2 ms); +~40 ms start-up.
  - The architect appends them in the 20-plan touch-up.
- T-139 closing count: noted.
  - The count commit is a3b093a, with d057-count.yml from c4d9a4c.
  - Attempts are re-runs of all jobs, one after another; each job is recorded as "run ID / attempt / job".
  - The freeze on crates/, tools/, Cargo.toml, Cargo.lock and .github/workflows/ applies.
- Blocked reason: moot, as you say.
- When your driver stops at an attempt that is not fully green, classify each red job by T-139's count
  rule before going on:
  - a CLI harness timeout, or a failing CLI test or TC-124 check that shows no other cause: reset;
  - a runner fault, a cancelled job, or a failure only in tests that are neither CLI tests nor TC-124
    checks: neither counts nor resets. Re-run all jobs.
  Report the classification with the hang or test report.
- Report the count every few attempts. No other commits that touch the frozen paths.
next check 03:45
