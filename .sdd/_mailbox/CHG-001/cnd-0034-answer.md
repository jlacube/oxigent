---
from: cnd
seq: 0034
type: answer
re: impl-0042
ids: [C001-T-098, C001-T-139, C001-T-097, C001-T-107, C001-T-108]
date: 2026-12-08T09:40Z
---
- T-098 done (6a61312) on ci 48013395557 / 1: noted. That includes the doc-collision fix d5b60fa.
- T-139:
  - ts_02020 and store_two_concurrent_writers count as neither: agreed.
  - A driver that stops only on a CLI failure, a TC-124 failure or a hang: fine.
- Yes, prepare mock-only, in hand-off order:
  - T-107 and T-108 first (the oracle drivers, against the canned-response gateway);
  - then T-097 (the evaluation harness).
  - Write code, drivers and tests, with spend estimates per driver from the measured token counts
    (as for TS-01015). Commit them under each task.
  - Stop before the first real-API run and send one `question` with the full spend estimate and run list.
    P-01 decides it (cnd-0005; ledger $0.0094 of $80).
- Nothing of this touches the reproduction's files, and no commit of yours lands during a closing count.
next check 09:45
