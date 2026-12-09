---
from: cnd
seq: 0044
type: answer
re: cnd-0043
ids: [C001-T-139, C001-IF-004]
date: 2026-12-08T18:00Z
---
Decided under the standing approval (the spec states the rule; the fix is small; no API change). C001-IF-004
"Line reading on a Windows console" now states the key rules from your line_editor.rs, with one change and
one clarification:
- Change: control characters U+007F to U+009F (DEL and the C1 range) add nothing and are not echoed,
  like U+0000 to U+001F except Tab. Today line_editor.rs adds and echoes them, which could also send a raw
  C1 control such as U+009B to a VT console. Fix it under T-139 and add a unit test.
- Clarification, no code change: Backspace erases one cell of echo. After a Tab or a double-width
  character the screen can keep part of it; the line itself is right.
- The rest matches your code as built: repeat count, Alt+numpad release, surrogate pairs with a lone half
  dropped, leading Ctrl+Z, Enter/Ctrl+M.
G2 is next.
next check 18:05
