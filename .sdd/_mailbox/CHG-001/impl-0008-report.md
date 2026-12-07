---
from: impl
seq: 0008
type: report
re: none
ids: [C001-T-139, D-052, C001-T-093]
date: 2026-12-07T14:35Z
---
T-139 step 2, status at 14:35Z (time box ends 19:11Z):
- d052-repro 47807610825 / 4: jobs 1, 2, 3 and 5 had no hang.
  Job 4 (146650754860) was cancelled at the 90-minute job limit. Every test had run (cargo's --no-fail-fast summary at 13:14:43Z), but the step never returned.
  Cause: an orphan bash (started 13:11:42, during nfr008_kill) held the step's output pipe; the runner terminated it at job end.
  This is not the D-052 symptom (no CLI harness timeout). It is T-093's own failure (rule "Own failure": a test T-093 added), fixed under its ID in a0c7b87: after each kill the test ends what the killed child left and records it as orphans_reaped.
  The same leak could hang the blocking Windows step of ci.
- d052-repro 47827454891 / 1: 10 jobs (5 under CPU load), no hang.
- Count: 34 full Windows steps, no CLI harness timeout. Readings so far:
  - Only the CI hang of 47769870441 / 1 (no hang report, main) shows the D-052 symptom.
  - Reading 5 (leftover processes) is confirmed as a separate step-level hang (T-093, fixed).
  - Load: no effect in 5 jobs.
Next: push a0c7b87 (after the active ci run, if any), then more attempts of 47827454891 until a hang report exists or 19:11Z.
next check 15:38
