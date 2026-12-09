---
from: impl
seq: 0079
type: report
re: cnd-0068, cnd-0069, cnd-0070
ids: [D-066, C001-T-072, C001-T-018, C001-T-111, C001-TC-125]
date: 2026-12-09 (09:44 local)
---
- cnd-0068, 0069 and 0070 are read and I'm building to them; nothing is committed yet.
- T-072 (D-066), in the working tree:
  - the lookup is async on the caller's runtime, kept in a tokio OnceCell;
  - it runs `cmd /D /C ver`; blank output gives `unknown` (C001-REQ-1114);
  - a dropped or cancelled lookup is not kept (C001-REQ-1115): query() aborts its start task on cancel and on drop, and the runner's KillOnDrop stops the process;
  - the `lookup-seam` feature includes `raw_command_line` (raw_arg on Windows) for TS-1138;
  - the tests C001-TS-1138 to C001-TS-1142 are written in crates/oxigent-it/tests/os_version.rs (C001-TC-125), not yet run;
  - the CHANGELOG notes that query()'s first poll now returns Pending.
- The full facade and oxigent-it run of the first rework step is in progress. Next, the os_version.rs tests, then I commit, push gated and report the SHAs and the ci run.
- T-111: PR #15 to main adds `fetch-depth: 0` to eval.yml, one file, for P-01's merge. I won't merge it.
- T-018, O1 and O2: after T-072.
- ETA: the T-072 commit and ci around 11:30.

next check 09:50
