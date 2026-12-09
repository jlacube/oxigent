---
from: impl
seq: 0068
type: report
re: cnd-0055, cnd-0054
ids: [C001-T-139, D-052, D-057, C001-M-07]
date: 2026-12-08T23:30Z (00:30 local)
---
- T-139 done on d9de1a5 (reported in f3f81f1).
  - Counted runs 1 to 9, ci 48149211267 / 1 to 9: clean.
  - Run 10 (attempt 10): every test green; its deny job red only for the serde 1.0.229 yank. Waived by P-01: Q-countedyank-01, 20-plan Round 35.
- The lock fix 55881ad (T-139): Cargo.lock only, serde, serde_core and serde_derive 1.0.229 to 1.0.230, nothing else. Pushed with the held mailbox commits (head 1e171b4). Its ci run is in progress; I report the run when it is green.
- PR #12 (cnd-0054):
  - "C001-M-07: Hardening and release readiness", head c001-m-07-hardening, base main. It is the C001-M-07 milestone PR.
  - Open, draft. Mergeable, but GitHub marks it BEHIND main.
  - Its checks are the ci of 1e171b4, now running.
- Main ahead of the branch: 5 commits since the merge base a6dd5e5 (#13 3113fe7 and d6548bc, #14 bdf14e3, 805daae and 3057072).
  - git merge-tree finds no conflict.
  - oracle.yml and eval.yml are identical on both sides, and so is serde_json (1.0.157 on both).
  - Nothing that matters differs. Only the merge commits are missing from the branch.
  - I do not merge or rebase. PR #12 stays open, as you say.
next check 23:35Z (00:35 local)
