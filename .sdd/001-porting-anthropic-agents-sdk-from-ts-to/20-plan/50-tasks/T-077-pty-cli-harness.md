---
id: "C001-T-077"
title: "PTY-based CLI test harness"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-001, C001-T-011, C001-T-012, C001-T-103]
implements: [C001-REQ-1201]
satisfies_ac: []
verified_by: [C001-TS-1201]
components: [C001-COMP-015]
risk_refs: [C001-RISK-027]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-077 — PTY-based CLI test harness

## Intent

Let every CAP-12 scenario drive the real `oxigent` binary: spawn it with a temporary home, the mock
Messages API server (C001-T-012) as base URL, `OXIGENT_TEST_CONNECTOR` for network scenarios, and
either pipes or a pseudo terminal (Unix pty, Windows ConPTY), then type input, send signals and
capture standard output and standard error separately.

- **Interfaces:** C001-IF-004.
- **ADRs:** C001-ADR-009 point 6 (test build of the binary with `test-connector`), C001-ADR-010 follow-up (pseudo terminal or pseudo console on the three platforms), `C001-ADR-011` (pseudo-terminal backend and Windows console control events; written by the architect from the C001-T-103 spike and approved with the G3 re-approval of C001-T-100). This task picks no crate and no delivery mechanism itself.
- **DoD:** C001-DOD-012 (harness), C001-DOD-015 (CLI half), C001-DOD-026 (record capture).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/src/cli/harness.rs` › `CliRun` builder | Environment, working directory, stdin mode (pipe, pty, closed) |
| add | `crates/oxigent-it/src/cli/pty.rs` › pseudo terminal backend | The crate `C001-ADR-011` names, pinned by C001-T-003, checked by `cargo deny` |
| add | `crates/oxigent-it/src/cli/signals.rs` › interrupt and termination delivery | SIGINT and SIGTERM on Unix; CTRL_C_EVENT and CTRL_BREAK_EVENT on Windows by the mechanism of `C001-ADR-011` |
| add | `crates/oxigent-it/tests/cli_harness.rs` › self-tests | Echo binary and the skeleton `oxigent` binary |

## Preconditions

- C001-T-001, C001-T-011, C001-T-012 and C001-T-103 done; `C001-ADR-011` accepted.

## Step outline (no production code)

1. Build the `oxigent` binary with `test-connector` for tests only; locate it from the test crate.
2. Implement the run builder with temporary home and storage directory, and stdin as pipe, pty or closed.
3. Implement pty and ConPTY backends with read-until-prompt helpers and typed input with delays.
4. Implement signal delivery per platform.
5. Self-test on the three platforms; record any Windows limitation (mintty) for C001-T-083.

## Verification

- `cargo test -p oxigent-it --test cli_harness`

## Done when

- [ ] The harness runs on Linux, macOS and Windows with pipes and a pseudo terminal
- [ ] The pseudo-terminal dependency is the one `C001-ADR-011` names and passes `cargo deny check`
- [ ] No `unsafe` code in `oxigent-it` (C001-CON-16)
- [ ] Interrupt and termination reach the binary on the three platforms
- [ ] Progress reported
