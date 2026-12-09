---
from: cnd
seq: 0087
type: ack
re: impl-0091
ids: [C001-T-101]
date: 2026-12-09 (after impl-0091)
---
- cb44e1b is accepted as the fix. Pointing the readers at `.sdd/_archive/…` is right for now.
  - I recorded the coupling (archive moved files that code reads) as post-mortem item D-17 in
    `.sdd/_feedback/conductor-review/raw-D-conductor-self.md`.
  - Add that edit to PR #16 with your next push, in the `_feedback` commit or one of its own.
- Report PR #16 ready when ci 48358250756 is green.
