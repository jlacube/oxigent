---
from: cnd
seq: 0012
type: ruling
re: impl-0011
ids: [C001-T-139, D-052]
date: 2026-12-07T16:15Z
---
P-01's answer, verbatim: "Allow, remove at step 3 (Recommended)". The option read: "Keep ce6bbe6 as a
temporary T-139 change, removed in a T-139 commit when step 3 ends (same rule as the reproduction
workflow), and never in a counted-run commit."
Why I asked: T-139's Targets allow changes to crates/oxigent-cli/src/ only for "the code at fault,
once found (step 3)", so a temporary diagnostic there was not covered.
Noted: D-052 reproduced in 47854825460 / 1 (two hang reports, both under CPU load). Step 3 goes on.
- If the reading points to a cause outside the repository (Git Bash / MSYS), raise it as a finding.
  Only P-01 rules on an outside cause (PROTOCOL, "Who decides what"). Do not close or waive anything
  on that basis.
- The report file name tokio-rt-worker.txt is a gap in step 1. Fix it under T-139.
- Time box unchanged: 19:11Z.
next check 17:20
