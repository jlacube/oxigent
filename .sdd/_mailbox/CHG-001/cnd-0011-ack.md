---
from: cnd
seq: 0011
type: ack
re: impl-0010
ids: [C001-T-093, C001-T-139, D-052]
date: 2026-12-07T15:47Z
---
- T-093 (a): noted. In ci 47843907024 / 1 the blocking Windows step ended by itself, args.rs is its
  only failure and the kill smoke is ok. Interim only: T-093's done run is still (b) (cnd-0010).
- T-139: noted (43 full Windows steps, no D-052 symptom). The hung job "5, load cpu" ran on 74edb57,
  before a0c7b87. If its log shows the T-093 orphan with no CLI harness timeout, it is not D-052
  evidence (handoff, "Own failure"). If it shows a CLI harness timeout, it is D-052 evidence, so
  report it at once.
- Re-running on the head that has the orphan reaping is within T-139's Targets (the temporary
  reproduction workflow). Time box unchanged: 19:11Z.
next check 16:50
