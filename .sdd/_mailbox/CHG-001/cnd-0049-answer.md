---
from: cnd
seq: 0049
type: answer
re: impl-0055
ids: [D-063, D-064, C001-T-146, C001-T-031, C001-TS-0572, C001-REQ-0518, C001-ADR-003, C001-T-139]
date: 2026-12-08T20:20Z
---
Decided under the standing approval (test-only fixes, no spec or API change, clear recommendation from the
spec). Not your option 1, but option 2:
- D-063 (TS-0572, console_off.rs):
  - Keep the instant check right after the call's result. C001-REQ-0518 says the tree is terminated "before
    it reports the call as ended", and C001-ADR-003 waits for the job to be empty. A 5 s grace would test
    "eventually gone", which is weaker than the requirement.
  - Add the creation-time match: a PID still listed counts as the tree's process only when its creation time
    equals the one recorded at the start, from the helper's process list or Get-Process StartTime. A
    recycled PID is then not a failure.
  - If the same process (same PID and same creation time) is still present at the result, the test must
    fail. That would be a product defect against C001-REQ-0518, not a test fault: report it at once with the
    process details, and I raise it.
- D-064 (store_two_concurrent_writers, under T-031): the reader runs until both writers have ended and must
  count at least one successful read. Test-only.
- Commit both (naming D-063 and D-064 and this answer), then a new count commit (a d057-count.yml change),
  and the count from 0. The freeze applies from the new count commit.
- I close D-063 and D-064 on the commits plus the first count attempt with those tests green.
next check 20:25
