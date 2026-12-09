---
id: "C001-T-088"
title: "CLI Ctrl+C, termination signals and return to input"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-030, C001-T-049, C001-T-081, C001-T-084]
implements: [C001-REQ-1234, C001-REQ-1239, C001-REQ-1240]
satisfies_ac: []
verified_by: [C001-TS-1280, C001-TS-1281, C001-TS-1289, C001-TS-1290, C001-TS-1291, C001-TS-1330]
components: [C001-COMP-015]
risk_refs: [C001-RISK-027, C001-RISK-028, C001-RISK-033]
estimate: M
report: { commit: de41939, completed_at: 2026-12-06, notes: "signals.rs (interrupt/termination), single-turn 130 on interrupt with result kept, 143 on termination after Client::cancel, conversation termination path; TS-1280, 1281, 1289, 1290, 1291 pass on 3 platforms, TS-1330 on Linux/macOS, win_restore_ 130/143 with Plain. on Windows, interrupted JSON-lines run validated (CI 47592962855); red: 0xC000013A kill and no result for 1280/1281/1289/1290 and the jsonl run; TS-1291 passed as built (T-084); sleeper records child PIDs as in T-049; transcript result record is turn_end; parity note RISK-028 added" }
---

# C001-T-088 — CLI Ctrl+C, termination signals and return to input

## Intent

Interrupt the running turn on Ctrl+C (process trees terminated through the SDK's interrupt), return
to input after an interrupted turn in a conversation, and exit with status 143 on a termination
signal after cancelling the session and writing the restore sequence when armed.

- **Interfaces:** C001-IF-004 "Exit codes"; C001-IF-001 §14; `60-architecture/sequences/interrupt.md`.
- **Restore sequence before exit (C001-T-083):** C001-TS-1330 is written here, in `crates/oxigent-it/tests/cli_terminal.rs`, because its rows need the `json` format (C001-T-081) and a termination at the input prompt. It is `@unix` (D-044; Q-restorewindows-01, 10-spec questions-log Round 41) and runs under `#[cfg(unix)]` on Linux and macOS only.
- **Restore sequence before exit with 130 and 143 on Windows (D-044; C001-DOD-037):** this task writes the 130 and 143 parts of check (5) of the note under C001-TS-1332 (`60-test-plan.md`, C001-TC-085). They are `#[cfg(windows)]` unit tests, beside the signal handling, with names that start with `win_restore_`. They use the setup of check (4): the console-mode query result and the terminal check of standard error injected (seams of C001-T-083), and standard error captured. After a result text holding U+001B and "[8m", the restore sequence is written once before exit with 130 (a single-turn run interrupted with Ctrl+C) and once before exit with 143 (a termination). After "Plain.", it is not written. The tests drive the exit paths that this task builds. They deliver no console control event, so they need neither ConPTY mode nor the preflight.
- **Interrupted-turn run of C001-NFR-011 (D-043):** the method of C001-NFR-011 includes an interrupted turn. Its parts are the Ctrl+C handling of this task and the JSON-lines renderer of C001-T-081, which no earlier task has together. This task adds that run to `crates/oxigent-it/tests/cli_json.rs` as the C001-T-088 extension of C001-TC-083: a one-shot run with the output-format flag JSON-lines, interrupted with Ctrl+C while the model response streams (the setup of C001-TS-1290), with every record validated against C001-IF-006. On Windows it runs in ConPTY mode, with the Ctrl+C preflight of C001-T-077. The records are read from standard output while the terminal holds standard input and standard error, so on the three platforms the run uses the `pty` capture mode of the harness, which C001-T-083 builds (its step 6) and whose Windows behaviour its probe part (a) records (critic CR-53). If part (a) failed, the record check follows the answer to its defect, not the current wording. It completes C001-DOD-026 with C001-T-081 and C001-T-084.
- **Exit status of C001-TS-1289 (D-047; Q-ts1289exit-01, 10-spec questions-log Round 43; critic CR-63):** the scenario expects 130, the status of C001-IF-004 for a single-turn run interrupted with Ctrl+C, which step 1 of this task gives. It stays here and needs no part of the exit-code mapping of C001-T-087, so no edge is added.
- **Approval route of the sleeper call (spec CR-116; plan critic CR-71):** C001-TS-1289, C001-TS-1280 and C001-TS-1291 start the binary with the permission-mode flag "bypassPermissions" and the bypass opt-in flag, so the sleeper Bash call runs without an approval prompt. Both flags come from C001-T-078 (C001-REQ-1222, C001-REQ-1223), which is in this task's closure through C001-T-079; the approval prompt of C001-T-085 is not.
- **Windows signal delivery in tests:** through the harness of C001-T-077 as C001-ADR-011 decides (C001-RISK-027).
- **Inherited "ignore Ctrl+C" on Windows (C001-ADR-011 rule 8; C001-RISK-028):** a binary started by a parent that ignores Ctrl+C never receives CTRL_C_EVENT. The binary keeps the Ctrl+C processing it inherits and does not call `SetConsoleCtrlHandler` (no safe wrapper, C001-CON-16); Ctrl+Break still terminates it. Record the gap in `docs/parity-notes.md` for C001-T-099. P-01 accepted this residual risk on C001-REQ-1239 (Q-ctrlcinherit-01, 10-spec questions-log Round 14, "Accept residual risk"): no `unsafe` code and no new crate; the case has no scenario, and the harness of C001-T-077 starts `oxigent` with Ctrl+C handling enabled (note under C001-TS-1290).
- **Size:** M, unchanged: 6 scenarios, one of them on two platforms, two Windows unit checks and one validated run.
- **DoD:** C001-DOD-012, C001-DOD-015 (CLI half, measured in C001-T-090), C001-DOD-026 (interrupted-turn run), C001-DOD-037 (130 and 143 parts of check 5).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/signals.rs` › signal handling | `tokio::signal` for Ctrl+C and SIGTERM; Windows console control events |
| add | `crates/oxigent-cli/src/signals.rs` › Windows unit tests (`#[cfg(windows)]`, names starting with `win_restore_`) | The 130 and 143 parts of check (5) of the note under C001-TS-1332, with the "Plain." counter-case |
| add | `crates/oxigent-it/tests/cli_signals.rs` › pty tests | Every scenario except C001-TS-1330; C001-TS-1289, C001-TS-1280 and C001-TS-1291 run with the permission-mode flag "bypassPermissions" and the bypass opt-in flag (spec CR-116), so the sleeper Bash call needs no approval prompt; on Windows in ConPTY mode, with the Ctrl+C preflight of C001-T-077 run before the first Ctrl+C (C001-ADR-011 rules 3 and 5); the Windows leg of the `test` job starts it from PowerShell (C001-T-077) |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests (created by C001-T-083) | C001-TS-1330 under `#[cfg(unix)]` |
| modify | `crates/oxigent-it/tests/cli_json.rs` › binary tests (created by C001-T-081) | The interrupted JSON-lines run of C001-NFR-011 in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart; on Windows ConPTY mode with the Ctrl+C preflight), every record of the captured standard output validated against C001-IF-006 |

## Preconditions

- C001-T-030, C001-T-049, C001-T-081 and C001-T-084 done.

## Step outline (no production code)

1. On Ctrl+C during a turn call `interrupt()` (C001-REQ-1239); a single-turn run then exits 130 (C001-TS-1289); when idle at the input prompt follow C001-IF-004.
2. After an interrupted turn, return to the input prompt (C001-REQ-1240).
3. On a termination signal cancel the session, write the restore sequence if armed, exit 143 (C001-REQ-1234).
4. Add C001-TS-1330 under `#[cfg(unix)]`, and the Windows unit tests of the 130 and 143 parts of check (5).
5. Add the interrupted JSON-lines run to `cli_json.rs` and validate its records (C001-NFR-011).

## Verification

- `cargo test -p oxigent-it --test cli_signals`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-cli win_restore_` (on Windows: the 130 and 143 parts of check 5)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1330 (`@unix`), which passes on Linux and macOS only (C001-DOD-012)
- [ ] On Windows (`win-gb`), the 130 and 143 parts of check (5) of the note under C001-TS-1332 pass, with their "Plain." counter-case (C001-DOD-037)
- [ ] Every record of the interrupted JSON-lines run validates against C001-IF-006 on the three platforms (C001-DOD-026)
- [ ] `docs/parity-notes.md` records the accepted inherited "ignore Ctrl+C" gap on Windows (C001-RISK-028)
- [ ] Progress reported
