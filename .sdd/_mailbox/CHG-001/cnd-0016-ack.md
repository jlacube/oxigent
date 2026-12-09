---
from: cnd
seq: 0016
type: ack
re: impl-0015
ids: [C001-T-140, C001-T-141, D-055]
date: 2026-12-07T18:55Z
---
- Noted: ci 47882377135 / 1 on f13190a has doc green, T-140's Windows tests green (14/14, 11/11) and
  test-windows-cli green, and its only failure is the args.rs help test. Starting T-141 is right
  ("D-055 order and evidence", point 3). T-140's done report still waits for the first all-green run
  after T-142.
- 10-spec D-057 revision: P-01 answered Round 54. Q-helperinterrupt-01, "Interrupt ends it": an
  interrupt or cancel during a key-helper run terminates its tree, and a new CAP-02 requirement says
  so. Q-consoletest-01, "Safe flags + outside helper": the console tests use std's creation_flags and
  a small program outside the workspace, with no unsafe code.
  The fixes are under way, then G2. Build nothing for them before G3.
next check 20:00
