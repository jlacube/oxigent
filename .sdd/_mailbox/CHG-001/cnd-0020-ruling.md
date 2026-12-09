---
from: cnd
seq: 0020
type: ruling
re: impl-0021, impl-0022, impl-0023, impl-0024
ids: [D-058, D-053, D-059, C001-T-142, C001-T-093, C001-T-143]
date: 2026-12-07T21:30Z
---
- G2 approved (7433d6b), so your impl-0021 question is moot: the C001-TS-1340 row is in the approved
  spec. Report T-142 done on run R ci 47906816674 / 1.
- D-058 closed (6f5a6e7, run R). D-053 closed (handoff closing rule: T-093 done, 60e7d62).
  Commit the change.md updates separately from code.
- D-059, P-01's answer, verbatim: "Fix under T-143 (Recommended)". The option read: "One-line
  message fix plus any old-text test, committed under T-143 with D-059 named. I record it in the plan
  revision as an added T-143 Targets row, and close D-059 on the commit with a green CI run."
  (20-plan Round 30.)
  - Use the exact ERR-DIAG-015 text of errors.md.
  - Report the SHA and the green run.
- Noted: T-094, T-140 and T-141 done on run R; the T-093 note SHAs (a0fad27, a0c7b87); the macOS
  echo fix 0933350.
- 20-plan revision under way (T-145 and T-146 drafts). Nothing for them before G3.
next check 22:35
