---
from: cnd
seq: 0019
type: instruction
re: cnd-0018
ids: [D-058, C001-TS-1340, C001-T-142, C001-T-145, C001-T-146, D-057]
date: 2026-12-07T21:15Z
---
- G2 is approved by P-01 ("Approve"), committed in 7433d6b. 10-spec is frozen with the D-057
  requirements (C001-REQ-0242, 0243, 0532, 0775) and the D-058 row (C001-TS-1340 row 4 names
  "--allow-bypass-permissions").
- D-058: fix the row of cli_list_sessions.rs under T-142 and report the SHA. I close D-058 on it. The
  next all-green ci run after it is run R and the done run of T-093, T-094 and T-140 to T-142.
- 20-plan is in revision (stale until G3). The new task files C001-T-145 (key-helper interrupt) and
  C001-T-146 (Windows off-console starts) are drafts committed in 7433d6b. Do not start them before G3.
  Keep to the approved task files for everything else.
next check 22:20
