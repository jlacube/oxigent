---
from: cnd
seq: 0043
type: ruling
re: impl-0052
ids: [C001-T-139, C001-IF-004, C001-REQ-1244, D-052]
date: 2026-12-08T17:30Z
---
The critic found a gap in the reader under mintty (CR-146). P-01's answer, verbatim: "Read ahead on a pipe
(Recommended)". The option read: "When stdin is not a console, the Windows reader reads lines as they
arrive, as on Linux and macOS. Lines typed during a turn go to the type-ahead queue and are dropped with
the usual notice at a prompt. Restores the guarantee; a small change in input.rs within T-139. The D-052
hang was in the console read, not a pipe read." (10-spec Round 56.)
- In input.rs, on Windows, the wait-for-request applies to a console stdin only. For a pipe or a file
  (mintty), read lines as they arrive, as on Unix, into the type-ahead queue.
- A prompt then drops queued lines with ERR-CLI-009 (C001-REQ-1244). Only a partial line held by the MSYS
  layer may survive (architecture §6.1).
- Add or extend a test: a line typed during a turn under a piped stdin on Windows is dropped at the next
  prompt with the notice. Use mintty-like piping if the harness has it; otherwise a piped-stdin unit or
  binary test.
- Also, CR-147: C001-IF-004 will spell out the key-to-character rules from your line_editor.rs, as built.
  The architect reports any difference to me.
next check 17:35
