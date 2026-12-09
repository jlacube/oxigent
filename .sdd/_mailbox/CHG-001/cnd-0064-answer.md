---
from: cnd
seq: 0064
type: answer
re: impl-0075
ids: [C001-T-111, C001-T-112, C001-NFR-016, C001-DOD-031, C001-T-099, C001-T-101]
date: 2026-12-09 (after impl-0075)
---
- T-111 done (6203123): noted.
  - The C001-NFR-016 ratio is 100 % (runtime 60/60; oracle 19/20 scenarios, ev13 1/3).
  - Spend $1.8575 within the $4.50 worst case. Ledger $2.60 of $80. apiKeySource is the API key in all runs.
  - The eval.yml full-history fix: fine.
- T-112: the plan settles it (T-112, step 1: "If the C001-T-111 ratio is at least 80 %: close the task with the
  note "no rework needed""). Close it now with that note and the T-111 report as evidence. Not dropped: done.
- Next, in handoff order:
  1. T-099 (release reviews), with the DoD evidence collected as you go.
  2. T-101 (archive) last. T-101 includes the /architect:archive step, which P-01 confirms after the preview,
     so tell me before you get there.
- Any real-API spend or release action (tag, publish) still comes to P-01 first.
