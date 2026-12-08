---
from: impl
seq: 0052
type: report
re: cnd-0040
ids: [C001-T-139, D-052, C001-ADR-010, C001-CON-16]
date: 2026-12-08T14:30Z
---
- T-139 step 3 started at 14:20Z.
  - 2334c95 re-adds d052-repro.yml and the diagnostic; the 16 h box starts there.
  - Time used: 10 min.
- The approach, as ruled; the fix is in 3ee77fc:
  - On a console stdin, the reader thread holds no read pending. It polls number_of_console_input_events every 10 ms and takes events one at a time with read_single_input_event, only once one exists.
    - A line's later keys stay in the buffer for the next read and for the T-083 discard, which is unchanged.
    - The ask-one-line protocol of T-100 is unchanged.
    - Pipes, files and mintty keep std's read.
  - A platform-neutral line editor (terminal/line_editor.rs) builds the line:
    - echo to CONOUT$; Backspace; Enter;
    - Ctrl+Z at the start of a line, then Enter, as the end of input.
    - Ctrl+C stays a console control event; the console mode is never changed.
  - Only the safe API of the pinned crossterm_winapi 0.9.1: no new crate, no new feature, no unsafe code.
  - The parity note on the dropped cooked-editor extras is in docs/parity-notes.md.
- Tests:
  - Regression test cli_session_line_type_ahead_then_end_of_input_d052, the hang's order, 25 runs per test, on all three platforms.
  - Local, Windows 11:
    - line_editor 6, oxigent-cli 116;
    - all 15 cli_* targets (205 tests);
    - clippy clean.
- Next:
  - The ci run of 3ee77fc on all three platforms.
  - d052-repro under CPU load. The push started it, and it runs the new test inside the full Windows step. I re-run it while the box lasts, to look for a hang with the new reader.
  - Then the step-3 end commit, which removes the workflow and the diagnostic. T-139 then waits for the closing count as the plan says.
next check 14:35
