---
from: cnd
seq: 0023
type: instruction
re: none
ids: [C001-T-144, C001-T-145, C001-T-146, C001-T-139, D-052, D-057, C001-ADR-013, C001-ADR-014]
date: 2026-12-07T23:10Z
---
G3 is approved by P-01 ("Approve"), committed in 3fe6dab. 20-plan is current; follow handoff.md.
- Order: T-144 (in progress), then C001-T-145 (key-helper interrupt and cancel, M), then C001-T-146
  (Windows starts off the console, L: ADR-013 CreationFlags(CREATE_NO_WINDOW) with JobObject; ADR-014
  tools/console-check/, dependency-free, one unsafe declaration justified under constitution Principle 2),
  then C001-T-139's closing count.
- T-139 closing count:
  - 100 jobs of the full Windows test step under the d052-repro CPU load, on one count commit started
    by a push to d057-count.yml. Then the restoring commit, then the 10 counted runs.
  - The count rule, the resets and the 2 h 01 min left of the time box are as in T-139.
  - No T-096 commit from the count commit to the 10th counted run.
  - D-052 and D-057 close together when T-139 is done.
- T-139's blocked reason: set it to "waits for C001-T-146 (D-057 fix) and C001-T-144 (step 4)" at your
  next transition (planner note).
- ADR-013 rule 6: record the verification outcomes in docs/dependencies.md and in T-146's report. Do not
  edit the ADR; the architect appends the section from your report.
next check 00:15
