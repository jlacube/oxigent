---
id: "C001-T-077"
title: "PTY-based CLI test harness"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-001, C001-T-011, C001-T-012, C001-T-103]
implements: [C001-REQ-1201]
satisfies_ac: []
verified_by: [C001-TS-1201]
components: [C001-COMP-015]
risk_refs: [C001-RISK-027, C001-RISK-028]
estimate: M
report: { commit: 9deb4c6, completed_at: 2026-12-05, notes: "Harness in oxigent-it src/cli (CliRun, CliProcess, pty.rs on portable-pty =0.9.0 safe API, signals.rs, ctrl_c_preflight naming the inherited flag); cli-probe echo binary; oxigent built with test-connector into target/cli-test; cli_harness 11 self-tests pass on Linux, macOS, Windows (CI 47501773361, Windows step under pwsh 7.6); red before the module: E0432 unresolved oxigent_it::cli; locally from Git Bash the preflight fails naming the flag as ADR-011 rule 5 predicts; TS-1201 here is the harness half (binary runs without a terminal, exit captured), request assertions in T-079; nix 0.28 deny skip, cargo tree shows portable-pty->oxigent-it only; CI fix 9deb4c6: probe path from CARGO_BIN_EXE (build-dir layout)" }
---

# C001-T-077 — PTY-based CLI test harness

## Intent

Let every CAP-12 scenario drive the real `oxigent` binary: spawn it with a temporary home, the mock
Messages API server (C001-T-012) as base URL, `OXIGENT_TEST_CONNECTOR` for network scenarios, and
either pipes or a pseudo terminal (Unix pty, Windows ConPTY), then type input, send signals and
capture standard output and standard error separately.

- **Interfaces:** C001-IF-004.
- **ADRs:** C001-ADR-009 point 6 (test build of the binary with `test-connector`), C001-ADR-010 follow-up (pseudo terminal or pseudo console on the three platforms), C001-ADR-011 (pseudo-terminal backend and Windows console control events; written by the architect from the C001-T-103 spike under C001-T-100 and accepted with its G3 re-approval). This task starts only with C001-ADR-011 accepted and picks no crate and no delivery mechanism itself.
- **C001-ADR-011 rules (from the C001-T-103 spike, `docs/dependencies.md` "Pseudo-terminal backend"):** `portable-pty` 0.9.0 on Linux, macOS and Windows (system ConPTY, no `conpty.dll` next to the test executables); interrupt by byte `0x03` on the input (SIGINT on Unix, CTRL_C_EVENT on Windows), termination by `kill` with SIGTERM on Unix and by the win32-input-mode Ctrl+Break sequence on Windows; the harness answers the ConPTY cursor query `ESC[6n` (rule 4). Every Windows test that sends an interrupt or a termination runs in ConPTY mode (rule 3). Windows Ctrl+C tests run from a parent that does not ignore Ctrl+C: every Windows CI step that delivers Ctrl+C starts `cargo test` from PowerShell with an explicit `shell: pwsh`, here the Windows leg of the `test` job; the self-test and a preflight that other Windows Ctrl+C targets run first name the inherited flag when delivery fails (rule 5, C001-RISK-028). `nix` 0.28 of `portable-pty` gets a `deny.toml` skip entry (rule 6).
- **Pin (C001-ADR-011 rule 7; plan critic CR-18):** C001-T-003 recorded `portable-pty` as a candidate, not pinned (`docs/dependencies.md`), so this task adds the pin: `portable-pty` 0.9.0 in the workspace dependencies, used by `oxigent-it` only. The manifest section follows rule 1: the harness code lives in `crates/oxigent-it/src/cli/`, so the entry is a dependency of the unpublished `oxigent-it`, which no published crate and no build of the `oxigent` binary depends on (the spike record calls this "dev-dependency of `oxigent-it` only"; the architect states the section in rule 1). Its `nix` 0.28 gets the `deny.toml` `[bans] skip` entry, and `cargo tree -i nix@0.28.0 --target all` proves that only `oxigent-it` depends on it.
- **DoD:** C001-DOD-012 (harness), C001-DOD-015 (CLI half), C001-DOD-026 (record capture).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/src/cli/harness.rs` › `CliRun` builder | Environment, working directory, stdin mode (pipe, pty, closed) |
| add | `crates/oxigent-it/src/cli/pty.rs` › pseudo terminal backend | `portable-pty` 0.9.0 as C001-ADR-011 names it, safe API of rule 2 only, cursor-query answer of rule 4; pinned by this task, checked by `cargo deny` |
| modify | `Cargo.toml` › `[workspace.dependencies]` | `portable-pty` pinned to 0.9.0 (C001-ADR-011 rule 7) |
| modify | `crates/oxigent-it/Cargo.toml` › dependencies | `portable-pty` from the workspace, in the section C001-ADR-011 rule 1 states; no other crate adds it |
| add | `crates/oxigent-it/src/cli/signals.rs` › interrupt and termination delivery, Ctrl+C preflight | SIGINT and SIGTERM on Unix through the workspace `nix` 0.32; CTRL_C_EVENT and CTRL_BREAK_EVENT on Windows in ConPTY mode by the mechanism of C001-ADR-011; a preflight function that checks Ctrl+C delivery to the echo probe and whose failure message names the inherited "ignore Ctrl+C" flag (rule 5) |
| add | `crates/oxigent-it/tests/cli_harness.rs` › self-tests | Echo binary and the skeleton `oxigent` binary; the Ctrl+C delivery check through the preflight of `signals.rs`, whose failure names the inherited flag |
| modify | `deny.toml` › `[bans] skip` | Entry for `nix` 0.28 naming `portable-pty`, `oxigent-it` and C001-ADR-011 (rule 6) |
| modify | `.github/workflows/ci.yml` › job `test` | Windows leg of `cargo test --workspace --all-targets` as a Windows-only step (`if: runner.os == 'Windows'`) with explicit `shell: pwsh`; the bash step stays for Linux and macOS (C001-ADR-011 rule 5) |

## Preconditions

- C001-T-001, C001-T-011, C001-T-012 and C001-T-103 done; C001-ADR-011 accepted.

## Step outline (no production code)

1. Build the `oxigent` binary with `test-connector` for tests only; locate it from the test crate.
2. Implement the run builder with temporary home and storage directory, and stdin as pipe, pty or closed.
3. Pin `portable-pty` 0.9.0 in the workspace manifest, add it to `oxigent-it`, add the `deny.toml` skip for `nix` 0.28, and check the graph with `cargo tree`.
4. Implement pty and ConPTY backends with read-until-prompt helpers, the cursor-query answer and typed input with delays.
5. Implement signal delivery per platform; on Windows only in ConPTY mode (rule 3). Expose the Ctrl+C delivery check as a preflight that every Windows test target outside `cli_harness` that delivers Ctrl+C calls before its first Ctrl+C (C001-T-088, C001-T-090).
6. Split the `test` job step that runs `cargo test --workspace --all-targets`: a Windows-only step with `shell: pwsh` and the existing bash step for Linux and macOS.
7. Self-test on the three platforms; record any Windows limitation (mintty) for C001-T-083.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo tree -i nix@0.28.0 --target all` lists only `oxigent-it` through `portable-pty`
- `cargo deny check licenses bans advisories sources`
- The Windows leg of the `test` job log shows the step running under `pwsh`

## Done when

- [ ] The harness runs on Linux, macOS and Windows with pipes and a pseudo terminal
- [ ] `portable-pty` is pinned to 0.9.0 in the workspace manifest, used by `oxigent-it` only, and passes `cargo deny check`; the `nix` 0.28 skip entry names its reason
- [ ] No `unsafe` code in `oxigent-it` (C001-CON-16)
- [ ] Interrupt and termination reach the binary on the three platforms, Windows in ConPTY mode
- [ ] The Windows leg of the `test` job starts `cargo test` from PowerShell (`shell: pwsh`), and the self-test passes there; a failing delivery names the inherited flag
- [ ] Progress reported
