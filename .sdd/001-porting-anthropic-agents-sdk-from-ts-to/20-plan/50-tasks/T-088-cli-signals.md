---
id: "C001-T-088"
title: "CLI Ctrl+C, termination signals and return to input"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-030, C001-T-049, C001-T-081, C001-T-084]
implements: [C001-REQ-1234, C001-REQ-1239, C001-REQ-1240]
satisfies_ac: []
verified_by: [C001-TS-1280, C001-TS-1281, C001-TS-1289, C001-TS-1290, C001-TS-1291, C001-TS-1330]
components: [C001-COMP-015]
risk_refs: [C001-RISK-027, C001-RISK-028]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-088 — CLI Ctrl+C, termination signals and return to input

## Intent

Interrupt the running turn on Ctrl+C (process trees terminated through the SDK's interrupt), return
to input after an interrupted turn in a conversation, and exit with status 143 on a termination
signal after cancelling the session and writing the restore sequence when armed.

- **Interfaces:** C001-IF-004 "Exit codes"; C001-IF-001 §14; `60-architecture/sequences/interrupt.md`.
- **Restore sequence before exit (C001-T-083):** C001-TS-1330 is written here, in `crates/oxigent-it/tests/cli_terminal.rs`, because its rows need the `json` format (C001-T-081) and a termination at the input prompt.
- **Windows signal delivery in tests:** through the harness of C001-T-077 as C001-ADR-011 decides (C001-RISK-027).
- **Inherited "ignore Ctrl+C" on Windows (C001-ADR-011 rule 8; C001-RISK-028):** a binary started by a parent that ignores Ctrl+C never receives CTRL_C_EVENT. The binary keeps the Ctrl+C processing it inherits and does not call `SetConsoleCtrlHandler` (no safe wrapper, C001-CON-16); Ctrl+Break still terminates it. Record the gap in `docs/parity-notes.md` for C001-T-099. P-01 accepted this residual risk on C001-REQ-1239 (Q-ctrlcinherit-01, 10-spec questions-log Round 14, "Accept residual risk"): no `unsafe` code and no new crate; the case has no scenario, and the harness of C001-T-077 starts `oxigent` with Ctrl+C handling enabled (note under C001-TS-1290).
- **DoD:** C001-DOD-012, C001-DOD-015 (CLI half, measured in C001-T-090).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/signals.rs` › signal handling | `tokio::signal` for Ctrl+C and SIGTERM; Windows console control events |
| add | `crates/oxigent-it/tests/cli_signals.rs` › pty tests | Every scenario; on Windows in ConPTY mode, with the Ctrl+C preflight of C001-T-077 run before the first Ctrl+C (C001-ADR-011 rules 3 and 5); the Windows leg of the `test` job starts it from PowerShell (C001-T-077) |

## Preconditions

- C001-T-030, C001-T-049, C001-T-081 and C001-T-084 done.

## Step outline (no production code)

1. On Ctrl+C during a turn call `interrupt()` (C001-REQ-1239); when idle at the input prompt follow C001-IF-004.
2. After an interrupted turn, return to the input prompt (C001-REQ-1240).
3. On a termination signal cancel the session, write the restore sequence if armed, exit 143 (C001-REQ-1234).
4. Add C001-TS-1330.

## Verification

- `cargo test -p oxigent-it --test cli_signals`
- `cargo test -p oxigent-it --test cli_terminal`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] `docs/parity-notes.md` records the accepted inherited "ignore Ctrl+C" gap on Windows (C001-RISK-028)
- [ ] Progress reported
