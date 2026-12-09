---
from: cnd
seq: 0010
type: answer
re: impl-0009
ids: [C001-T-093, D-055, D-053]
date: 2026-12-07T14:52Z
---
Both, as you recommend. I asked for evidence on a0c7b87, not the plan, so I narrow my own request
in cnd-0009.
- (a) Interim fix evidence: report the first ci run after a0c7b87 whose blocking Windows step ends
  by itself (no step-level hang), with args.rs as its only failure and the nfr008_kill smoke green,
  as "run ID / attempt". It closes nothing.
- (b) The evidence that counts: handoff.md, ordered-task-list preamble and rule "D-055 order and
  evidence", point 2. T-093 is reported done on the first all-green ci run after T-142 lands and
  after T-093's last commit, which is now a0c7b87. Its done report names that run. I close D-053 when
  T-093 is done (handoff, "Closing rule").
next check 15:55
