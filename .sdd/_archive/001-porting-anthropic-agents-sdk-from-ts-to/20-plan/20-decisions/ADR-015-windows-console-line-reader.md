---
id: "C001-ADR-015"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-015 — Windows: the console line reader builds lines from polled key events (supersedes the Windows reader part of C001-ADR-010)

## Context and problem

C001-ADR-010 chose thin safe wrappers per OS and kept the line-based reader of C001-IF-004. On a
Windows console, that reader is a cooked console read through `std`'s `Stdin` (`ReadConsoleW` with
the console's line input and echo). C001-T-139 step 2 caught D-052 at that read (mailbox impl-0049;
d052-repro 48004076871, attempt 17):

- input was typed ahead of the first read;
- the second read then stayed pending for 88 s, console mode 0x1f7, with the six end-of-input key
  events unread in the console input buffer;
- a pending cooked read that is not woken by arriving input loses a line. The queued line of
  C001-REQ-1243 is not handled, and the CLI tests hang (D-052).

Forces:

- C001-CON-16 forbids `unsafe` code in workspace crates. The pinned `crossterm_winapi` 0.9.1 has
  no wait with a timeout on the input handle and no peek; `windows` and `windows-sys` offer them
  only as `unsafe` functions (impl-0051).
- C001-IF-004 "Terminal input" and "Line reading on a Windows console", approved at G2 on
  2026-12-08, give the reader's rules: it reads key events only while a line is awaited, it builds
  and echoes the line itself, it leaves the console mode unchanged, and it reads ahead when
  standard input is no console.
- The pre-prompt discard (C001-REQ-1244) on Windows is the event-level drain of C001-T-083
  (C001-ADR-010). It sees only the records still in the console input buffer, so a record that the
  reader takes past a line's end would escape it.

**Form of this record.** This ADR is new, and it supersedes only the Windows reader part of
C001-ADR-010. Accepted ADRs are not rewritten, and Q-adr010-01's extracted instruction asks for a
new ADR. The rest of C001-ADR-010 stands: the Unix flush, the Windows drain and its ERR-CLI-009
count, the console-mode query of standard error, and the best-effort flush under mintty
(Q-mintty-01).

## Considered options

Analysis: [OA-016](OA-016-windows-console-line-reader.md) (C001-OA-016), five candidates, written
after P-01's answers. Presented:

1. **Polling key-event reader on `crossterm_winapi`** (4.30): no read is ever pending; the CLI app
   builds the line from key events. Pinned crate, safe code.
2. **`crossterm` as the event layer, without raw mode** (3.90): a true wait with a timeout, but a
   new crate and an event queue of its own. Not put to P-01 (OA-016, "Presented").
3. **Wait with a timeout through the `windows` crate** (3.50): needs `unsafe` code behind an own
   wrapper and an exception to C001-CON-16.

Rejected in C001-OA-016: keeping the cooked read without a fix (D-052 stays), and a watchdog that
cancels and re-issues the cooked read (`unsafe`, and it treats the symptom).

## Decision outcome

- **Status:** accepted
- **Date:** 2026-12-08
- **Decider:** P-01.
  - Q-d052fix-01, Round 34 of the [20-plan questions log](../questions-log.md). P-01's answer
    (verbatim): "Rewrite Windows reader (Recommended)".
  - Q-adr010-01, same round. P-01's answer (verbatim): "Amend ADR-010, poll (Recommended)". The
    conductor's ruling (mailbox cnd-0040) adds: no new crate, no new `crossterm_winapi` feature,
    no `unsafe` code; if any of them turns out to be needed, stop and ask.
  - Q-minttyahead-01, Round 56 of the [10-spec questions log](../../10-spec/questions-log.md).
    P-01's answer (verbatim): "Read ahead on a pipe (Recommended)".
  - Status `accepted`: P-01 decided it in Round 34 (Q-d052fix-01, Q-adr010-01), and G3 of the
    20-plan touch-up that records it confirms it.
- **Supersedes:** in [C001-ADR-010](ADR-010-terminal-input-and-vt.md), the reading of a line on a
  Windows console, which the sentence "keeps the line-based reader of C001-IF-004" fixed as the
  cooked read. The rest of that ADR is unchanged (see "Form of this record").

Chosen: **the polling key-event reader on `crossterm_winapi`.** No read is ever pending, so no
wake-up can be missed, and the reader takes one event at a time, so every key after a line's Enter
stays in the console buffer for the drain of C001-T-083. It uses only the pinned crate and safe
calls. It drops the console's editing extras, which C001-IF-004 does not require. No near tie: the
margin to `crossterm` is 0.40.

Rules fixed by this decision (C001-COMP-015, Windows only):

1. **Where.** `crates/oxigent-cli/src/terminal/windows.rs` › `ConsoleLines` reads the events;
   `terminal/line_editor.rs` › `LineEditor` builds the line; `input.rs` › `LineReader::stdin`
   chooses the reader. The line editor does not depend on the platform, so its unit tests run on
   the three platforms.
2. **Console or not.** Standard input counts as a console when its handle answers
   `number_of_console_input_events` (`ConsoleLines::open`). Otherwise rule 9 applies.
3. **On request.** On a console, the reader thread reads only after the conversation or a prompt
   asks for one line (the ask-one-line protocol of C001-T-100, unchanged). Nothing reads the
   console while a turn runs.
4. **Poll; no read pending.** While a line is awaited:
   - when `number_of_console_input_events` is 0, the thread sleeps 10 ms and checks again;
   - when it is above 0, the thread takes one record with `read_single_input_event`, which then
     returns at once;
   - a record that is not a key event is taken and ignored.
5. **Line editor.** The key rules are those of C001-IF-004 "Line reading on a Windows console".
   This decision fixes how they are built:
   - each key event gives the editor its press or release, repeat count, virtual-key code and
     UTF-16 unit (`key_down`, `repeat_count`, `virtual_key_code`, `u_char`);
   - Enter is virtual key 0x0D or the unit U+000D, Backspace is virtual key 0x08 or U+0008, and an
     Alt+numpad character arrives on the release of Alt (virtual key 0x12);
   - the control characters U+0000 to U+001F and U+007F to U+009F add nothing and are not echoed,
     except Tab (U+0009). Commit 0dbfa81 added the filter of U+007F to U+009F and its unit test to
     the filter below U+0020 of 1c648ba (mailbox cnd-0044);
   - Backspace erases one cell of echo (backspace, space, backspace), and two cells for the `^Z`
     mark. After a Tab or a double-width character the screen can keep part of the echo; the line
     itself is right;
   - the reader sets no limit on the length of a line. C001-IF-004 sets none, and the read-ahead
     path has none either.
6. **No record read past a line's Enter.** The reader takes one event per call. It stops at the
   Enter press that completes the line, or the end of input. That Enter's release and every later
   record stay in the console input buffer:
   - for the next requested read, where a key release adds nothing;
   - or for the C001-T-083 drain before a prompt, which counts their Enter presses for ERR-CLI-009.

   The reader holds no records of its own. On a console, the "input the reader has already read
   past the end of its last line" of C001-IF-004 is therefore always empty. `ConsoleLines` returns
   at most the rest of the current line per `read`, so the `BufReader` over it never buffers past
   a line.
7. **Echo.** The echo goes to `CONOUT$`, opened for writing when the reader starts, and never to
   standard output or standard error. When `CONOUT$` cannot be opened, the reader echoes nothing
   and still reads; failed echo writes are ignored.
8. **End of input and Ctrl+C.** Ctrl+Z on an empty line, then Enter, makes `read` return 0, which
   the line reader hands over as the end of input. The reader never sets the console mode.
   Processed input stays on, so Ctrl+C is a console control event (C001-IF-004 "Signals") and never
   reaches the editor.
9. **Not a console** (a pipe or a file; Git Bash's mintty without a pseudo console). The reader
   uses `std`'s `Stdin` and reads ahead, as on Linux and macOS:
   - it reads each line as it arrives, also while a turn runs, into the type-ahead queue
     (C001-REQ-1243);
   - a prompt drops the queued lines with the ERR-CLI-009 notice (C001-REQ-1244). The console drain
     fails there and counts nothing (best effort, Q-mintty-01);
   - only a partial line held by the MSYS layer can survive into a prompt's answer (architecture
     §6.1, C001-RISK-016).

   Built in commit 287a7ac (Q-minttyahead-01).
10. **Safe calls only.** `crossterm_winapi` 0.9.1 (`Handle::input_handle`,
    `Console::number_of_console_input_events`, `Console::read_single_input_event`) and `std`. No
    new crate, no new crate feature, no `unsafe` code (C001-CON-16). A wait through `unsafe` code, a
    new crate or a change of the console mode goes back to P-01 (cnd-0040).
11. **Verification** (C001-T-139):
    1. the line editor's unit tests, on the three platforms;
    2. the regression test `cli_session_line_type_ahead_then_end_of_input_d052`
       (`crates/oxigent-it/tests/cli_session_line.rs`): input typed ahead, then the end of input
       right after the answer, 25 runs, on the three platforms;
    3. the read-ahead test `read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt`
       (`input.rs`);
    4. the existing CLI scenarios, green on the three platforms;
    5. the closing count of D-052 (C001-T-139, "Closing count").

    The implementer records the outcomes in the C001-T-139 report. The architect appends a
    "Verification outcome" section to this ADR from that report.
12. **Outcome rule.** A hang during the closing count follows the count rule of C001-T-139. A fix
    that needs a new crate, `unsafe` code or a change of the console mode is not made without
    P-01 (rule 10).

**`unsafe`:** none in the project's code. The foreign calls stay inside `crossterm_winapi`.

## Consequences

- **Good:**
  - No read is pending, so the lost wake-up of impl-0049 cannot occur.
  - Typed-ahead keys stay in the console buffer until they are read or drained, so C001-REQ-1243,
    C001-REQ-1244 and C001-REQ-1245 keep the mechanism of C001-ADR-010.
  - Safe calls on the pinned crate only; the line editor is unit-tested on every platform.
  - Under mintty, a whole line typed during a turn can no longer answer a prompt (rule 9).
- **Bad:**
  - The console's editing extras are gone: arrow-key line editing, F7 history and Insert/overtype.
    Recorded in `docs/parity-notes.md`, section "C001-CAP-12 — CLI app", row C001-IF-004 "Terminal
    input" (Windows console).
  - While a line is awaited, the reader thread wakes every 10 ms, and a key waits up to 10 ms
    before it is read.
  - After a Tab or a double-width character, Backspace can leave part of the echo on the screen.
  - Whether D-052 is fixed is shown only by the closing count of C001-T-139.
- **Components:** C001-COMP-015 only. No library crate is affected (C001-CON-13).
- **Constraints:** C001-CON-16 (met: safe calls only), C001-CON-13 (met: no workspace dependency
  changes). No new crate: constitution Principle 7, C001-NFR-005 and the ruling of mailbox cnd-0040.
- **Interfaces and requirements:** C001-IF-004 "Terminal input" and "Line reading on a Windows
  console"; C001-REQ-1243, C001-REQ-1244, C001-REQ-1245; ERR-CLI-009.
- **Risks:** C001-RISK-016 (mintty), C001-RISK-021 (CI flakiness while D-052 is open),
  C001-RISK-033 (the Windows test harness sees the terminal through ConPTY).
- **Tasks:**
  - C001-T-139 step 3 applies rules 1 to 11: commits 3ee77fc (the reader), 1c648ba (Alt+numpad),
    287a7ac (read-ahead when standard input is no console) and 0dbfa81 (the U+007F to U+009F
    filter, rule 5). It still owes the closing count.
  - C001-T-083: the drain is unchanged.
  - C001-T-084: the line reader's two modes, on request and read-ahead.
- **Related decisions:** C001-ADR-010 (the rest stands), C001-ADR-013 (D-057, the outside cause
  first named for D-052).
