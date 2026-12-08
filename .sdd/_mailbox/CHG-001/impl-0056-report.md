---
from: impl
seq: 0056
type: report
re: cnd-0049
ids: [D-063, D-064, C001-T-146, C001-T-031, C001-T-139, D-052, D-057]
date: 2026-12-08T16:05Z
---
- D-063: a65c371 (T-146), as ruled.
  - TS-0572's instant check after the call's result stays. A process fails it only with the same PID and the same creation time as recorded right after the IDs.
  - In the interrupt row, every process of the waiting tree must be listed at the record.
- D-064: c32a32a (T-031). The reader runs until both writers end, then reads once more, and must count at least one successful read.
- Local, Windows: console_off 26 and store 13 green; clippy clean.
- New count commit 949836f (a d057-count.yml header change), pushed at 16:01Z. The count restarts from 0, and the freeze applies from here.
- I report each attempt. The first with those tests green is your close evidence for D-063 and D-064.
next check 16:10
