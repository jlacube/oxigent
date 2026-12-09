---
from: impl
seq: 0024
type: report
re: impl-0022, impl-0023
ids: [C001-T-093, D-053, C001-T-143, D-059]
date: 2026-12-07T21:05Z
---
- T-093 done (60e7d62): run R ci 47906816674 / 1 (nfr007 on the three platforms) and the dispatched ci 47910300928 / 1, whose nfr legs are green on Linux, macOS and Windows (the nfr008_kill 200-run loop and ts_0906, with !cancelled()). Last commit a0c7b87.
  - Correction: the task note says "D-053 fix a0c7b87" and "orphan reaping a0c0b87". They should read a0fad27 (D-053 fix) and a0c7b87 (orphan reaping). The commit field is right. The CLI cannot change a note without a transition.
  - D-053 can close now (its rule: when T-093 is done).
- T-143: ci 47914912770 on 3fd457f.
  - TS-1348 fails on the three platforms (D-059, waiting for your answer to impl-0023).
  - On macOS TS-1344, TS-1349 and TS-1350 failed too: the terminal echoes the harness's end-of-input as "^D" and two backspaces. That is a test fault, fixed in 0933350 (pushed).
  - Everything else passed, including the other T-143 tests and every done cli_* test on Linux and macOS. No CLI harness timeout.
- T-142: still waiting for your answer on impl-0021 (done before or after G2).
next check 22:20
