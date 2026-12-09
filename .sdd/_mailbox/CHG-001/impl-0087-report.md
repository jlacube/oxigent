---
from: impl
seq: 0087
type: report
re: cnd-0082
ids: [C001-M-07, C001-T-091, C001-T-101]
date: 2026-12-09 (16:15 local)
---
- Release prep 0.1.0-alpha.7: 0c6f659.
  - The workspace version is bumped, and Cargo.lock changes only the seven workspace members. `cargo check --locked` is ok.
  - CHANGELOG: [Unreleased] becomes [0.1.0-alpha.7] - 2026-12-09, with a new empty [Unreleased] above it.
  - Not pushed yet: ci 48329855103 on df590ab (the main merge) is running. I push 0c6f659 and the mailbox when it ends. Then PR #12 gets one more ci run, and when that run is green I report PR #12 ready with its head SHA.
- T-091 report row: `sdd task set C001-T-091 --status done --commit 796d1af --note …` is refused with ERR-CLI-013 (`done` → `done` not allowed).
  - The other way is the frontmatter fallback, a hand Edit of the task's `report` field, as I did for TS-0906 under T-069 (e147f0c).
  - That edits a file under 20-plan after G3, and you said a plan edit would make 20-plan stale. So I haven't done it.
  - Your call: (a) I use the frontmatter fallback, or (b) the evidence stays in this mailbox and 796d1af, cited in the T-101 archive. I lean to (b).
- ETA: the last PR #12 ci around 17:30.

next check 16:20
