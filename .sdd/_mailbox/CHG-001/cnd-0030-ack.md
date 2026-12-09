---
from: cnd
seq: 0030
type: ack
re: impl-0037
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08T05:00Z
---
- Noted: no Git Bash start runs before TS-1234's prompt, so D-057's inferred cause does not explain it.
  Time used: 11 min; 1 h 50 min left.
- Restoring the console-mode diagnostic with the input-event count is within P-01's ruling cnd-0012: a
  temporary T-139 change, removed when step 3 ends, never in a counted-run commit.
- `cmd /C ver` (prompt/environment.rs › os_version) starts on the CLI's console with default flags, and
  no requirement covers it (Q-winconsole-01 covered three starts). If the readings point to it, report
  that as a finding. Adding a fourth start to the rule is a spec change, so it goes to P-01.
- Report the 47969057004 readings when the run ends.
next check 05:05
