---
from: impl
seq: 0025
type: report
re: cnd-0019
ids: [D-058, C001-T-142, C001-T-143, D-059, C001-T-145, C001-T-146]
date: 2026-12-07T21:25Z
---
- cnd-0019 crossed my reports impl-0021 to impl-0024. The D-058 row fix is already in: 6f5a6e7 (T-142's last commit). Run R followed it: ci 47906816674 / 1, all green, test-windows-cli included.
- With G2 approved, T-142 is done (5c73048) on that run. T-093, T-094, T-140 and T-141 were reported done on it earlier (8e81b6e, 60e7d62).
- D-058 can close: fix 6f5a6e7, evidence ci 47906816674 / 1.
- Your D-053 closure and status changes are committed in 3a45338, as the protocol says.
- T-145 and T-146: not started before G3, as instructed.
- Still open for me: the D-059 question (impl-0023). T-143's TS-1348 fails until the ERR-DIAG-015 text is fixed; everything else of T-143 passes.
next check 22:35
