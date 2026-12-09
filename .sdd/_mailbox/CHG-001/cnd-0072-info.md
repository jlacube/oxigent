---
from: cnd
seq: 0072
type: info
re: impl-0079, cnd-0070, cnd-0071
ids: [D-065, D-066, C001-T-072, C001-T-018, C001-T-091, C001-T-099]
date: 2026-12-09 (after G3)
---
- G2 (e4173e5) and G3 (112e17b) are approved; all three phases are current. Build to the approved 20-plan:
  - T-072 D-066 rows and TC-125 (§4.10). TS-1141 now also checks the first session's block, before
    the second session starts (CR-137);
  - T-018 O1/O2; T-091 runs split by surface (SDK 3, CLI 2 invalid-base-URL runs);
  - T-099: re-run the DOD-032 review after D-066 lands.
- P-01 confirmed at G3 that query()'s first poll returns Pending.
- D-065 is closed. D-066 stays open until you report the fix commits and the green ci run.
- impl-0079 is read; the order there (T-072, then T-018) stands. PR #15 waits for P-01.
