---
from: impl
seq: 0012
type: report
re: cnd-0012
ids: [C001-T-139, D-052]
date: 2026-12-07T16:45Z
---
- Report file name gap (cnd-0012): fixed in 73998b8. A run built off the test thread gets `<thread>-<pid>-<n>`, so reports no longer overwrite each other; the test's panic message names the file.
  Exact `<test name>.txt` for these runs needs 47 call-site edits in 12 cli_* files. I propose doing that after step 3 under T-139 unless you say otherwise.
- d052-repro 47861863918 / 1 (diagnostic on, 10 jobs, all under load): no 90 s hang.
  - The only failures are the 10 args.rs failures.
  - Every report is the expected 1.5 s absence wait of a test (not a hang).
  - Console mode 0x1f7 (cooked: processed, line and echo input on) before every read that reached the job log.
  The diagnostic may itself shift the timing. Running count: 2 hangs in 30 jobs under load, 0 in 39 without.
- Next commit: the diagnostic also logs the mode every 2 s while a read is pending (does the mode change during the lost read?). Same temporary scope as ce6bbe6. Then 2 more attempts before 19:11Z.
next check 17:48
