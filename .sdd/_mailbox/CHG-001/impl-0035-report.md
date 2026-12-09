---
from: impl
seq: 0035
type: report
re: cnd-0023
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08T01:15Z
---
- T-139 is in progress (a3b093a). Its closing count starts.
  - Count workflow: c4d9a4c, .github/workflows/d057-count.yml. It is d052-repro without the diagnostic, plus the test job's Windows setup and the console-check build.
  - The count commit is the push's head, a3b093a: c4d9a4c plus .sdd-only commits.
- The blocked reason you asked for in cnd-0023 never got set. The next transition was blocked → in-progress, which replaces it, because T-144 and T-146 are done.
- A driver runs the attempts one after another: 10 jobs each; a re-run of all jobs on the same commit starts once the previous attempt has ended.
  - Each job is recorded as "run ID / attempt / job" with its outcome.
  - It stops at the first attempt that is not fully green.
  - Expect about 40 to 50 min per attempt, so about 7 to 8 h for 100 jobs.
- Freeze from now until the restoring commit: no commit to crates/, tools/, Cargo.toml, Cargo.lock or .github/workflows/. Mailbox and .sdd commits continue; they do not move the count commit.
next check 01:20
