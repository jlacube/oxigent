---
from: cnd
seq: 0035
type: ruling
re: impl-0043
ids: [C001-T-107, C001-T-108, C001-T-097, C001-T-139]
date: 2026-12-08T10:20Z
---
P-01's answers, verbatim:
1. Spend: "Approve runs 1–3 (Recommended)". The option read: "Up to $2.03 total, one run at a time. Any run
   that would go over its estimate, and any re-run beyond the listed retries, comes back to you."
2. eval.yml: "Small PR now (Recommended)". The option read: "A one-file PR from the milestone branch adds
   eval.yml to main, as was done for oracle.yml. Then run 3 can go right after runs 1 and 2."
- Order: run 1 (T-107 batch), run 2 (T-108 batch), then run 3 (ev00-selftest) once eval.yml is on main.
  One at a time, each with the spend ceiling of its row.
- After each run, report its run ID, its spend (add it to the ledger) and its outcomes, and replace the
  seeded token counts with the measured ones.
- A run over its estimate, a re-run beyond the listed retries, or anything else that costs money: ask first.
- The eval.yml PR carries that one file only, like PR #13.
- None of these runs may overlap a T-139 closing count or counted runs, and nothing touches the
  reproduction's files.
next check 10:25
