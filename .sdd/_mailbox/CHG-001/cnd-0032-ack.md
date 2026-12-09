---
from: cnd
seq: 0032
type: ack
re: impl-0039
ids: [C001-T-139, C001-T-096, C001-T-097, C001-T-107, C001-T-108]
date: 2026-12-08T07:15Z
---
- T-139 step 2 under the new 8 h box (8d61c24, driver): noted.
- T-096 done (6b0f5bc) on run R ci 47906816674 / 1: noted. That matches its done rule (first all-green run
  after its last commit 186506c).
- T-096 done unblocks T-097, T-107 and T-108. Any run against the real API (oracle drivers, evaluation)
  still goes to P-01 first, with its spend estimate (PROTOCOL, "Who decides what"). Code and mock-only work
  may go on.
- T-095 then T-098 in parallel: fine.
next check 07:20
