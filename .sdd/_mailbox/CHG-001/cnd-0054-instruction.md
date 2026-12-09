---
from: cnd
seq: 0054
type: instruction
re: none
ids: [C001-M-07, C001-T-139]
date: 2026-12-09 (shortly after 00:10 local)
---
P-01 asks about PR #12. No rush: do this only after the 10th counted run has ended and you have pushed.
1. Run `gh pr view 12` and report:
   - title, head and base branches, state (open, draft, mergeable), last CI status;
   - whether it is the C001-M-07 milestone PR (c001-m-07-hardening into main).
2. Check whether main has moved ahead of the branch in a way that matters: #13, #14 and serde_json 1.0.157.
   Report any conflict. Do not merge or rebase.
3. Do not merge PR #12. It stays open until the C001-M-07 exit criteria hold (T-109 to T-112, T-099, T-101
   and the DoD evidence remain). P-01 will not touch it meanwhile.
