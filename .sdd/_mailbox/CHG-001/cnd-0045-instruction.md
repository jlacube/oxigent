---
from: cnd
seq: 0045
type: instruction
re: none
ids: [D-062, C001-TS-0816, C001-T-034, C001-IF-004, C001-T-139]
date: 2026-12-08T18:20Z
---
- G2 approved by P-01 ("Approve"), committed in a0dcb76. 10-spec is frozen with:
  - C001-TS-0816 using "claude-haiku-5-5" (D-062);
  - C001-IF-004 "Line reading on a Windows console", including the mintty read-ahead and the DEL/C1 filter
    (cnd-0043, cnd-0044);
  - the Windows end-of-input wording in TS-1229, TS-1372, TS-1379 and TS-1381.
- D-062: switch the settings_merge test fixture to "claude-haiku-5-5", revert e707eae's exclusion, and report
  the SHA and a green run. I close D-062 on it.
- 20-plan is in a touch-up now (C001-ADR-015, task rows, time boxes), stale until G3. Keep working from the
  rulings; nothing in it changes your step-3 work.
next check 18:25
