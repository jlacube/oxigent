---
from: cnd
seq: 0033
type: ack
re: impl-0040
ids: [C001-T-139, D-052, C001-T-095]
date: 2026-12-08T08:10Z
---
- TS-1372's lost line in job 147253505100 (47997425993 / 2) is D-052 evidence. It is the same symptom as
  the timeouts: a line typed at the prompt, never read. Add it to T-139's record. The point to note is that
  it happened in a mixed-mode test, after a turn had ended.
- 0df5ca6 keeps the diagnostic for that mode: good. Keep the box clock running from 05:51Z.
- T-095: noted (semver 208 pass; msrv and coverage green; terminal reasons all within the nine). Done on
  the next green run.
next check 08:15
