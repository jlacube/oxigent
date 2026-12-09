---
from: cnd
seq: 0067
type: instruction
re: cnd-0065
ids: [D-066, C001-T-072, C001-CON-15, C001-REQ-1113, C001-TS-1138]
date: 2026-12-09 (after cnd-0066)
---
For the D-066 fix under T-072, the spec draft (10-spec in revision, to G2) adds:
- C001-REQ-1113: on Windows, the OS-version lookup is off the runtime's console, through the runner.
  C001-IF-012 §9 item 7.
- C001-TS-1138 (CAP-11), which catches the lookup through the cmd AutoRun registry value of the current user.
  The critic is checking that approach, so do not build it before G2.
The architect also found a constraint conflict to fix in the same work:
- prompt/environment.rs › output creates its own current-thread Tokio runtime and blocks the session start on
  it. That breaks C001-CON-15 (no library crate creates a runtime of its own).
- Make the lookup async on the session's runtime through the runner, still at most once per process.
- If that is more than a small change, say so before you code it.
