---
id: "C001-T-083"
title: "Terminal module: discard typed-ahead input and restore terminal state"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: blocked
depends_on: [C001-T-003, C001-T-077, C001-T-079, C001-T-082, C001-T-100]
implements: [C001-REQ-1244, C001-REQ-1248]
satisfies_ac: []
verified_by: [C001-TS-1331, C001-TS-1332, C001-TC-085]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-019]
estimate: M
report: { commit: null, completed_at: null, notes: "blocked: D-044: TS-1331 bytes not observable on Windows through ConPTY; module tests (7), TS-1332 (3 platforms) and TS-1331 (Linux, macOS) pass, CI 47517512730 on c369bfd; mintty run recorded" }
---

# C001-T-083 — Terminal module: discard typed-ahead input and restore terminal state

## Intent

Implement the `terminal` module of C001-ADR-010: discard all pending terminal input before every
approval or trust prompt (reader buffer, queued lines and the kernel or console buffer, partial line
included) and count discarded lines for ERR-CLI-009; write the fixed restore sequence on standard
error before prompts, at the input prompt and at exit once standard output has received a control
character, on Windows only while virtual terminal processing is on for standard error.

- **Interfaces:** C001-IF-004 "Terminal input" (best-effort flush, event-level drain on Windows consoles) and "Terminal state" (failed console-mode query on a terminal handle counts as interpreting control sequences), both recorded by C001-T-100; the note under C001-TS-1332 names the unit-level check of this task.
- **ADRs:** C001-ADR-010 (`nix` `tcflush`; `crossterm_winapi` drain; `winapi-util` console mode). C001-T-003 outcome (`docs/dependencies.md`, C001-ADR-010 section): `crossterm_winapi` 0.9.1 has no flush method, so the event-level drain row of `10-strategy.md` §5 applies (a safe read exists, and a probe showed it also removes a partial line); `winapi_util::console::mode` passed; `nix` `tcflush` passed. `crossterm_winapi` and `winapi-util` declare no `rust-version`: they pass by building on the MSRV (P-01 decision 2 of C001-T-003).
- **mintty (Q-mintty-01, 20-plan questions-log Round 5):** on Windows, when standard error is a terminal handle and the console-mode query on it fails (Git Bash's mintty without a pseudo console), the terminal counts as interpreting control sequences: the restore sequence is written. The input flush is best-effort there: the reader's buffer and queued lines are always dropped; a failing console drain is ignored. Residual risk: architecture §6.1 and C001-RISK-016.
- **Verification split:** this task owns the module-level part of C001-TC-085 (unit tests of the `terminal` module with injected console-mode results and an injected input source) and the two single-turn binary scenarios C001-TS-1331 and C001-TS-1332, which need only C001-T-079. The prompt and conversation scenarios of C001-REQ-1244 and C001-REQ-1248 are written by the tasks that build those paths: C001-TS-1329 in C001-T-084; C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327 and C001-TS-1333 in C001-T-106; C001-TS-1313 and C001-TS-1328 in C001-T-086; C001-TS-1330 in C001-T-088.
- **DoD:** C001-DOD-012 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/terminal/mod.rs` › `discard_pending_input`, `interprets_control_sequences`, restore writer | Platform split behind one API; console-mode query and input source injectable for tests |
| add | `crates/oxigent-cli/src/terminal/unix.rs`, `windows.rs` › platform code | Safe wrappers only |
| add | `crates/oxigent-cli/src/output/control_tracker.rs` › control-character tracker on standard output | Arms the restore sequence |
| add | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests | C001-TS-1331, C001-TS-1332; later tasks add theirs |

## Preconditions

- C001-T-003 (terminal crate facts verified), C001-T-077, C001-T-079 and C001-T-082 done.
- C001-T-100 done: C001-IF-004 "Terminal state" and "Terminal input" record the mintty rule and the event-level drain.

## Step outline (no production code)

1. Unix: drop the reader's buffered bytes and queued lines, then `tcflush(stdin, TCIFLUSH)` (C001-REQ-1244).
2. Windows console: drain the console input buffer at event level through `crossterm_winapi` (read input records until none are pending), partial line included; count Enter key-downs for ERR-CLI-009 (C001-T-003 outcome, `10-strategy.md` §5 row "`crossterm_winapi::Console` has no flush method").
3. Track whether standard output has received a control character; write the fixed restore sequence before prompts, at the input prompt and at exit (C001-REQ-1248).
4. Windows: write it when the console-mode query on standard error succeeds with virtual terminal processing set, or when standard error is a terminal handle and the query fails (Q-mintty-01). "Terminal handle" is what `std::io::IsTerminal` reports; that it reports MSYS and Cygwin pty pipes as terminals is checked in the Git Bash run of step 7 and has its own outcome rule in `10-strategy.md` §5. Write nothing when the query succeeds without virtual terminal processing or standard error is not a terminal; never change the mode.
5. Windows under mintty: drop the reader's buffer and queued lines; attempt the console drain and ignore its failure (best-effort flush, Q-mintty-01).
6. Unit tests with injected results: console mode on, off and query failed; a pending partial line; a failing drain.
7. Pty tests of C001-TS-1331 and C001-TS-1332 on the three platforms, plus a Git Bash mintty run recorded in `docs/parity-notes.md` (restore sequence written, flush best-effort).

## Verification

- `cargo test -p oxigent-cli terminal`
- `cargo test -p oxigent-it --test cli_terminal`

## Done when

- [ ] The module-level tests of C001-TC-085 pass on Linux, macOS and Windows
- [ ] C001-TS-1331 and C001-TS-1332 pass against the binary on the three platforms
- [ ] No `unsafe` code in the cli crate (C001-CON-16)
- [ ] A failed console-mode query on a terminal handle writes the restore sequence; a failed drain does not fail the prompt
- [ ] The Git Bash mintty run is recorded
- [ ] Progress reported
