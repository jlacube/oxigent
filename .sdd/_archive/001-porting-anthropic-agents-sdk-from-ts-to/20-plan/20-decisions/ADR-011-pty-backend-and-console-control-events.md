---
id: "C001-ADR-011"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-011 — Pseudo-terminal backend and Windows console control events for the CLI test harness

## Context and problem

Every CAP-12 scenario drives the real `oxigent` binary through the harness of C001-T-077, either
with pipes or with a pseudo terminal: a Unix pty, or ConPTY on Windows. The harness must type
input and read output through the terminal. It must also deliver the two events of the CAP-12
acceptance conventions:

- the **interrupt**: SIGINT on Linux and macOS, CTRL_C_EVENT on Windows (C001-REQ-1239,
  C001-REQ-1240);
- the **termination**: SIGTERM on Linux and macOS, CTRL_BREAK_EVENT on Windows (C001-REQ-1234).

The typed-ahead tests of C001-REQ-1244 and the CLI half of C001-NFR-002 (C001-T-090) depend on
the same harness. It lives in `oxigent-it`, a workspace crate, so C001-CON-16 forbids `unsafe`
code in it. No ADR named the crate or the delivery mechanisms, and C001-RISK-027 records the
danger: on Windows, no safe API was known that sends a console control event to a child process.
`10-strategy.md` §5 fixed the candidates and an ordered outcome rule for each question (rows
"Pseudo-terminal backend", "Windows CTRL_C_EVENT delivery" and "Windows CTRL_BREAK_EVENT delivery
without `unsafe` in the workspace"). C001-T-003 checked the candidates' crate facts, and the
C001-T-103 spike tried them on the three CI runners.

## Considered options

No weighted options analysis was written. The plan fixed the candidates and a pass/fail rule
taken in order: A, then B, then C, and a stop for P-01 if none works on Windows without `unsafe`
in the workspace. The spike result therefore decides. Evidence: `docs/dependencies.md`, sections
"Pseudo-terminal candidates" (C001-T-003) and "Pseudo-terminal backend (for C001-ADR-011) —
C001-T-103 spike" (spike in `spikes/pty/` with `unsafe_code = "forbid"`, commits bdc257a and
273b26c, CI run 46261133939 on `ubuntu-latest`, `macos-latest` and `windows-latest`).

| Check | A. `portable-pty` 0.9.0 | B. `nix::pty::openpty` (Unix) and `conpty` 0.7.0 (Windows) | C. `expectrl` 0.9.0 |
|---|---|---|---|
| Licence and RustSec (`cargo deny`) | pass | pass | **fail**: RUSTSEC-2026-0441 (`pin-utils` unmaintained, through `nix` 0.26.4), no safe upgrade |
| No `unsafe` in the caller | pass: the crate makes the pty the child's controlling terminal itself | `openpty` and `conpty` are safe; on Unix the controlling terminal needs `unsafe` `pre_exec` | not run |
| Spawn, type a line, read it back | pass on Linux, macOS and Windows | pass on the three platforms | not run |
| Interrupt by byte `0x03` | pass: SIGINT on Linux and macOS, CTRL_C_EVENT on Windows | **fail** on Linux and macOS (no controlling terminal); pass on Windows | not run |
| Termination | pass: SIGTERM by `kill`; CTRL_BREAK_EVENT by the win32-input-mode Ctrl+Break sequence | pass | not run |

Two further approaches were kept as last resorts by the §5 rows and are not needed:

- **D. Pipes only, with the Windows control-event scenarios run by hand** and their result
  recorded. It loses the automated pty scenarios, the C001-REQ-1244 typed-ahead tests among them.
- **E. A test-only helper outside the workspace** with one reviewed `unsafe`
  `GenerateConsoleCtrlEvent` call. It needs a P-01 decision on C001-CON-16.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-29
- **Decider:** P-01, through the three `10-strategy.md` §5 rows named above, approved with the plan
  at G3. Candidate A and the first mechanism of each row passed in C001-T-103, so no fallback and
  no stop applies. This ADR records the outcome for the G3 re-approval of C001-T-100.

Chosen: **A, `portable-pty` 0.9.0, on Linux, macOS and Windows**, with these delivery mechanisms:

| Event | Linux and macOS | Windows (ConPTY) |
|---|---|---|
| Interrupt | pty mode: byte `0x03` on the pty input; the line discipline sends SIGINT to the foreground process group, as for a user's Ctrl+C. Pipe mode: `nix::sys::signal::kill(pid, SIGINT)` | byte `0x03` on the ConPTY input raises CTRL_C_EVENT. Verified alternative: the win32-input-mode Ctrl+C sequence `ESC[67;46;3;1;8;1_` |
| Termination | `nix::sys::signal::kill(pid, SIGTERM)`, in both modes | the win32-input-mode Ctrl+Break sequence `ESC[3;70;0;1;8;1_` on the ConPTY input raises CTRL_BREAK_EVENT |

A is the only candidate that passed every check on the three platforms through one safe API. It
gives real terminal behaviour on Unix, because the pty is the child's controlling terminal.

Rules fixed by this decision:

1. **Placement.** `portable-pty` is a dependency of the test crate `oxigent-it` only; no other
   crate adds it.
   - **Section.** The harness is library code of `oxigent-it` (`crates/oxigent-it/src/cli/`, with
     `pty.rs`, C001-T-077), not a test target. `portable-pty` is therefore a normal dependency in
     the `[dependencies]` section of `crates/oxigent-it/Cargo.toml`, taken from the workspace
     (`portable-pty.workspace = true`). It is not a dev-dependency.
   - **Pin.** The version is pinned in `[workspace.dependencies]` of the root `Cargo.toml`
     (rule 7). C001-T-077 adds the pin together with the `deny.toml` skip for `nix` 0.28 (rule 6).
   - **No shipped crate pulls it.** `oxigent-it` has `publish = false` in its manifest, and no
     workspace crate depends on `oxigent-it`. No published crate and no build of the `oxigent`
     binary therefore pulls `portable-pty`.
   - **Signals.** Unix signals go through the workspace `nix` 0.32 (feature `signal`,
     `crates/oxigent-it/src/cli/signals.rs`). It is a normal dependency of `oxigent-it` as well,
     for Unix targets only. The harness never uses the `nix` 0.28 that `portable-pty` pulls in.
2. **Safe API only.** The harness uses `native_pty_system().openpty`, `spawn_command`,
   `take_writer`, `try_clone_reader`, `resize` and `Child::{try_wait, wait, process_id, kill}`. It
   does not use `Child::as_raw_handle`, whose handle is usable only through `unsafe`. C001-CON-16
   holds for `oxigent-it`.
3. **Windows events need ConPTY.** No candidate offers a safe API that sends a console control
   event to a child. A Windows run with piped standard streams therefore cannot receive an
   interrupt or a termination, so every Windows test that sends either runs in ConPTY mode: the
   CAP-12 scenarios, and the CLI Ctrl+C and CLI termination-signal variants of the C001-NFR-002
   latency test (C001-T-090).
4. **ConPTY start-up.** `portable-pty` creates the pseudo console with
   `PSEUDOCONSOLE_INHERIT_CURSOR`. The harness answers the cursor-position query `ESC[6n` (for
   example with `ESC[1;1R`), otherwise the child's output stalls. The system ConPTY is used: no
   `conpty.dll` is placed next to the test executables, which `portable-pty` would load first.
5. **Inherited "ignore Ctrl+C" on Windows.** A process started by a parent that ignores Ctrl+C
   inherits that flag. With the spike driver started from Git Bash, neither `0x03` nor the Ctrl+C
   key sequence raised CTRL_C_EVENT in the child, while Ctrl+Break still did. Neither crate
   creates a new process group, so the flag comes from the ancestors.
   - **Every Windows CI step that delivers Ctrl+C starts `cargo test` from PowerShell.** This holds
     for any job, not only `test`. On the Windows leg, the step sets `shell: pwsh` itself, as the
     spike workflow `spike-pty.yml` did with Windows-only steps (`if: runner.os == 'Windows'`). It
     does not rely on a job default or on the runner's default shell, and it never runs under
     `shell: bash`, which is Git Bash on `windows-latest`. Today two jobs have such a step:

     | Job (Windows leg) | Step | Test targets that deliver Ctrl+C | Tasks |
     |---|---|---|---|
     | `test` | `cargo test --workspace --all-targets` | the `oxigent-it` CLI targets: the `cli_harness` self-test, `cli_signals` and any other CAP-12 target that sends Ctrl+C | C001-T-077 (pins the shell when it adds the harness), C001-T-088 |
     | `nfr` | `nfr002_latency` (C001-TC-092) | `nfr002_latency`, CLI Ctrl+C variant | C001-T-090 |

   - **Only the shell that starts `cargo test` on Windows changes.**
     - The Linux and macOS legs of both jobs keep `bash`, the shell from which the spike passed
       there.
     - In the `nfr` job, `shell: bash` stays the job default. `nfr008_kill` keeps it, because it
       delivers no Ctrl+C.
     - Git Bash stays installed on the Windows runner, so the Bash tool of the latency test still
       finds it.
   - **Other launchers.** If the test command runs through another launcher, for example the
     Python script `scripts/ci/run_filtered_tests.py` of `test-windows-no-gitbash`, the step is
     compliant only when the preflight below passes behind that launcher. The spike started its
     drivers directly from the step shell, so `cargo test` as an intermediate parent was not part
     of it either. The preflight confirms the whole chain.
   - **New jobs and steps.** A Windows job or step added later that delivers Ctrl+C follows the
     same rule.
   - **Self-test and preflight.** The harness self-test checks Ctrl+C delivery to its echo probe.
     The harness also exposes that check as a preflight. Any Windows test target outside
     `cli_harness` that delivers Ctrl+C runs the preflight before its first Ctrl+C; C001-T-090 runs
     it before the CLI Ctrl+C variant. When delivery fails, the failure message names the inherited
     flag as the likely cause. A misconfigured runner or step shell is then not mistaken for a
     defect of the binary or for a C001-NFR-002 latency breach.
6. **Duplicate `nix` major.** `portable-pty` 0.9.0 requires `nix ^0.28` on Unix; the workspace and
   `process-wrap` use 0.32 (C001-ADR-003). No `portable-pty` release uses 0.32, so the versions
   cannot be aligned.
   - Under the duplicate-version row of `10-strategy.md` §5, `deny.toml` `[bans]` gets a `skip`
     entry for `nix` 0.28. Its reason names `portable-pty`, `oxigent-it` and this ADR. C001-T-077
     adds it together with the crate.
   - C001-T-077 checks with `cargo tree -i nix@0.28.0 --target all` that only `oxigent-it`
     depends on that version. The direct `nix` dependency stays on the major of `process-wrap`
     (C001-ADR-003).
7. **Pin and checks.** `portable-pty` 0.9.0, as C001-T-003 recorded it: MIT, permissive subtree,
   `cargo deny check advisories licenses` clean. It declares no `rust-version` and passes because
   it builds on the MSRV toolchain (P-01 decision 2 of `docs/dependencies.md`, checked by the
   `msrv` CI job).
8. **The `oxigent` binary keeps the Ctrl+C processing it inherits** (C001-T-088 defers this
   choice to this ADR).
   - The inherited flag of rule 5 also applies to the binary when a user starts it from a parent
     that ignores Ctrl+C, as the spike saw with Git Bash. Ctrl+C then raises no CTRL_C_EVENT in the
     binary, so C001-REQ-1239 is not met in that setting, while Ctrl+Break (C001-REQ-1234) still
     works.
   - Restoring normal Ctrl+C processing needs `SetConsoleCtrlHandler(NULL, FALSE)`. No crate in
     the pinned set wraps it in a safe API, so under C001-CON-16 the binary does not call it.
   - The gap goes into the parity notes (C001-T-088, C001-T-099).
   - **Accepted residual risk.** P-01 accepted the gap as a residual risk of the Must requirement
     C001-REQ-1239: Q-ctrlcinherit-01, Round 14 of the
     [10-spec questions log](../../10-spec/questions-log.md), answer (verbatim) "Accept residual
     risk (Recommended)". No `unsafe` call and no new crate are added; Ctrl+Break still ends the
     run (C001-REQ-1234). The risk is C001-RISK-028, and architecture §6.1 records it
     ([architecture.md](../../10-spec/60-architecture/architecture.md)). The rejected options
     were a C001-CON-16 exception for one call and a search for a safe crate.

## Consequences

- **Good:**
  - One safe API covers the three platforms. The Unix tests exercise the path a user's Ctrl+C
    takes, and every event of the CAP-12 conventions reaches the binary without `unsafe` code in
    the workspace. No P-01 stop was needed.
  - The trigger of C001-RISK-027 did not occur: C001-T-077 may start once this ADR is accepted
    and its other dependencies are done.
- **Bad:**
  - A second `nix` major (0.28) enters the graph, for the test crate only (rule 6).
  - `winapi` 0.3 stays in the graph. It is already there through `crossterm_winapi`
    (C001-ADR-010); the weekly audit job watches it.
  - The release dates and maintenance activity of `portable-pty` were not checked (C001-T-003).
  - Windows termination relies on ConPTY honouring the win32-input-mode encoding, which is
    console-host behaviour rather than a documented API. A Windows update could change it; the
    harness self-test would then fail and the §5 CTRL_BREAK_EVENT row applies again.
  - Windows Ctrl+C tests depend on how the test process was started. Every Windows CI step that
    delivers Ctrl+C therefore pins `shell: pwsh` and is guarded by the preflight (rule 5). Windows
    runs with pipes get no control events (rule 3).
  - Users who start the binary on Windows from a parent that ignores Ctrl+C cannot interrupt a
    turn with Ctrl+C (rule 8; residual risk accepted by P-01, Q-ctrlcinherit-01).
- **Components:** C001-COMP-015. Its CAP-12 scenarios and the CLI half of C001-NFR-002 run through
  the harness. No production component depends on `portable-pty`.
- **Requirements and scenarios served:** C001-REQ-1201 (C001-TS-1201), C001-REQ-1234,
  C001-REQ-1239 and C001-REQ-1240 (C001-TS-1280, C001-TS-1281, C001-TS-1289, C001-TS-1290,
  C001-TS-1291), C001-REQ-1244, and C001-NFR-002 (CLI half, C001-T-090).
- **Constraints:** C001-CON-16 (met for `oxigent-it`; for the binary, rule 8).
- **Risks:** C001-RISK-027 (mitigated; its residual part is rule 5 and the dependence on
  win32-input-mode); C001-RISK-028 (the inherited "ignore Ctrl+C" flag of rules 5 and 8; for the
  binary, a residual risk accepted by P-01 under Q-ctrlcinherit-01).
- **Tasks:** C001-T-077 (harness, preflight, and the `shell: pwsh` pin on the Windows leg of the
  `test` job, rule 5), C001-T-088 (signal scenarios and rule 8), C001-T-090 (latency test, and the
  `shell: pwsh` step on the Windows leg of the `nfr` job, rules 3 and 5). C001-T-103 Targets plan
  the deletion of the spike workspace `spikes/pty/` once this ADR exists.

## Revision notes

- **2026-11-29, plan critic CR-13, before the G3 re-approval.**
  - Rule 5 now covers every Windows CI step that delivers Ctrl+C, the `nfr` job included, instead
    of the `test` job alone. It adds the explicit `shell: pwsh` pin and the preflight.
  - Rule 3 now names the CLI variants of C001-T-090.
  - The choice of `portable-pty` and the delivery mechanisms are unchanged.
- **2026-11-29, planner report, before the G3 re-approval.**
  - Rule 1 now states the dependency kind. The harness lives in `crates/oxigent-it/src/cli/`, so
    `portable-pty` is a normal dependency of `oxigent-it`, not a dev-dependency. The pin sits in
    the workspace manifest (C001-T-077).
  - Rule 1 also records why no shipped crate pulls `portable-pty`: `oxigent-it` has
    `publish = false`, and no published crate depends on it.
  - The choice of `portable-pty` and the delivery mechanisms are unchanged.
