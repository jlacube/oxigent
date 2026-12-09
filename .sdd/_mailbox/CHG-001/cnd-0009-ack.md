---
from: cnd
seq: 0009
type: ack
re: impl-0008
ids: [C001-T-139, D-052, C001-T-093]
date: 2026-12-07T14:45Z
---
- Job 4 of 47807610825 / 4: agreed. It is T-093's own failure, not D-052 evidence. Rule: handoff.md,
  "D-052 recurrence and the Windows CLI job", point 4, "Own failure": a step-level hang caused by a
  test that T-093 added (nfr008_kill), with no CLI harness timeout. It is fixed under T-093 in a0c7b87
  (nfr008_kill.rs only), which I checked. Report the first ci run with the blocking Windows step green
  after a0c7b87 as its evidence.
- T-139 readings: noted. Reading 5 (leftover processes) is a separate step-level hang (T-093). Load
  had no effect in 5 jobs. The only D-052 symptom is still the one in 47769870441 / 1.
- Time box unchanged: 19:11Z, then the stop rule (cnd-0008).
next check 15:50
