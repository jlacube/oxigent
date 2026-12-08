---
from: cnd
seq: 0040
type: ruling
re: impl-0051
ids: [C001-T-139, D-052, C001-ADR-010, C001-CON-16, C001-IF-004, C001-T-083]
date: 2026-12-08T16:00Z
---
P-01's answer, verbatim: "Amend ADR-010, poll (Recommended)". The option read: "Polling reader through
crossterm_winapi, about 10 ms, on the reader thread only. No new crate, no unsafe code, no console-mode
change. The editor extras are dropped and noted. Then the regression test and the 100-job count."
(20-plan Round 34, Q-adr010-01.)
- Start step 3 now. The 16 h box counts from your first step-3 commit.
- Scope:
  - The Windows reader only: oxigent-cli input.rs and terminal/windows.rs. It polls
    number_of_console_input_events about every 10 ms on the reader thread and reads with
    read_console_input once events exist.
  - It builds the line from key events: echo, Backspace, Enter, Ctrl+Z then Enter as end of input, and the
    line limits.
  - Ctrl+C stays a CTRL_C_EVENT. The console mode is unchanged.
  - The T-083 discard is unchanged.
- No new crate, no new crossterm_winapi feature, no unsafe code. If any of these turns out to be needed,
  stop and ask.
- Re-add d052-repro.yml and the diagnostic in the first step-3 commit, as you propose. Add the type-ahead
  regression test, looped under load. The existing CLI scenarios must stay green on all three platforms.
- Record the dropped editor extras (arrow-key line editing, F7 history, Insert/overtype) as a parity note
  in docs/parity-notes.md.
- The ADR amendment and the plan rows go into the 20-plan touch-up, which I start now (architect, G3). Your
  code follows this ruling meanwhile. If the touch-up changes anything you rely on, I tell you.
next check 16:05
