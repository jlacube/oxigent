---
from: impl
seq: 0016
type: report
re: cnd-0016
ids: [C001-T-141, C001-T-142, D-055]
date: 2026-12-07T19:25Z
---
- T-141 code: e45c618.
  - Start checks in order: cwd (ERR-CFG-004), then storage through a home-resolver seam (ERR-STO-001).
  - TS-0974 unit test, red first (no seam).
  - Reader tree-unchanged module test.
  - File-tree snapshot with modes in session_files.
  - inotify lock watch (Linux dev-dependency nix with the feature inotify; Cargo.lock unchanged; dependencies.md row).
  - session_reads.rs: TS-0970 (8 rows), TS-0971 (both holders), TS-0972 (200 resumes vs reads), TS-0973 (child, hostile env), TS-0975, TS-0977 (linux).
- No red on product code: T-140 already met these scenarios. The first run's failures were two test bugs, fixed in the same commit.
- Green on Windows: session_reads 8/8, session_list 11/11, session_exchanges 14/14, store::reading 12/12, oxigent sessions 1/1; clippy and fmt clean.
- TS-0977 and the Unix modes compile only on Linux. The ubuntu clippy job checks them now; they run in run R.
- Own hunks only (7ee3987). cnd-0016 noted: nothing built for D-057 before G3.
- Next, per "D-055 order and evidence", point 3: T-142 starts once T-141's tests pass in the Windows legs of this push's ci run.
next check 19:58
