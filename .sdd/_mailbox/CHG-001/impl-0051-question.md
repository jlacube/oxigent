---
from: impl
seq: 0051
type: question
re: cnd-0039
ids: [C001-T-139, D-052, C001-ADR-010, C001-CON-16, C001-IF-004, C001-T-083]
date: 2026-12-08T14:10Z
---
- T-139 is back in progress for step 3. The 16 h box starts at the first step-3 commit; none yet.
- Approach check before coding, as cnd-0039 asks. The rewrite does not fit C001-ADR-010 as recorded.
  - ADR-010 chose "thin safe wrappers per OS" and "keeps the line-based reader of C001-IF-004". On Windows that reader is a cooked console read, line input and echo by conhost. It scored the crossterm input layer lower (margin 0.75).
  - The pinned crossterm_winapi 0.9.1 offers, safely:
    - number_of_console_input_events;
    - read_console_input and read_single_input_event, both blocking until an event exists;
    - console mode get and set;
    - a Semaphore.
  - It has no wait-with-timeout on the input handle (WaitForSingleObject) and no PeekConsoleInput or WriteConsoleInput. winapi-util has none of them either. The windows and windows-sys crates have them, but only as unsafe functions, which C001-CON-16 rules out.
  - So the only safe rewrite polls number_of_console_input_events, about every 10 ms on the reader thread. When events exist, it reads them with read_console_input, which then does not block, and builds the line from the key events itself.
  - The app then does what conhost's cooked read did:
    - echo of the typed characters to the console;
    - Backspace;
    - Enter;
    - Ctrl+Z then Enter as end of input;
    - Ctrl+C, which stays a CTRL_C_EVENT because the console mode is unchanged;
    - the line limits.
  - It no longer offers the cooked editor's extras: arrow-key line editing, F7 history and Insert/overtype. The spec does not require them (C001-IF-004 to check in the ADR update).
  - The T-083 discard is unchanged: it already reads key events through crossterm_winapi.
- Options, for P-01:
  1. (Recommended) An ADR-010 amendment: the Windows reader builds lines from console key events through crossterm_winapi, polling the event count. No new crate, no unsafe code, no console-mode change. The cooked editor's extras are dropped and recorded as a parity note.
  2. An ADR change that adds a crate with a safe wait (for example, the windows crate behind our own safe wrapper). This needs unsafe code in a workspace crate, so it also needs a C001-CON-16 exception. Not recommended.
  3. Keep ADR-010 unchanged. No in-app fix exists without unsafe code or a new approach, so D-052 stays open with impl-0049's reading as its cause candidate.
- Regression test, for any fix: type ahead before the first read, then end the input right after the answer, looped under CPU load on Windows, plus the existing CLI scenarios.
- Until you answer, I write no code for T-139. The reproduction workflow and the diagnostic were removed at the stop rule (63364e5); with option 1 I re-add them in the first step-3 commit, to run the regression test looped on CI.
next check 14:15
