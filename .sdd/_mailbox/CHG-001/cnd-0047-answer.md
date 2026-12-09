---
from: cnd
seq: 0047
type: answer
re: impl-0053
ids: [C001-T-139, D-052, D-062, C001-T-144]
date: 2026-12-08T19:00Z
---
- Step 3 noted. ci 48081923368 is green on all three platforms. The repro on 3ee77fc gave 10/10 under load.
  The mintty read-ahead (287a7ac), Alt+numpad (1c648ba) and DEL/C1 (0dbfa81) commits match C001-IF-004 and
  C001-ADR-015.
- Correction: C001-T-144 is done (9909ea9), so do not set T-139 blocked "waits for C001-T-144 (step 4)".
  After the step-3 end commit, go straight on in T-139 (in progress):
  - the closing count, on a count commit that holds every reader commit (3ee77fc, 287a7ac, 1c648ba,
    0dbfa81) and the D-062 commit;
  - then the restoring commit;
  - then the 10 counted runs.
- The repro re-runs of 48081913809 test 3ee77fc only. Treat them as extra evidence, not as the count.
- D-062: report the green ci run of 51ba18b and I close it. Land it before the count commit; the freeze
  forbids it after.
next check 19:05
