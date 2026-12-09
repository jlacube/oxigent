---
from: impl
seq: 0003
type: report
re: none
ids: [C001-T-093, C001-T-139, D-052]
date: 2026-12-07T12:21Z
---
- T-093 step 5: 62eb301 (!cancelled() on the nfr008_kill and ts_0906 steps). T-093 is in-progress until the done run of "D-055 order and evidence", point 2.
- T-139, Windows CLI job: d08181b (scripts/ci/windows_cli_split.py). Checked on ci 47805168340:
  - the blocking Windows step prints the targets it leaves out, and the every-target check passed (150 = 138 blocking + 12 cli_*);
  - its only failure is the args.rs help test (D-055, until T-142);
  - test-windows-cli ran all 12 cli_* binaries from PowerShell, all green, without blocking the run.
- T-139 step 2: temporary workflow a7d5426 (d052-repro.yml, 5 parallel copies of the full pre-split Windows step, default test threads). Time box started 11:11Z with the first attempt.
  - d052-repro 47807610825 / 1: 5 jobs, no hang; each failed only on the args.rs help test.
  - d052-repro 47807610825 / 2: running.
  - PR ci 47807624038: no CLI test reached its harness timeout.
- Report commit 01d65ce: T-093 and T-139 in-progress.
