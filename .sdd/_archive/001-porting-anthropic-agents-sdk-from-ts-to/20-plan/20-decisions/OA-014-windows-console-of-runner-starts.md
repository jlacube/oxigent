---
id: "C001-OA-014"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-014 — Windows: the mechanism that starts the runner's shells off the runtime's console

## Problem

On Windows, the process runner (C001-COMP-016) starts Git Bash for three callers: each Bash command
(C001-COMP-012), each key-helper run (C001-COMP-010) and the session query that the permission
engine (C001-COMP-005) needs (C001-IF-011 §8). Today the shell inherits the console of the runtime
process. Defect D-057 records the consequence: the MSYS2 runtime's console master thread of that
shell reads the input records typed at the runtime's console, so the CLI app can lose a line typed
right after a Bash call (the outside cause of D-052). The approved spec revision requires that no
process of these trees is attached to the runtime's console: C001-REQ-0532 (Must), C001-REQ-0242
(Should) and C001-REQ-0775 (Must), with the rule of C001-IF-012 §9 "Console on Windows" (items 1 to
6). Architecture §6.2 (D-057 entry) puts the rule in the runner only and leaves the mechanism to
this analysis.

**Binding constraints.**

- C001-CON-16: no `unsafe` code in workspace crates.
- C001-ADR-003 and C001-IF-012 §9 item 3: the shell is created suspended, assigned to its Job
  Object, then resumed; kill-on-close, the stop by terminating the job and the wait until the job
  is empty stay as they are.
- C001-IF-012 §9 item 4: standard input stays an empty pipe closed at once (C001-REQ-0502);
  standard output and standard error stay two separate pipes.
- C001-NFR-002: at most 1 s from interrupt or cancel to the exit of the last process of the tree,
  also on Windows with Git Bash. The job counts as empty only when the console host process that
  Windows starts for a new console has also gone, if that process is in the job.
- Principle 7 and C001-NFR-005: minimal, vetted dependencies.

**Evidence** (read in the pinned `process-wrap` 11.0.0 sources and in the repository):

- `crates/oxigent-core/src/process/runner.rs` › `run`: registers `JobObject` (Windows) and
  `KillOnDrop` on a `CommandWrap`. No creation flag is set.
- `process-wrap` `src/tokio/job_object.rs` › `JobObject::pre_spawn`: sets the command's creation
  flags itself, from the flags of a `CreationFlags` wrapper plus `CREATE_SUSPENDED`. A flag set
  directly on the inner command is therefore replaced.
- `process-wrap` `src/windows.rs` › `job_creation_flags`: keeps the caller's flags, adds
  `CREATE_SUSPENDED`, and resumes the shell after the assignment unless the caller asked for
  suspension itself.
- `process-wrap` `src/tokio/creation_flags.rs` › `CreationFlags(pub u32)`: a safe wrapper.
  `tests/tokio_windows/creation_flags_job_object.rs` in the published crate starts a process with
  `CREATE_NO_WINDOW` and `JobObject` in both registration orders, checks that it was created
  suspended, and checks that it ran to a successful exit.
- `process-wrap` manifest: the feature `creation-flags` enables `dep:windows` and the `windows`
  feature `Win32_System_Threading`. The pinned feature `job-object` already enables both.
- `windows-sys` 0.61.2 (in `Cargo.lock`): `CREATE_NO_WINDOW` = `0x0800_0000`,
  `DETACHED_PROCESS` = `0x8`, `CREATE_NEW_CONSOLE` = `0x10`.
- Facts marked "to verify" come from the analyst's knowledge of the Win32 documentation and of the
  MSYS2 runtime. No web access was used for this analysis.

**Out of scope.** Where the rule lives (fixed by architecture §6.2: in C001-COMP-016 only); the
helper program of the console checks (C001-OA-015); the closing count of D-057 and D-052
(Q-winconsole-02, C001-T-139); Linux and macOS, which have no console attachment to change.

## Criteria
| Criterion | Weight (%) |
|---|---|
| Console rule met for the whole tree, pipes kept (C001-REQ-0532, C001-REQ-0242, C001-REQ-0775; C001-IF-012 §9 items 1 and 4) | 30 |
| Job Object order and job emptying kept, console host included (C001-ADR-003; C001-IF-012 §9 item 3) | 20 |
| Safe code only (C001-CON-16) | 15 |
| Low stop latency and start cost (C001-NFR-002) | 10 |
| Light dependency footprint (Principle 7, C001-NFR-005) | 10 |
| Predictable behaviour for the programs of the tree (Git Bash, console programs, no visible window) | 15 |

## Candidates
- **A. `CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` wrapper** — the runner registers
  `CreationFlags(CREATE_NO_WINDOW)` next to `JobObject` and `KillOnDrop`. The shell gets a console
  of its own without a window, and the processes it starts inherit that console. Needs the crate
  feature `creation-flags`.
- **B. `DETACHED_PROCESS` through the same wrapper** — the shell has no console at all. Each console
  program that it starts gets whatever console Windows or the MSYS2 runtime gives it.
- **C. A new console with a hidden window** — `CREATE_NEW_CONSOLE` plus the show state `SW_HIDE` in
  the start-up information of the shell.
- **D. A pseudo console per start** — the shell is started on a ConPTY of its own, through
  `portable-pty` (in the graph for `oxigent-it` only, C001-ADR-011), `conpty`, or own Win32 code.
- **E. "Do less": `CREATE_NEW_PROCESS_GROUP` through the same wrapper** — the tree stays on the
  runtime's console, but no longer receives the console's Ctrl+C.

## Scores
| Candidate | Console rule | Job order and emptying | Safe code | Latency and start cost | Light dependencies | Predictable behaviour | Weighted |
|---|---|---|---|---|---|---|---|
| A. `CREATE_NO_WINDOW` via `CreationFlags` | 5 | 4 | 5 | 4 | 5 | 4 | 4.55 |
| B. `DETACHED_PROCESS` via `CreationFlags` | 4 | 3 | 5 | 3 | 5 | 2 | 3.65 |
| C. Hidden new console | 5 | 4 | 1 | 4 | 4 | 3 | 3.70 |
| D. Pseudo console per start | 2 | 1 | 3 | 2 | 2 | 2 | 1.95 |
| E. `CREATE_NEW_PROCESS_GROUP` only | 1 | 5 | 5 | 5 | 5 | 4 | 3.65 |

Justifications:

- **A.**
  - Console rule 5: the shell starts on a new console that has no window, and every process it
    starts inherits that console, so no process of the tree is on the runtime's console. The
    MSYS2 console master thread of D-057 then reads the shell's own console, where nobody types.
    The flag changes no standard handle, so the pipes of item 4 stay.
  - Job 4: `job_creation_flags` keeps the flag, adds `CREATE_SUSPENDED` and resumes after the
    assignment, and the crate's own test covers this composition. Not yet shown: that the job
    empties when the tree ends with the console host of the new console included (to verify on
    the Windows runner, as architecture §6.2 requires).
  - Safe 5: `CreationFlags(u32)` is a safe API.
  - Latency 4: one console host process per start (a few milliseconds, to measure); the stop
    still terminates the job at once.
  - Dependencies 5: the feature brings no crate and no `windows` feature that `job-object` does
    not already enable.
  - Behaviour 4: a documented Win32 flag, named by C001-IF-012 §9 item 2 as the expected
    mechanism. A program that reads or writes the console itself (`CONIN$`, `CONOUT$`) waits or is
    not seen, as item 5 states.
- **B.**
  - Console rule 4: the shell is on no console, so the rule holds. Each console program it starts
    still gets a console of its own, which Windows normally creates with a window (to verify).
  - Job 3: the suspended start is unchanged, but a console host can appear per console program
    instead of per shell, so more processes must leave the job before it is empty.
  - Safe 5, dependencies 5: same wrapper and feature as A.
  - Latency 3: a console and its host per console program in the tree.
  - Behaviour 2: what a child gets depends on the MSYS2 runtime's undocumented handling of a
    process without a console (a hidden console, or a visible window per program; to verify).
- **C.**
  - Console rule 5 and job 4: the same console outcome and job behaviour as A.
  - Safe 1: `std` offers the window show state only as an unstable API (architecture §6.2; not
    rechecked here). On the stable toolchain of C001-NFR-010, the show state needs the start-up
    information of `CreateProcessW`, which is `unsafe` code.
  - Latency 4, dependencies 4 (own Win32 code would need a direct `windows` dependency).
  - Behaviour 3: a window is created and then hidden. With a default terminal application set on
    Windows 11, a new console window can be handed to that application (to verify).
- **D.**
  - Console rule 2: the tree is off the runtime's console, but the available crates wire the
    standard streams to the pseudo console, so standard output and standard error merge into one
    VT stream, against item 4.
  - Job 1: `portable-pty` and `conpty` call `CreateProcessW` themselves, so `process-wrap` cannot
    create the shell suspended and assign it first; assigning after the start is the escape race
    that C001-OA-007 rejected.
  - Safe 3: safe APIs exist, but assigning their child to a job needs its raw handle, which is
    usable only through `unsafe` (C001-ADR-011 rule 2).
  - Latency 2: a pseudo console, its host and VT rendering per command.
  - Dependencies 2: `portable-pty` would enter `oxigent-core`, a shipped crate.
  - Behaviour 2: output passes through terminal rendering (line wrapping, escape sequences, the
    cursor-position query of C001-ADR-011 rule 4), which changes the tool result text.
- **E.**
  - Console rule 1: the tree stays attached to the runtime's console and still reads its input
    records, which is the cause of D-057. This fails the Must requirement C001-REQ-0532.
  - Job 5, safe 5, latency 5, dependencies 5: no new console and no new crate.
  - Behaviour 4: only Ctrl+C delivery changes.

Arithmetic (weights 0.30, 0.20, 0.15, 0.10, 0.10, 0.15):
A = 1.50 + 0.80 + 0.75 + 0.40 + 0.50 + 0.60 = 4.55;
B = 1.20 + 0.60 + 0.75 + 0.30 + 0.50 + 0.30 = 3.65;
C = 1.50 + 0.80 + 0.15 + 0.40 + 0.40 + 0.45 = 3.70;
D = 0.60 + 0.20 + 0.45 + 0.20 + 0.20 + 0.30 = 1.95;
E = 0.30 + 1.00 + 0.75 + 0.50 + 0.50 + 0.60 = 3.65.

## Sensitivity

A leads C by 0.85 and B by 0.90.

- **No weight change flips the ranking.** A scores at least as high as B and C on every criterion,
  so only a change of A's scores can move it below them.
- **A's open point.** A's main uncertainty is the job score: whether the job empties when the tree
  ends, the console host included. If the runner check showed a late emptying (job score 2), A
  would score 4.15 and still lead. If it showed a job that does not empty, or a C001-NFR-002
  failure, A would no longer meet C001-ADR-003 or C001-NFR-002. B, the next presentable
  candidate, would then be decided by P-01 (C001-ADR-013, rule 7).
- **C.** C would reach 4.30 only if a stable `std` API for the show state composed with
  `process-wrap` (safe score 5). It would still trail A, and it gives the same console outcome as A
  with an extra window state.

No near tie.

## Presented
1. A. `CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` wrapper (recommended) — 4.55
2. B. `DETACHED_PROCESS` through the same wrapper — 3.65

Only two candidates are presentable: C, D and E each break a constraint, the interface or a Must
requirement.

## Recommendation

**A. `CREATE_NO_WINDOW` through the `CreationFlags` wrapper.** It meets the console rule for the
whole tree with one safe call in the runner. It keeps the suspended start and the Job Object of
C001-ADR-003, and it adds no crate. No near tie: the margin to B is 0.90. B stays the named fallback
if the runner check of the console host or of C001-NFR-002 fails.

## Rejected
- C. Hidden new console — on the stable toolchain the window show state needs `unsafe` code in a
  workspace crate (C001-CON-16), and it gives no console outcome that A does not give.
- D. Pseudo console per start — the shell can no longer be assigned to its job before it runs
  (C001-ADR-003), and the separate output pipes are lost (C001-IF-012 §9 item 4).
- E. `CREATE_NEW_PROCESS_GROUP` only — the tree stays on the runtime's console and still reads its
  input records, against the Must requirement C001-REQ-0532.
