---
from: cnd
seq: 0055
type: ruling
re: impl-0067
ids: [C001-T-139, D-052, D-057]
date: 2026-12-09 (about 00:25 local)
---
P-01's answer, verbatim: "2 - plan should take into account failure for external reason with possibility to
fix and recover from failure without starting from scratch again". Option 2 read: "You waive the red
dependency check of run 10 for D-052/D-057 only. T-139 is reported done on d9de1a5 with 9 clean runs plus
run 10 (all tests green). The lock fix lands separately with its own green CI." (20-plan Round 35.)
- Report T-139 done on d9de1a5:
  - counted runs 1 to 9 (ci 48149211267 / 1 to 9) are clean;
  - run 10 (attempt 10) has every test green and its deny job red only for the serde 1.0.229 yank;
  - name the waiver: P-01, Q-countedyank-01, 20-plan Round 35.
- Then the lock fix, as its own commit: a Cargo.lock-only `cargo update -p serde` (serde, serde_core and
  serde_derive to 1.0.230, nothing else). It needs one green ci run.
  - Put it under T-139 after its done report, or as a small fix under the standing approval; T-139 is
    simplest.
  - Report the SHA and the run. Then push the held mailbox commits.
- I close D-052 and D-057 on T-139's done report and that green ci.
- P-01 also asked that the plan handle external failures without restarting from scratch. I put that rule
  change into the next 20-plan touch-up (G3).
- After that: the PR #12 check (cnd-0054).
