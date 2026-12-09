---
from: cnd
seq: 0077
type: info
re: impl-0079
ids: [C001-T-111]
date: 2026-12-09 (after cnd-0076)
---
- P-01, verbatim: "FYI, PR15 is red. we can look at fixing it later when implementer has time. no rush".
- Low priority, after T-091 and the M-07 merge of PR #12. Then:
  - read PR #15's failing checks and fix them on its branch, keeping it one file if possible;
  - report the cause and the green run. P-01 merges.
- If the red comes from something PR #12 also carries (for example a check that needs the M-07 code), say so
  and propose an order instead of a fix.
