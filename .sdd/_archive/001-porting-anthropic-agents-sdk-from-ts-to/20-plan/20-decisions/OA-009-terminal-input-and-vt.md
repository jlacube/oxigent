---
id: "C001-OA-009"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-009 — Terminal input-buffer flush and Windows virtual-terminal query

## Problem

The CLI app (C001-COMP-015) needs three terminal operations that `std` does not offer:

1. **Flush the terminal input buffer on Linux and macOS.** Before an approval or trust prompt, the
   app discards every queued typed-ahead line and every byte already waiting in the terminal's
   input buffer, a partial line included (C001-REQ-1244, C001-AC-1244.1; C001-IF-004 "Terminal
   input").
2. **The same flush on Windows**, for the console input buffer.
3. **Read the Windows console mode.** The restore sequence is written to standard error only while
   virtual terminal processing is on for the screen buffer, read through a safe API
   (C001-REQ-1248, C001-AC-1248.1; C001-IF-004 "Terminal state").

**Binding constraints.**

- No `unsafe` in workspace crates (C001-CON-16, Principle 2). `libc::tcflush`, and the Win32
  `FlushConsoleInputBuffer` and `GetConsoleMode` of `windows` or `windows-sys`, are all foreign
  calls that need `unsafe`.
- The cli crate may depend on external crates; among workspace crates only on `oxigent` and
  `oxigent-protocol` (C001-CON-13, C001-NFR-013).
- The app is a line-based conversation with one reader of standard input (C001-IF-004, C001-DEC-010);
  a full-screen terminal UI is out of scope for CHG-001.
- Minimal, maintained, permissive dependencies (Principle 7, forbidden list, C001-NFR-005).

**Facts that bind every candidate** (analyst's knowledge; to verify in tests):

- **Unix.** In canonical mode the partial line sits in the kernel's line buffer, even while the
  reader is blocked in `read`; `tcflush(stdin, TCIFLUSH)` discards it.
- **Windows console.** While a cooked-mode read is pending, the characters typed so far are held by
  that read, not by the console input buffer. A flush or drain then cannot discard the partial
  line. The CLI reader on Windows must therefore not keep a cooked read pending while a turn runs:
  typed-ahead input stays in the console buffer until the turn ends, or until a prompt flushes it.
- **Git Bash's mintty**, without a pseudo console, gives the app pipes, not a console. `is_terminal()`
  is still true (std recognises MSYS and Cygwin ptys), but every console call fails there, so the
  flush can be best-effort only, and the console-mode query has no answer.

**Out of scope.** The escape form, the restore bytes and the type-ahead queue logic (C001-IF-004);
signal handling (`tokio::signal`).

**Evidence.** C001-R-003 §G (`crossterm` 0.29.0, MIT, updated 2025-04-05). Other crate facts come
from the analyst's general knowledge and are marked "to verify"; no web source was available.

## Criteria
| Criterion | Weight (%) |
|---|---|
| Meets C001-REQ-1244 and C001-REQ-1248 on Linux, macOS and Windows (complete flush, correct VT gating) | 35 |
| Safe-code compliance (C001-CON-16) | 15 |
| Light, maintained, permissive dependencies (Principle 7) | 20 |
| Fit with the line-based CLI: no change to its input model, and works as far as possible under mintty | 15 |
| Low effort | 15 |

## Candidates
- **A. Thin safe wrappers per OS.**
  - Unix: `nix::sys::termios::tcflush(stdin, TCIFLUSH)`, the `nix` already in the tree through
    C001-ADR-003.
  - Windows flush: `crossterm_winapi`. Pending console input records are counted with
    `Console::number_of_console_input_events` and read away with `Console::read_console_input` on
    the `CONIN$` handle, or flushed by a flush method if the crate has one (to verify). Draining
    also counts the Enter key presses, which feeds the ERR-CLI-009 notice.
  - Windows console mode: `winapi_util::console::mode` on the standard-error handle; `winapi-util`
    is probably already a transitive dependency of the file-search crates on Windows (to verify).
- **B. `crossterm` as the input layer.** Raw-mode event reading with an own line editor. The flush
  drains pending events and clears the editor's buffer, so the partial line is always under the
  app's control. The mode query goes through `crossterm`'s Windows helper crate.
- **C. Scoped `unsafe` FFI in the cli crate.** `libc::tcflush`; `windows-sys`
  `FlushConsoleInputBuffer` and `GetConsoleMode`.
- **D. "Do less": app-level discard only.** Clear the type-ahead queue and the reader's own buffer,
  with no OS flush; mode query through `winapi-util`.

Only four candidates: the safe wrappers known for these calls form two families, `nix` or `rustix`
on Unix and console-wrapper crates on Windows. Swapping `rustix` for `nix`, `crossterm_winapi`'s
console-mode type for `winapi-util`, or `termwiz` for `crossterm` gives variants of A and B, not new
candidates.

## Scores
| Candidate | Meets the requirements | Safe code | Light dependencies | Fit with the line-based CLI | Low effort | Weighted |
|---|---|---|---|---|---|---|
| A. Thin safe wrappers | 4 | 5 | 3 | 4 | 4 | 3.95 |
| B. `crossterm` input layer | 4 | 5 | 3 | 1 | 2 | 3.20 |
| C. Scoped `unsafe` FFI | 4 | 1 | 5 | 4 | 4 | 3.75 |
| D. App-level discard only | 2 | 5 | 4 | 5 | 5 | 3.75 |

Justifications:

- **A.** Requirements 4: complete on Unix, and on a Windows console as long as no cooked read is
  pending (the reader rule above). Best-effort under mintty, as for every candidate. Safe 5.
  Dependencies 3: `nix` is shared; `crossterm_winapi` is small, but its release activity and its
  `winapi` 0.3 dependency are to check against RustSec. Fit 4: the line reader stays; on Windows
  it reads only outside turns. Effort 4.
- **B.** Requirements 4: complete on a console, but `crossterm` does not run under mintty without a
  pseudo console, so prompts fail there, and its Windows ANSI-support check may switch the mode on,
  which conflicts with gating on the mode the user has. Safe 5. Dependencies 3: `crossterm` and its
  helpers (`mio`, `signal-hook`, `parking_lot`, `crossterm_winapi`; to verify). Fit 1: raw mode
  replaces the line discipline, so the app must edit lines itself, receive Ctrl+C as a key rather
  than SIGINT (C001-REQ-1239), and handle output newlines while raw mode is on. Effort 2.
- **C.** Requirements 4: the same semantics as A, with the same Windows reader rule. Safe 1: against
  C001-CON-16. Dependencies 5: `libc` and `windows-sys` are already in the tree. Fit 4. Effort 4.
- **D.** Requirements 2: the partial line and the bytes not yet read by the app survive, which
  breaks the "partial line included" clause of C001-REQ-1244 (Must). Safe 5. Dependencies 4. Fit 5.
  Effort 5.

Arithmetic (weights 0.35, 0.15, 0.20, 0.15, 0.15): A = 1.40 + 0.75 + 0.60 + 0.60 + 0.60 = 3.95;
B = 1.40 + 0.75 + 0.60 + 0.15 + 0.30 = 3.20; C = 1.40 + 0.15 + 1.00 + 0.60 + 0.60 = 3.75;
D = 0.70 + 0.75 + 0.80 + 0.75 + 0.75 = 3.75.

## Sensitivity

A leads B, the only other presentable candidate, by 0.75. No plausible weight change reverses
that order, because B loses on fit and effort, which A does not. The plausible flip is against C. If
C001-CON-16 were revised to allow a small audited `unsafe` module (safe-code score 5), C would
reach 4.35 and lead A. The same happens if the RustSec or maintenance check of `crossterm_winapi`
fails: with dependencies at 2, A drops to 3.75 and ties C. Either path requires a spec revision of
C001-CON-16, a decision for P-01, so C stays rejected under the approved spec.

## Presented
1. A. Thin safe wrappers: `nix` + `crossterm_winapi` + `winapi-util` (recommended) — 3.95
2. B. `crossterm` as the input layer — 3.20

Only two candidates are presentable: C breaks C001-CON-16 and D breaks C001-REQ-1244.

## Recommendation

**A. Thin safe wrappers per OS**: it meets both requirements through safe APIs, keeps the
line-based reader, and adds at most two small Windows-only crates. No near tie: the margin to B is
0.75.

## Rejected
- C. Scoped `unsafe` FFI — breaks C001-CON-16 (would need a spec revision and a Principle 2
  justification); first fallback if `crossterm_winapi` fails verification and P-01 revises the
  constraint.
- D. App-level discard only — leaves the partial line and unread bytes, breaking C001-REQ-1244
  (Must).
