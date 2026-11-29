---
id: "C001-ADR-010"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-010 — Terminal input-buffer flush and Windows virtual-terminal query

## Context and problem

Before every approval or trust prompt, the CLI app (C001-COMP-015) must discard all terminal input
entered before the prompt appeared, the bytes waiting in the terminal's input buffer and a partial
line included (C001-REQ-1244; C001-IF-004 "Terminal input"). That way a line typed ahead can
never approve, deny or trust. On Windows it writes the restore sequence of C001-IF-004 "Terminal
state" only while virtual terminal processing is on for the screen buffer, read through a safe API
(C001-REQ-1248).

C001-CON-16 rules out `unsafe` in workspace crates. `std` has neither `tcflush` nor the Windows
console calls. `libc`, `windows` and `windows-sys` expose them only as `unsafe` foreign functions.
Without a decision, the implementer would either write `unsafe` code or implement only the
app-level discard, which leaves the partial line and breaks C001-REQ-1244.

## Considered options

Analysis: [OA-009](OA-009-terminal-input-and-vt.md) (C001-OA-009), four candidates (the reason
there is no fifth is given there). Presented:

1. **Thin safe wrappers per OS** (3.95) — `nix` termios `tcflush` on Unix; on Windows,
   `crossterm_winapi` to drain the console input buffer and `winapi-util` to read the console mode
   of standard error.
2. **`crossterm` as the input layer** (3.20) — raw-mode events with an own line editor; replaces the
   line discipline and does not run under mintty without a pseudo console.

Rejected in OA-009: scoped `unsafe` FFI (against C001-CON-16) and app-level discard only (breaks
C001-REQ-1244).

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-terminal-01, Round 1 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "nix + crossterm_winapi + winapi-util (Recommended)"

Chosen: **thin safe wrappers per OS**, behind one `terminal` module of the cli crate with three
functions: `discard_pending_input() -> io::Result<usize>`, which returns the number of discarded
lines; `interprets_control_sequences(stderr) -> bool`; and the restore writer that uses it.

- **Linux and macOS:** discard the reader's own buffered bytes and queued lines, then
  `nix::sys::termios::tcflush(stdin, TCIFLUSH)`. The kernel holds the partial line in canonical
  mode, so the flush removes it even while the reader is blocked.
- **Windows console:** the stdin reader holds no cooked read pending while a turn runs. Typed-ahead
  input stays in the console input buffer until the turn ends, when it is read line by line as
  C001-REQ-1243 requires. Before a prompt, the buffer is drained through `crossterm_winapi`
  (`number_of_console_input_events`, `read_console_input` on `CONIN$`). The Enter key presses
  drained give the ERR-CLI-009 count. A flush method is used instead if the crate offers one.
- **Windows console mode:** `winapi_util::console::mode` on the standard-error handle. The restore
  sequence is written only when the call succeeds and `ENABLE_VIRTUAL_TERMINAL_PROCESSING` (0x0004)
  is set. The app never changes the mode.

This meets both requirements through safe APIs and keeps the line-based reader of C001-IF-004. It
adds at most two small Windows-only crates; `nix` is shared with C001-ADR-003 and C001-ADR-008.
The margin to the `crossterm` input layer is 0.75, so there is no near tie.

**`unsafe`:** none in the project's code. The foreign calls stay inside `nix`, `crossterm_winapi`
and `winapi-util`.

## Consequences

- **Good:** the typed-ahead guarantee of C001-REQ-1244 holds on Linux, macOS and Windows consoles,
  Windows Terminal included through its pseudo console. Draining on Windows yields the discarded
  line count for ERR-CLI-009 directly. No raw mode, so Ctrl+C stays a signal (C001-REQ-1239,
  C001-REQ-1240).
- **Bad:** `crossterm_winapi` depends on `winapi` 0.3 (to verify), an old binding crate. If either is
  flagged by RustSec, the fallback needs a revision of C001-CON-16 (OA-009 sensitivity).
- **Open point, Git Bash's mintty without a pseudo console** (for the conductor; needs a
  clarification of C001-IF-004 in a spec revision):
  - Standard input and error are MSYS ptys. `is_terminal()` is true, but every console call fails.
  - The flush is therefore best-effort there: the app-level discard still applies, but a partial
    line in the pty layer survives.
  - The literal mode rule writes no restore sequence there, although mintty interprets control
    sequences. The spec's rationale ("with the mode off the result text cannot set terminal state
    either") therefore does not hold for that terminal.
  - Proposed clarification: a terminal handle whose console-mode query fails counts as
    interpreting control sequences, which matches the main clause of C001-REQ-1248. Until it is
    confirmed, the literal rule applies and the gap is a residual risk for architecture.md §6.1.
- **Components:** C001-COMP-015 only. No library crate is affected (C001-CON-13, C001-NFR-013).
- **Constraints:** C001-CON-16 (met), C001-CON-13 (external crates only in the cli crate),
  C001-CON-17 (MSRV floor).
- **Follow-up tasks:** C001-AC-1244.1 and C001-AC-1248.1 tests on the three CI platforms with a
  pseudo terminal or pseudo console, including a partial line typed before the prompt and, on
  Windows, input typed while a turn runs.
- **Follow-up actions, to verify** (no web access during this decision):
  - the signature and cargo feature of `nix::sys::termios::tcflush`;
  - the existence and safety of `winapi_util::console::mode` and its standard-error handle;
  - the methods of `crossterm_winapi::Console` named above, or a flush method;
  - the licences, `rust-version` values and RustSec status of `crossterm_winapi`, `winapi` and
    `winapi-util`;
  - whether `winapi-util` is already in the tree;
  - `cargo deny check`;
  - the Windows console's handling of a partial line when no read is pending.
