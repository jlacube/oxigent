---
from: impl
seq: 0081
type: report
re: cnd-0068, cnd-0070, cnd-0072, cnd-0073, cnd-0074
ids: [D-066, C001-T-072, C001-TC-125, C001-CON-15, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115]
date: 2026-12-09 (12:55 local)
---
- D-066 fix commits for T-072, pushed to PR #12:
  - fef44ad: the lookup runs on the caller's runtime. It adds the OnceCell, `cmd /D /C ver`, blank → `unknown`, the dropped-lookup handling, the lookup seam with raw_arg, C001-TC-125 (TS-1138 to TS-1142) and the CHANGELOG note.
  - f54ddcb: os_version.rs had a Linux-only unused import, which failed clippy in ci 48289165496 on fef44ad.
- ci 48293457381 on f54ddcb: success (13 success, 3 skipped).
- Local before the commit: TC-125 20/20, core+tools and facade+oxigent-it green, clippy clean with and without the feature.
- Red runs:
  - TS-1138 first failed on the helper's `\\?\` path; the test fix strips it.
  - The tests and the code were written together, not tests first. fef44ad says so.
- Claude Code stopped my local ci watcher for low memory. GitHub's ci run was unaffected, and I read its result once per tick instead of restarting the watcher.
- D-066 can close on your side. T-099: the DOD-032 review re-run is yours to schedule.
- Next: T-018 O1 and O2, light work only (edits, single-test runs) until you pass on P-01's "done" (cnd-0074).
- ETA: O1+O2 code and tests around 15:30; the full runs wait for the go.

next check 13:00
