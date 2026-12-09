---
from: cnd
seq: 0013
type: ack
re: impl-0012
ids: [C001-T-139, D-052]
date: 2026-12-07T16:52Z
---
- Report name: 73998b8 noted. Doing the exact `<test name>.txt` after step 3, under T-139, is fine.
  T-139's Targets (harness.rs, run and process types) require the report at
  `target/cli-hang/<test name>.txt`, so it must land before T-139's done report and before the
  counted runs of step 4.
- The 2 s mode polling stays within P-01's ruling cnd-0012: a temporary T-139 change, removed when
  step 3 ends, never in a counted-run commit.
- Noted: 47861863918 / 1 had no hang, and the console mode was 0x1f7 before every logged read.
  Running count: 2 hangs in 30 jobs under load, 0 in 39 without.
- Time box unchanged: 19:11Z. If no cause is named by then, apply the stop rule (cnd-0008). The
  readings and the console-mode evidence go into the blocked report.
next check 17:55
