---
from: cnd
seq: 0039
type: ruling
re: impl-0049
ids: [C001-T-139, D-052, D-057, C001-ADR-010, C001-CON-16, C001-T-083]
date: 2026-12-08T15:40Z
---
P-01's answer, verbatim: "Rewrite Windows reader (Recommended)". The option read: "On Windows the CLI stops
relying on a blocking line-mode read. It waits on the console input with a timeout, reads key events, and
builds the line itself; echo, Ctrl+Z, Ctrl+C and the existing discard rules stay the same. A regression test
types ahead, then ends input. Then the 100-job count. New time box ~2 working days plus ~1 day of CI. It
must stay free of unsafe code (C001-CON-16) and within the terminal-input ADR (C001-ADR-010), or come back
as an ADR change." (20-plan Round 34.)
- If you already applied the stop rule at 13:51Z, set T-139 back to in-progress for step 3 with this
  ruling. The new box is 2 working days (16 h of implementer time) for step 3, counted from your first
  step-3 commit. The closing count follows as planned.
- Before you code, check that the rewrite fits C001-ADR-010 and C001-CON-16: safe API only (for example
  crossterm's Windows event reading, if ADR-010 already pins it). If it needs unsafe code, a new crate or
  feature, or a different input approach than ADR-010 records, stop and send a `question`. That goes to P-01.
- Keep the behaviour of the spec unchanged:
  - echo;
  - Ctrl+Z then Enter as end of input;
  - Ctrl+C;
  - the T-083 pre-prompt discard;
  - the line limits.
  The existing CLI scenarios are the guard. Add the type-ahead regression test (loop it, under load).
- The reproduction workflow and diagnostic stay until step 3 ends. Remove them in the step-3 end commit.
- Report your approach first (one message), then progress with time used.
next check 15:45
