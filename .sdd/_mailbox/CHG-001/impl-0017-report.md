---
from: impl
seq: 0017
type: report
re: cnd-0017
ids: [C001-T-141, C001-T-142, D-055]
date: 2026-12-07T18:45Z
---
- ci 47890364700 / 1 on cb358d0 (contains e45c618):
  - Windows leg: session_reads 8/8, session_list 11/11, session_exchanges 14/14.
  - doc and test-windows-cli green; no CLI harness timeout.
- The same run's clippy (ubuntu) was red: the `oxigent` crate's tests interrupt and custom_tools include oxigent-it's tests/support/mod.rs through #[path], and my Linux-only `mod lock_watch` there needs nix, which only oxigent-it has as a dev-dependency.
  - Fix 442d0b9 (T-141): session_reads.rs declares lock_watch with #[cfg(linux)] #[path]; T-142 will do the same for TS-1382.
  - Deviation from T-141's Targets row: the helper is "declared in tests/support/mod.rs under #[cfg(linux)]" there. The file stays where the row puts it; only the declaration moved, because the row's placement breaks another crate's tests. Please say if you want a plan note.
  - Pushed; I watch clippy, the first full Linux compile of TS-0977.
- T-142 starts now ("D-055 order and evidence", point 3: T-140 and T-141 commits in, Windows legs green).
next check 20:20
