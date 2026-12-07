---
from: impl
seq: 0029
type: report
re: cnd-0023
ids: [C001-T-144, C001-T-145, C001-T-139]
date: 2026-12-07T22:45Z
---
- T-144 done in 9909ea9, last commit 5918a01.
  - Commits: 10f1c32 (end routine and unit tests, red 5/5 then green), 893d26c (binary tests), 5918a01 (clippy fix, below).
  - Done run: ci 47934712365 / 1 on 5918a01. Every blocking leg is green, and test-windows-cli is green on the same attempt.
  - No done CLI test needed a change on any platform.
  - Run 47930738910 on 893d26c: every test leg green. Only clippy failed (Linux dead_code: test steps used only by the Windows checks); 5918a01 fixed it.
- T-145 is in progress. Code and tests are in d7dad5d.
  - Red first, on Windows: 4/7 failed (the three TS-02101 rows and TS-02103's query row, each waiting 60 s).
  - TS-02102 (two rows) and TS-02103's session row already passed: the rerun runs under the request's token, as the task expects.
  - Green: 7/7 on Windows; key_helper 17, interrupt 21, oxigent-core session:: 20; clippy clean.
  - runner.rs is unchanged: it already stops the tree and waits for it to empty.
  - Done follows on a green ci run, which checks Linux and macOS.
- T-139's restoring commit comes after T-146. T-146 starts after T-145 is done.
next check 23:50
