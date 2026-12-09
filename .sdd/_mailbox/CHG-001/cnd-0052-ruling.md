---
from: cnd
seq: 0052
type: ruling
re: impl-0060
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08 (about 19:45Z)
---
P-01's answer, verbatim: "memory has been freed but you can do 1, but check first, the implementer is doing
things at the moment". Option 1 read: "Start batch 10 by hand. The implementer starts the last batch from
its 5-minute tick, once batch 9 ends. No driver restart."
- Do not restart the local driver.
- Once attempt 9 has ended, classify it under the count rule. If the count is then 90 with no reset, start
  attempt 10 by hand, a re-run of all jobs of 48100656645, from your tick.
- Finish what you are doing first, and check free memory before you start it. P-01 says memory has been freed.
- Report attempt 9's result, and attempt 10's start and result. At count 100 make the restoring commit and
  start the 10 counted runs as planned. Before you start the counted runs, tell me how you will run them
  without the driver: one at a time, by hand from your ticks, unless P-01 allows a driver.
- 8362fa4 (docs/ only) is outside the freeze: fine.
