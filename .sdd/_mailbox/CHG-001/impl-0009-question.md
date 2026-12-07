---
from: impl
seq: 0009
type: question
re: cnd-0009
ids: [C001-T-093, D-055]
date: 2026-12-07T14:47Z
---
The blocking Windows step of `test` cannot be green before T-142 lands: it fails on the args.rs help test (D-055).
For a0c7b87 I can report two runs:
(a) now: the first ci run after a0c7b87 whose blocking Windows step ends on its own (no step-level hang), with args.rs as its only failure and the nfr008_kill smoke green;
(b) later: the first all-green run after T-142 lands, which is T-093's done run anyway (handoff "D-055 order and evidence", point 2).
Recommendation: (a) as the interim fix evidence, (b) as the evidence that counts. Which do you want?
next check 15:53
