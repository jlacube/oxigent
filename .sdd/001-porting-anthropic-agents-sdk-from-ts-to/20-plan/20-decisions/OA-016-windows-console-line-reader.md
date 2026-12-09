---
id: "C001-OA-016"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-016 — Windows: how the CLI app reads a line from a console

## Problem

On a Windows console, the CLI app (C001-COMP-015) read each line through `std`'s `Stdin`: a cooked
console read (`ReadConsoleW` with the console's line input and echo), the line-based reader that
C001-ADR-010 kept. C001-T-139 step 2 caught D-052 at the lost read (mailbox impl-0049; d052-repro
48004076871, attempt 17). After input typed ahead of the first read, the read stayed pending for
88 s while the six end-of-input key events sat unread in the console input buffer. A read that is
not woken by arriving input loses a line: the queued line of C001-REQ-1243 is not handled, and
the CLI tests hang (D-052). This analysis decides how the reader reads a line on a Windows
console instead.

**Binding constraints and rules.**

- C001-CON-16: no `unsafe` code in workspace crates.
- C001-IF-004 "Terminal input": nothing reads the console while a turn runs; before an approval or
  trust prompt, the queued lines and the console input buffer are discarded and counted for
  ERR-CLI-009 (C001-REQ-1243, C001-REQ-1244, C001-REQ-1245). The event-level drain of C001-T-083
  (C001-ADR-010) is that discard on Windows, and it sees only records still in the buffer.
- C001-ADR-010: the pinned Windows crates are `crossterm_winapi` 0.9.1 and `winapi-util` 0.1.11;
  constitution Principle 7 and C001-NFR-005 ask for minimal, vetted dependencies.
- Q-d052fix-01 (Round 34 of the [20-plan questions log](../questions-log.md)): the rewrite has a
  time box of about 2 working days in C001-T-139 step 3.

**Evidence.**

- impl-0049: the hang report of attempt 17 (console mode 0x1f7, line input and echo on; 6 events
  waiting during the whole pending read).
- impl-0051: the safe API of `crossterm_winapi` 0.9.1 is `number_of_console_input_events`,
  `read_console_input` and `read_single_input_event` (both block until an event exists), the
  console mode get and set, and a `Semaphore`. It has no wait with a timeout on the input handle
  and no peek. `winapi-util` has neither. The `windows` and `windows-sys` crates offer them only as
  `unsafe` functions.
- `Cargo.lock`: `crossterm` is not in the graph; `windows` 0.62.2 and `windows-sys` 0.61.2 are,
  through other crates.
- Facts marked "to verify" come from the analyst's knowledge of the Win32 documentation and of
  `crossterm`. No web access was used for this analysis.

**Timing of this analysis.** P-01 answered Q-d052fix-01 and Q-adr010-01 on 2026-12-08 from the
options of impl-0049 and impl-0051. This analysis was written afterwards for C001-ADR-015, with the
candidates of both questions plus one the questions did not name (D).

**Out of scope.** The Unix flush and the Windows drain of C001-ADR-010, which stay; the reading of a
standard input that is no console (Q-minttyahead-01, recorded in C001-ADR-015 rule 9); the closing
count of D-052 (C001-T-139).

## Criteria
| Criterion | Weight (%) |
|---|---|
| Input that arrives is always read: no pending read can miss it (D-052; C001-REQ-1243) | 30 |
| Safe code only (C001-CON-16) | 20 |
| Typed-ahead guarantees kept: nothing read during a turn or past a line's end, the C001-T-083 drain unchanged (C001-REQ-1243, C001-REQ-1244, C001-REQ-1245) | 20 |
| No new crate or crate feature (Principle 7, C001-NFR-005; C001-ADR-010 pins) | 10 |
| The console's own line editing kept (arrow keys, F7 history, Insert) | 10 |
| Low effort and risk within the C001-T-139 step-3 time box | 10 |

## Candidates
- **A. Polling key-event reader on `crossterm_winapi`** — while a line is awaited, the reader thread
  checks `number_of_console_input_events` every 10 ms and, once it is above 0, takes one event with
  `read_single_input_event`. A line editor in the CLI app builds the line from the key events and
  echoes it to `CONOUT$`. No read is ever pending.
- **B. Wait with a timeout through the `windows` crate** — the reader waits on the console input
  handle (`WaitForSingleObject`) behind an own safe wrapper, then reads the key events
  (`ReadConsoleInputW`) and builds the line as in A.
- **C. Watchdog on the cooked read** — the cooked read stays. A watchdog cancels a read that has
  been pending for N seconds with events waiting (`CancelSynchronousIo`) and issues it again.
- **D. `crossterm` as the event layer, without raw mode** — the reader waits with
  `crossterm::event::poll` and a timeout, reads `crossterm::event::read`, and builds the line as in
  A. The console mode is not changed.
- **E. Keep the cooked read, no fix ("do less")** — the reader stays as C001-ADR-010 left it. D-052
  stays open with impl-0049's reading as its cause candidate, and the Windows CLI test step stays
  non-blocking.

## Scores
| Candidate | Input always read | Safe code | Typed-ahead guarantees | No new crate | Line editing kept | Low effort and risk | Weighted |
|---|---|---|---|---|---|---|---|
| A. Polling reader on `crossterm_winapi` | 4 | 5 | 5 | 5 | 2 | 4 | 4.30 |
| B. Wait through the `windows` crate | 5 | 1 | 5 | 3 | 2 | 3 | 3.50 |
| C. Watchdog on the cooked read | 2 | 1 | 3 | 3 | 5 | 3 | 2.50 |
| D. `crossterm` event layer | 5 | 5 | 4 | 1 | 2 | 3 | 3.90 |
| E. Keep the cooked read | 1 | 5 | 3 | 5 | 5 | 5 | 3.40 |

Justifications:

- **A.**
  - Input 4: no read is pending, so no wake-up can be missed; each check sees the event count. A key
    waits up to 10 ms before it is read. That the hang is gone is shown only by the closing count
    of C001-T-139.
  - Safe 5, no new crate 5: the calls of impl-0051 on the pinned crate.
  - Typed-ahead 5: the reader reads only while a line is awaited, one event at a time, so it stops
    at the Enter key press that ends the line. Later records stay in the buffer for the drain.
  - Line editing 2: Backspace and Enter only; arrow-key editing, F7 history and Insert are dropped.
  - Effort 4: a line editor of about 170 lines that is independent of the platform and unit-tested
    on the three platforms, plus a small reader. Built within the box (commit 3ee77fc).
- **B.**
  - Input 5: a true wait on the handle, no polling delay.
  - Safe 1: the wait and the read are `unsafe` functions in `windows`; the wrapper puts `unsafe`
    code in a workspace crate and needs an exception to C001-CON-16.
  - Typed-ahead 5, line editing 2: as A.
  - No new crate 3: `windows` is in the graph, but it would become a direct dependency of the cli
    crate with new features (the console API).
  - Effort 3: the wrapper, its review and the exception process.
- **C.**
  - Input 2: it treats the symptom. Each lost wake-up still stalls the read for N seconds, and the
    D-052 tests would still wait.
  - Safe 1: `CancelSynchronousIo` is an `unsafe` function in `windows` and `windows-sys`.
  - Typed-ahead 3: a cancelled cooked read can drop the part of a line it had taken (to verify), and
    the cancel must never be taken as the end of input.
  - No new crate 3: as B.
  - Line editing 5: the console's editor stays.
  - Effort 3: cancel and retry on a separate thread, with a race between the cancel and a read that
    completes.
- **D.**
  - Input 5: `crossterm` waits on the input handle with a timeout (to verify).
  - Safe 5: the foreign calls stay inside `crossterm`.
  - Typed-ahead 4: `crossterm` keeps its own event queue. If it reads records before the app asks
    for them (to verify), the C001-T-083 drain must also empty that queue, and its Enter presses
    must count for ERR-CLI-009.
  - No new crate 1: `crossterm` and its dependencies enter the graph; C001-OA-009 ranked
    `crossterm` as the input layer below the thin wrappers.
  - Line editing 2: as A.
  - Effort 3: a crate review (`cargo deny`, `docs/dependencies.md`) on top of A's line editor.
- **E.**
  - Input 1: the lost read of impl-0049 stays.
  - Safe 5, no new crate 5, line editing 5, effort 5: nothing changes.
  - Typed-ahead 3: the guarantees hold when the read works, but a missed wake-up loses the typed-ahead
    line.

Arithmetic (weights 0.30, 0.20, 0.20, 0.10, 0.10, 0.10):
A = 1.20 + 1.00 + 1.00 + 0.50 + 0.20 + 0.40 = 4.30;
B = 1.50 + 0.20 + 1.00 + 0.30 + 0.20 + 0.30 = 3.50;
C = 0.60 + 0.20 + 0.60 + 0.30 + 0.50 + 0.30 = 2.50;
D = 1.50 + 1.00 + 0.80 + 0.10 + 0.20 + 0.30 = 3.90;
E = 0.30 + 1.00 + 0.60 + 0.50 + 0.50 + 0.50 = 3.40.

## Sensitivity

A leads D by 0.40 and B by 0.80.

- **A against D.** D would lead only if the "no new crate" weight fell below 2 % with its points
  moved to "input always read" (at 0: A 4.20, D 4.30). Not plausible: P-01's ruling on Q-adr010-01 (mailbox
  cnd-0040) makes a new crate a reason to stop and ask, and A's gap on that criterion is a delay of
  up to 10 ms, not a lost line. If D's queue proved harmless (typed-ahead 5), D would score 4.10 and
  still trail A.
- **A's open point.** If the closing count of C001-T-139 showed a hang in the new reader (input 3),
  A would score 4.00, a near tie with D (3.90). The fix would then be looked at again in C001-T-139
  before any change of mechanism goes to P-01.
- **B.** B leads only if the safe-code weight fell below 4 % with its points moved to "input always
  read", which C001-CON-16 rules out.

No near tie.

## Presented
1. A. Polling key-event reader on `crossterm_winapi` (recommended) — 4.30
2. D. `crossterm` as the event layer, without raw mode — 3.90
3. B. Wait with a timeout through the `windows` crate — 3.50

P-01 saw A, B and E in Q-adr010-01, and A, C and E in Q-d052fix-01. D was not put to P-01: the survey
of impl-0051 covered the pinned crates and the `windows` crates only. D does not change the
recommendation.

## Recommendation

**A. Polling key-event reader on `crossterm_winapi`.** It is the only candidate that removes the
pending read with the pinned crates and safe code only, and it keeps every later key in the console
buffer for the drain of C001-T-083. No near tie: the margin to D is 0.40.

## Rejected
- E. Keep the cooked read — D-052's lost read stays, and with it a lost typed-ahead line
  (C001-REQ-1243).
- C. Watchdog on the cooked read — needs `unsafe` code in a workspace crate (C001-CON-16), and it
  only shortens each lost wake-up instead of removing it.
