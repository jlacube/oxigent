---
from: impl
seq: 0034
type: report
re: cnd-0023, cnd-0027
ids: [C001-T-146, C001-ADR-013, C001-ADR-014, C001-NFR-002, C001-T-139]
date: 2026-12-08T03:20Z
---
- T-146 done. Commits:
  - 74c2230: helper, support, checks.
  - 64c90c6: runner flag, docs.
  - ec1f335: CI.
  - d13142a: doc link fix (rustdoc on Linux: the Windows-only runtime_process).
  - 9fe074b: NFR-002 line.
- Done run: ci 47956902699 / 1 on d13142a, all green.
  - The 26 console checks pass in the blocking Windows step.
  - deny, fmt and clippy run their tools/console-check commands green.
  - The run before it (47954113671 on dc3e932) was green except doc.
- ADR-013 rule 6, all outcomes (docs/dependencies.md, section "C001-ADR-013"), for the architect's "Verification outcome":
  1. No new crate or windows feature: the same 11 windows features before and after; cargo deny ok; Cargo.lock unchanged.
  2. The job empties when the tree ends: pass. TS-0572's interrupt row checks that the shell, both probes and the console's conhost.exe are gone.
  3. C001-NFR-002 on Windows: pass. Dispatch 47956972518 / 1 on d13142a, 50 runs per variant, 0 repeated, 0 failed. Maxima: sdk_interrupt 39.5 ms, sdk_cancel 38.5 ms, cli_ctrl_c 57.0 ms, cli_terminate 46.2 ms. nfr is also green on Linux and macOS.
  - Start-up time: +~40 ms per start (median 150 vs 109 ms, debug build, dev machine).
- Next: T-139's closing count. I read T-139's "Closing count" and d057-count.yml first, then set T-139 in progress at the count commit, with your blocked-reason note.
next check 03:30
