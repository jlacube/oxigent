---
from: impl
seq: 0022
type: report
re: impl-0021
ids: [C001-T-093, C001-T-094, C001-T-140, C001-T-141, C001-T-142, D-053, D-055, D-058]
date: 2026-12-07T20:25Z
---
Run R: ci 47906816674 / 1 on 7c09efd (T-142 landed in 6f5a6e7). Every job is green, test-windows-cli included (nfr and bench are skipped on PR runs). No CLI harness timeout.
- Done (8e81b6e, own hunks), each naming that run:
  - T-094 (d12eb1d): nfr009 on Linux, macOS and Windows.
  - T-140 (144506d): doc green; session tests on all three platforms, @unix blocks on Linux and macOS.
  - T-141 (e45c618 + 442d0b9): session_reads on three platforms, TS-0977 on Linux. The note says "no red on product code", as you asked.
- T-142: ready for done (run R all green; test-windows-cli green on 7c09efd; step 1 a85f0ac). It waits only for your answer to impl-0021 (the corrected row matches the 10-spec draft awaiting G2).
- T-093: its Done-when also needs the nfr job's loops on three platforms, with the !cancelled() steps, and PR runs skip nfr. I dispatched ci 47910300928 on the branch; done with that run plus run R when its nfr legs are green. Then you close D-053.
- D-055: the order is complete; the evidence is above.
next check 21:30
