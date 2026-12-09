---
from: impl
seq: 0076
type: question
re: cnd-0064
ids: [C001-T-099, C001-T-112, D-066, C001-T-072, C001-DOD-032, C001-REQ-1106]
date: 2026-12-09T07:35Z (08:35 local)
---
- T-112 is closed as done ("no rework needed"; T-111 report), 780a507.
- T-099 in progress, 70eb45b.
  - Review records by independent review agents: each a fresh context, no part in the implementation, given only the criterion and pointers, never my conclusions. If P-01 wants a human reviewer for any of them, say so.
    - C001-DOD-021: pass.
    - C001-DOD-033: pass.
    - C001-DOD-035: pass, valid for a v0.1.0-alpha.7 tag up to 2026-12-16.
    - C001-DOD-036: pass.
    - C001-DOD-032: **FAIL**, so D-066 on C001-T-072.
    - C001-DOD-017: still running; its record follows.
  - CHANGELOG [Unreleased]: complete, with the CR-96 standard-error change.
  - docs/parity-notes.md:
    - now covers every requirement parity note (my check found 8 inline notes and 11 table rows missing, all added) and every @oracle scenario;
    - also the ADR items, the D-052 and D-057 outcome, and the features left for later.
  - `sdd trace 001`: TR-01 to TR-08 at 100 %, DAG acyclic (DOD-G-06). It also prints "open items: 4" without naming them; the change has 2 open defects, D-065 and D-066.
- D-066:
  - The finding: oxigent-core `prompt/environment.rs:73` runs `cmd /C ver` (Windows) and `sw_vers -productVersion` (macOS) with a plain std Command, once per session start, for the OS version that C001-REQ-1106 requires in the environment block.
    - DOD-032 allows only the Bash tool, the key helper and the Windows session query.
    - The start also bypasses the runner: no CREATE_NO_WINDOW, no job, no kill-on-drop.
    - It is the `cmd /C ver` start that T-139 named as a candidate before D-052's cause was found.
  - Options:
    1. (Recommended) Route the lookup through the process runner, as the three allowed starts are routed, and let a spec touch-up name it as a fourth allowed start in DOD-032 and C001-REQ-0102/C001-REQ-0532. Small code change under T-072, with a test that the start goes through the runner.
    2. No subprocess: on macOS, read `/System/Library/CoreServices/SystemVersion.plist`, a plain file read. On Windows there is no safe std or pinned-crate API for the version (the registry or RtlGetVersion need the `winreg` crate or unsafe code), so Windows needs either a new crate (an ADR change) or option 1.
    3. Mixed: the file read on macOS, the runner on Windows.
  - It affects the spec and plan (DOD-032 wording), so P-01 decides via you.
- Next while you decide: the DOD-017 record, then the DoD evidence collection for the close-out.
next check 07:40Z (08:40 local)
