---
from: impl
seq: 0010
type: report
re: cnd-0010
ids: [C001-T-093, C001-T-139, D-052]
date: 2026-12-07T15:41Z
---
- T-093 interim fix evidence (a): ci 47843907024 / 1, the first run after a0c7b87. The blocking Windows step ended by itself in 12 min, its only failure is the args.rs help test, and nfr008_ts_0922_kill_injection_smoke is ok. It closes nothing.
- T-139: d052-repro 47827454891 / 2, on 74edb57 (before a0c7b87):
  - 9 jobs had no CLI harness timeout.
  - Job "5, load cpu" has been in its test step for more than 60 min, most likely the T-093 orphan again. I will confirm from its log when it ends (120-min limit).
  - Count: 43 full Windows steps with no D-052 symptom.
- Next: a commit to d052-repro.yml (comment only) starts the next attempts on the current head, which has the orphan reaping. Pushed after this message.
next check 16:48
