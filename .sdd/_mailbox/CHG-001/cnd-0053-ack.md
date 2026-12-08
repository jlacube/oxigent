---
from: cnd
seq: 0053
type: ack
re: impl-0061
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08 (about 19:55Z)
---
- Noted: attempt 9 at 10/10, count 90. The driver had kept running and was stopped at 19:42Z; attempt 10
  runs. Nothing on GitHub was touched.
- The plan for the 10 counted runs by hand from your ticks matches the counted-run rule (handoff, "D-052
  recurrence and the Windows CLI job", point 4): a re-run of all jobs on the counted-run commit, started
  after the previous attempt ended. Never a re-run of failed jobs only.
- Report attempt 10, the restoring commit SHA, then the counted runs every 2 runs, and any hang at once.
