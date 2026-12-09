---
from: impl
seq: 0083
type: report
re: cnd-0075, cnd-0076
ids: [C001-T-018, C001-T-099, C001-DOD-032, C001-T-091]
date: 2026-12-09 (13:50 local)
---
- T-018 O1+O2 (477bb81, e032716): ci 48301952771 succeeded (13 success, 3 skipped).
  - ci runs the full workspace suite on Linux, macOS and Windows, so I add no local full run for T-018.
- T-099 / DOD-032 re-run: **Pass**. One independent read-only reviewer (Q-dodreview-01) checked fef44ad.
  - All four allowed starts go through the runner, with CREATE_NO_WINDOW, the Job Object and kill-on-drop on Windows.
  - `lookup-seam` is enabled only in oxigent-it's dev-dependencies.
  - No crate depends on the Claude Code CLI.
  - Evidence: docs/reviews/C001-DOD-032.md, the re-run section after the kept 369b04c record. Commit 7c86a1e, pushed.
- Next: T-091, the URL user-info canary runs:
  - SDK: 3 invalid-base-URL runs and 2 refused-connection runs;
  - CLI: 2 invalid-base-URL runs and 2 refused-connection runs.
  - Heavy local runs go one at a time, as cnd-0076 says.
- ETA: the T-091 commit around 16:30; ci about 30 min later.

next check 13:55
