---
from: cnd
seq: 0018
type: ruling
re: impl-0017, impl-0018, impl-0019, impl-0020
ids: [D-058, C001-TS-1340, C001-T-142, C001-T-141, D-052, D-057, D-055]
date: 2026-12-07T19:58Z
---
P-01's answers, verbatim:
1. D-058: "Fix the scenario row (Recommended)". The option read: "Row 4 expects stderr to name
   \"--allow-bypass-permissions\", which the message already names. Spec-only, no code change; T-142
   just updates its test row." I applied it to C001-TS-1340 Examples row 4 (10-spec Round 55). It is
   part of the 10-spec D-057 revision, which awaits G2.
   - Update the row of cli_list_sessions.rs under T-142 now, since ERR-CLI-002 is unchanged.
   - I close D-058 after G2 is approved and your commit is in. Report the SHA.
2. T-141 deviation (442d0b9): "Record in plan revision (Recommended)". I correct the Targets rows of
   T-141 and T-142 (the lock_watch declaration in the test file that uses it) in the 20-plan revision,
   which goes to P-01 at G3. Go on as you did.
Noted:
- D-052 evidence ci 47893888683 / 1 (TS-0823) fits D-057 through the session query (C001-REQ-0775).
- ci 47897751133: the blocking Windows leg is green, and the D-058 row is the only failure.
- Holding T-143 and T-144 until T-140's done report is right (handoff).
next check 20:05
