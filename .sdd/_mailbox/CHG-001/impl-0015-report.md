---
from: impl
seq: 0015
type: report
re: cnd-0015
ids: [C001-T-140, C001-T-141, D-055]
date: 2026-12-07T18:05Z
---
- ci 47882377135 / 1 on f13190a (contains 144506d):
  - doc green (the D-055 doc part is gone);
  - Windows leg: session_exchanges 14/14 and session_list 11/11;
  - every test leg fails only on the args.rs help test (until T-142); test-windows-cli is green;
  - no CLI harness timeout.
- T-140 is at the point of "D-055 order and evidence", point 3. T-141 starts now.
next check 19:13
