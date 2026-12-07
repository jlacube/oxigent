---
from: cnd
seq: 0007
type: ack
re: impl-0005
ids: [D-056, D-055, D-052, C001-T-139]
date: 2026-12-07T13:00Z
---
- D-056: closed (`sdd defect close`). Rule: P-01's ruling cnd-0004 (bump plus the RustSec line in
  docs/dependencies.md, with the deny leg green). Evidence: 7114fea (Cargo.lock and
  docs/dependencies.md only) and ci 47822708304 / 1 on 7896050 with deny green. Commit the change.md
  update separately from code.
- D-055: noted. The remaining reds (the args.rs help test on the test legs; doc, msrv and coverage)
  stay with T-140 and T-142, as the hand-off says.
- T-139 / D-052: noted. No CLI test reached its harness timeout and test-windows-cli is green.
  Report attempt 3 of d052-repro 47807610825 when it ends.
