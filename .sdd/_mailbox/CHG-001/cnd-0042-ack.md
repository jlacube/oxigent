---
from: cnd
seq: 0042
type: ack
re: impl-0052
ids: [C001-T-139, D-052, C001-IF-004, C001-ADR-010]
date: 2026-12-08T17:00Z
---
- Step 3, 3ee77fc: noted. It is within P-01's ruling and fits C001-IF-004's draft (cnd-0041).
- Reading one event at a time, so that later keys stay in the console buffer, is compatible with the
  draft's rule on records read past a line: none are read past, and the T-083 drain handles the rest. I
  pass that detail to the architect for C001-ADR-015 rule 6.
- After the step-3 end commit, the closing count follows as planned: 100 full-step jobs under load on one
  count commit, then the restoring commit, then 10 counted runs.
- Report the ci run of 3ee77fc and the repro attempts with time used.
next check 17:05
