---
id: "C001-T-083"
title: "Terminal module: discard typed-ahead input and restore terminal state"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-003, C001-T-077, C001-T-079, C001-T-082, C001-T-100]
implements: [C001-REQ-1244, C001-REQ-1248]
satisfies_ac: []
verified_by: [C001-TS-1331, C001-TS-1332, C001-TC-085]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-019, C001-RISK-033]
estimate: M
report: { commit: a2a3d48, completed_at: 2026-12-05, notes: "CI 47557241085 green: TS-1331 cfg(unix) on Linux/macOS, TS-1332 on 3 platforms, win_restore_ checks (4) and (5) exit 0 on Windows, pty capture mode self-tests on 3 platforms; ConPTY probe: (a) passed, (b) ConPTY adds raw ESC and BEL (ESC[6n, ESC[?9001h, ESC[?1004h, ESC[m, title OSC ending BEL, ESC[?25h/l, cursor moves, ESC[?9001l, ESC[?1004l), (c) passed -> D-045 on C001-TS-1321; mintty run recorded" }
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
- **Verification split:** this task owns three parts of C001-TC-085: the module-level part (unit tests of the `terminal` module with injected console-mode results and an injected input source), the two single-turn binary scenarios C001-TS-1331 and C001-TS-1332, which need only C001-T-079, and the Windows checks below. The prompt and conversation scenarios of C001-REQ-1244 and C001-REQ-1248 are written by the tasks that build those paths:
  - C001-TS-1329 in C001-T-084;
  - C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327 and C001-TS-1333 in C001-T-106;
  - C001-TS-1313 and C001-TS-1328 in C001-T-086;
  - C001-TS-1330 in C001-T-088.

  C001-TS-1326 to C001-TS-1331 and C001-TS-1333 are `@unix` (D-044).
- **Windows coverage of C001-REQ-1248 (D-044; Q-ts1331windows-01 and Q-restorewindows-01, 10-spec questions-log Rounds 40 and 41; C001-DOD-037):** the ConPTY pseudo-console interprets the restore sequence written to a terminal standard error instead of passing its bytes on. So C001-TS-1331 runs on Linux and macOS only. Its test is gated with `#[cfg(unix)]`, the `@unix` mapping of `60-test-plan.md` §5. The `#[cfg_attr(windows, ignore = "D-044 …")]` attribute that the test carries now is removed, so no ignored test remains for D-044. On Windows, checks (4) and (5) of the note under C001-TS-1332 replace these binary-level checks. They are unit-level tests, outside the binary. Each one sits in the task that builds its write point (rule "A scenario runs where all its parts exist", `handoff.md`):
  - **this task:** all of check (4), and check (5) for the write before exit with status 0, with the "Plain." counter-case. Both use the restore writer, the control tracker and the exit write point that this task builds;
  - **C001-T-084:** check (5) at each return to the input prompt;
  - **C001-T-106:** check (5) before an approval prompt (built by C001-T-085), with the ERR-CLI-009 notice after discarded typed-ahead lines and with the first prompt line otherwise. It sits beside the `@unix` approval-prompt scenarios of that task;
  - **C001-T-086:** check (5) before a trust prompt, in the same two forms;
  - **C001-T-087:** check (5) before exit with the failed-run status `<F>` and with status 3 (status 3 added by the D-045 spec revision);
  - **C001-T-088:** check (5) before exit with 130 and with 143.

  Each later task adds its own part to C001-TC-085 with the "Plain." counter-case of its write points. They are `#[cfg(windows)]` unit tests in `crates/oxigent-cli`, beside the code of their write point, with names that start with `win_restore_`. They run in the `win-gb` leg (`60-test-plan.md`, C001-TC-085). The injection seams that these tasks use (the console-mode query result and the terminal check of standard error) are built here.
- **ConPTY probe (Q-ctrlwindowsmeasure-01, 10-spec questions-log Round 41; Q-ctrlmeasureprobe-01, 20-plan questions-log Round 12; critic CR-105 and the critic's "Observation outside the reviewed set" of the D-044 re-review):** C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 run on Windows. They check that standard error holds no raw control character, with a terminal or a captured pseudo-terminal. ConPTY may add or drop control characters. None of the four can run as written here: their standard-error parts are built by C001-T-085 and C001-T-087. So step 9 is a probe, not a scenario as written: before this task is reported done, it runs the setup of C001-TS-1321 on the binary as built under this task's Windows `pty` harness and records three outcomes (a) to (c). It is the evidence that the C001-TC-084 note asks of this task. A failure is raised as a new defect before C001-T-087 and C001-T-106 start, and a failure of part (a) before C001-T-084 starts (C001-RISK-033). The probe adds no scenario to `verified_by`; each of the four still runs and counts in the task that the C001-TC-084 row names.
- **`pty` capture mode (critic CR-53 of the D-043 and D-044 re-review):** the CAP-12 setup "with a terminal" attaches standard input and standard error to a pseudo-terminal and captures standard output separately (`10-spec/20-capabilities/CAP-12-cli-app/acceptance.md`, preamble). The `pty` harness of C001-T-077 gives the pseudo-terminal to all three streams and returns the whole terminal transcript as standard output. Later runs read `json` records or answer lines from standard output with a terminal: C001-TS-1205, C001-TS-1208 and C001-TS-1216 in C001-T-084, C001-TS-1224 in C001-T-085, C001-TS-1258 in C001-T-087 and the interrupted JSON-lines run in C001-T-088. So this task adds the `pty` capture mode to the harness (step 6): standard input and standard error stay on the pseudo-terminal, and standard output is captured apart, on Linux, macOS and Windows. Probe part (a) of step 9 measures that mode on Windows, so the later tasks use a mechanism that the probe has already measured.
- **D-044** stays open until this task is done; the conductor closes it then.
- **Size:** M, unchanged. Two scenarios and the module tests are built (c369bfd). The resumed work is test-only: the `#[cfg(unix)]` gate, the injectable terminal check of standard error, the `pty` capture mode with its harness self-test, the Windows checks of step 8 and the probe of step 9. The capture mode moves the shell-redirection wrapper that the C001-TS-1332 test already uses (`crates/oxigent-it/tests/cli_terminal.rs`, standard error to a file) into the harness, for standard output. That adds a few hours of test code, so the resumed work still fits one day.
- **DoD:** C001-DOD-012 (feeds), C001-DOD-037 (checks (1) to (4) and the exit-0 part of check (5)).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/terminal/mod.rs` › `discard_pending_input`, `interprets_control_sequences`, restore writer | Platform split behind one API; console-mode query, terminal check of standard error and input source injectable for tests; standard error of the restore writer redirectable to a capture |
| add | `crates/oxigent-cli/src/terminal/unix.rs`, `windows.rs` › platform code | Safe wrappers only |
| add | `crates/oxigent-cli/src/output/control_tracker.rs` › control-character tracker on standard output | Arms the restore sequence |
| add | `crates/oxigent-cli/src/terminal/mod.rs` › Windows unit tests (`#[cfg(windows)]`, names starting with `win_restore_`) | Check (4) for every C001-TS-1331 row under the three console-mode outcomes. Check (5) for the write before exit with status 0 and its "Plain." counter-case. Standard error captured; the console-mode query result and the terminal check of standard error injected |
| add | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests | C001-TS-1331 under `#[cfg(unix)]` (D-044); C001-TS-1332 on the three platforms; later tasks add theirs |
| modify | `crates/oxigent-it/src/cli/harness.rs` › `CliRun`, `CliOutput` (created by C001-T-077) | The `pty` capture mode: an option of `CliRun` that keeps standard input and standard error on the pseudo-terminal and captures standard output apart, on the three platforms, for example by starting the binary through the platform shell with standard output redirected to a file in the run's home (the wrapper of the C001-TS-1332 test). In that mode, `CliOutput` returns the captured standard output apart from the terminal transcript, and the run's exit status is the binary's |
| modify | `crates/oxigent-it/tests/cli_harness.rs` › harness self-tests (created by C001-T-077) | Self-test of the `pty` capture mode on the three platforms: the child sees a terminal on standard input and standard error and none on standard output; the captured standard output holds only what the child wrote there; the exit status passes through unchanged; an interrupt sent in the mode reaches the binary (Windows: ConPTY mode with the Ctrl+C preflight, and no prompt from the wrapper shell) |
| modify | `docs/parity-notes.md` | The ConPTY probe of step 9 and its outcomes (a) to (c) |

## Preconditions

- C001-T-003 (terminal crate facts verified), C001-T-077, C001-T-079 and C001-T-082 done.
- C001-T-100 done: C001-IF-004 "Terminal state" and "Terminal input" record the mintty rule and the event-level drain.
- C001-T-081 done (e48a65e; the parse check of step 9 (a) reads its `json` record). No edge: the probe is a record, not a scenario.

## Step outline (no production code)

1. Unix: drop the reader's buffered bytes and queued lines, then `tcflush(stdin, TCIFLUSH)` (C001-REQ-1244).
2. Windows console: drain the console input buffer at event level through `crossterm_winapi` (read input records until none are pending), partial line included; count Enter key-downs for ERR-CLI-009 (C001-T-003 outcome, `10-strategy.md` §5 row "`crossterm_winapi::Console` has no flush method").
3. Track whether standard output has received a control character; write the fixed restore sequence before prompts, at the input prompt and at exit (C001-REQ-1248).
4. Windows: write it when the console-mode query on standard error succeeds with virtual terminal processing set, or when standard error is a terminal handle and the query fails (Q-mintty-01). "Terminal handle" is what `std::io::IsTerminal` reports; that it reports MSYS and Cygwin pty pipes as terminals is checked in the Git Bash run of step 7 and has its own outcome rule in `10-strategy.md` §5. Write nothing when the query succeeds without virtual terminal processing or standard error is not a terminal; never change the mode.
5. Windows under mintty: drop the reader's buffer and queued lines; attempt the console drain and ignore its failure (best-effort flush, Q-mintty-01).
6. Unit tests with injected results: console mode on, off and query failed; a pending partial line; a failing drain. Add the seam for the terminal check of standard error (terminal or not, injected beside the console-mode query result) and let the restore writer write to a capture in place of standard error; steps 4 and 8 and the later parts of check (5) use both. Add the `pty` capture mode to the harness (Intent, "`pty` capture mode"; Targets) and its self-test in `cli_harness.rs` on the three platforms. Probe part (a) of step 9 uses this mode, and so do the runs of C001-T-084, C001-T-085, C001-T-087 and C001-T-088 named in the Intent.
7. Pty tests: C001-TS-1331 on Linux and macOS, gated with `#[cfg(unix)]` in place of the D-044 ignore attribute; C001-TS-1332 on the three platforms. Record a Git Bash mintty run in `docs/parity-notes.md` (restore sequence written, flush best-effort).
8. Windows unit checks (D-044, C001-DOD-037), with the setup that the note under C001-TS-1332 gives:
   - check (4): every C001-TS-1331 row in a fresh run, under the three console-mode outcomes (query failed on a terminal handle; virtual terminal processing on; virtual terminal processing off);
   - check (5) for the write before exit with status 0;
   - the "Plain." counter-case of check (5) for that write point.

   Keep the console-mode query result and the terminal check of standard error injectable for the later parts of check (5) (Intent, "Windows coverage").
9. ConPTY probe (Q-ctrlwindowsmeasure-01; Q-ctrlmeasureprobe-01), on Windows under this task's `pty` harness and before the task is reported done. It is a probe, not C001-TS-1321 as written: that scenario's escaped error report comes from C001-T-087. Run the setup of C001-TS-1321 against the binary as built: the mock answers HTTP 400 with "bad" followed by U+001B, "]0;x", U+0007 and "input"; the output-format flag is `json`; standard error is the ConPTY terminal. Record the three outcomes in the report and in `docs/parity-notes.md`:
   - (a) whether the `pty` capture mode of step 6 captures standard output apart from the terminal while standard input and standard error are the ConPTY terminal (critic CR-105 and CR-53), and whether the captured `json` record parses with the raw U+001B and U+0007 in its message (the second Then step; the renderer of C001-T-081 exists, Preconditions);
   - (b) which raw U+001B and U+0007 the terminal transcript holds that the binary did not write (sequences that ConPTY adds when it renders);
   - (c) whether escaped text written by the binary reaches the transcript unchanged. The escaped error report of C001-TS-1321 is built by C001-T-087, so (c) uses a run whose standard error already holds escaped text in this build, for example a usage error naming a flag value that holds U+001B (escaping of C001-T-082).

   Outcome: if (a) to (c) show that the parsed-output step and the "no raw U+001B or U+0007" steps of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 can be observed on Windows, record "passed". If not, raise a defect (`sdd defect add --ref C001-TS-1321`) that names the four scenarios and the measured bytes, before C001-T-087 and C001-T-106 start. If part (a) fails (standard output is not captured apart in the `pty` capture mode, or the captured `json` record does not parse), the defect also names the standard-output steps of C001-TS-1216 and C001-TS-1224, the records of the interrupted JSON-lines run of C001-T-088, and the other runs that use the mode (C001-TS-1205, C001-TS-1208 and C001-TS-1258), and it is raised before C001-T-084 starts. Record its ID in the report. A failed probe does not block this task.

   **Recorded outcome (a2a3d48):** (a) passed and (c) passed; (b) found raw U+001B and U+0007 that ConPTY adds to every transcript, so the probe raised D-045 on C001-TS-1321. The spec revision approved at G2 (cabdf92; Q-ctrlwindows-01, 10-spec questions-log Round 42) made C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 `@unix` and added the Windows escaping check under C001-TS-1321. The plan revision for D-045 places that check in C001-T-106, C001-T-086 and C001-T-087. The outcome rule of this step is met by D-045. Part (a) passing let C001-T-084 and C001-T-085 proceed (Q-continuet084-01, Round 42).

## Verification

- `cargo test -p oxigent-cli terminal` (on Windows, includes checks (4) and (5) of step 8)
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-it --test cli_harness` (the self-test of the `pty` capture mode)

## Done when

- [ ] The module-level tests of C001-TC-085 pass on Linux, macOS and Windows
- [ ] The `pty` capture mode exists in the harness and its self-test passes on Linux, macOS and Windows
- [ ] C001-TS-1331 passes against the binary on Linux and macOS, and its test is gated with `#[cfg(unix)]` with no D-044 ignore attribute left; C001-TS-1332 passes against the binary on the three platforms (C001-DOD-012)
- [ ] On Windows (`win-gb`), check (4) and this task's part of check (5) pass: exit with status 0 and the "Plain." counter-case (C001-DOD-037, completed by C001-T-084, C001-T-086, C001-T-087, C001-T-088 and C001-T-106)
- [ ] The ConPTY probe of step 9 is recorded in the report with outcomes (a) to (c), with the defect ID if it failed
- [ ] No `unsafe` code in the cli crate (C001-CON-16)
- [ ] A failed console-mode query on a terminal handle writes the restore sequence; a failed drain does not fail the prompt
- [ ] The Git Bash mintty run is recorded
- [ ] Progress reported
