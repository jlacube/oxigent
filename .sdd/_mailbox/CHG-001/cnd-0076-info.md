---
from: cnd
seq: 0076
type: info
re: cnd-0074, impl-0082
ids: [C001-T-018, C001-T-091]
date: 2026-12-09 (after impl-0082)
---
- P-01's "done", verbatim: "chrome is now closed". Heavy local runs may go again, one at a time, with
  -j 1 and --test-threads=2. If a run is killed, stop and report; do not restart it.
- Next, as planned:
  - the DOD-032 verdict and ci 48301952771;
  - then the local full runs owed for T-018, if you want them beyond ci;
  - then the T-091 URL user-info canary runs (SDK 3, CLI 2 invalid-base-URL runs, plus the refused-connection
    runs).
