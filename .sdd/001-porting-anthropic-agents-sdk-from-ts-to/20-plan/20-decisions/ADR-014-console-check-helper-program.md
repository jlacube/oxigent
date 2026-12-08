---
id: "C001-ADR-014"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-014 — The console-check helper program: a standalone package with no dependency

## Context and problem

The console checks of C001-TC-124 test the rule of C001-ADR-013: C001-TS-0570 to C001-TS-0573,
C001-TS-02100 and C001-TS-07546, under the CAP-05 convention "Console checks". They need a small
Windows console program with three roles: the console probe, the console-list reader, and the Git
Bash wrapper of C001-TS-07546.

The probe and the reader call `GetConsoleProcessList` (`kernel32`). `std` does not offer that
function, and a foreign call is `unsafe` in Rust. C001-CON-16 forbids `unsafe` in workspace crates,
and the workspace manifest sets `unsafe_code = "forbid"`. P-01 therefore chose "Safe flags + outside
helper" (Q-consoletest-01, Round 54 of the 10-spec questions log): the program lies outside the
workspace crates, and C001-CON-16 stays unchanged. Outside the workspace crates, constitution
Principle 2 still applies: `unsafe` code needs an ADR that justifies it.

Two points remain open. The convention leaves to 20-plan where the program lives and how it is
built. `60-test-plan.md` already fixes the Windows-only CI build step (§7 `test`) and the rule that
a check fails, never skips, without the program (§5), and it leaves open whether `fmt` and `clippy`
cover the program.

Forces:

- **Supply chain.** `cargo deny` runs on the root workspace only (C001-NFR-005, Principle 7). A
  package with its own lock file is outside that run, as `scripts/ci/signature-sheets` is today.
- **Builds.** `--locked` builds; the CI legs of C001-NFR-015.
- **Timing.** The probe must start fast enough for the 1 500 ms rows of C001-TS-07546 under CPU
  load.

The C001-T-146 draft assumed the `windows` 0.62.2 crate.

## Considered options

Analysis: [OA-015](OA-015-console-check-helper-program.md) (C001-OA-015), five candidates.
Presented:

1. **A standalone package with no dependency** (4.85): `GetConsoleProcessList` is declared once by
   hand. The lock file lists only the package itself, and the program builds offline.
2. **A standalone package on `windows-sys` 0.61.2** (4.50): generated bindings at a version already
   in the workspace lock. The package needs a second `cargo deny` run on its own lock file.

Rejected in C001-OA-015:

- the `windows` 0.62.2 crate (the C001-T-146 draft): more than ten crates, procedural macros among
  them, for one function;
- a PowerShell script: Git Bash cannot start it as the probe, it cannot serve as `bash.exe`, and it
  starts slowly;
- a C program built with `cl.exe`: a second toolchain and language.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-12-07
- **Decider:** P-01, at G3 with the plan revision for D-057 (approved 2026-12-07, commit 3fe6dab). Q-consoletest-01 already chose a helper
  outside the workspace that holds the console calls. The chosen option adds no dependency, no
  exception to a constraint and no third-party code outside `cargo deny`, so it needs no separate
  question. Choosing B or the `windows` crate instead would add a dependency in a lock file that the
  root `cargo deny` run does not see; that would be a P-01 decision.

Chosen: **A, a standalone package with no dependency.** It puts no third-party code anywhere, so
`cargo deny` coverage is complete by construction. It builds offline with `--locked`. Its one
foreign declaration is short to review, and the must-fail step of C001-T-146 checks it at run time.
The margin to B is 0.35. If the second `cargo deny` run counted as full coverage for B, the margin
would be 0.05. The tie-breakers would then decide for A: no registry access inside a nested test
build, and no second lock file to keep on the workspace's versions.

Rules fixed by this decision:

1. **Placement.** The package lives in `tools/console-check/`.
   - Like `scripts/ci/signature-sheets`, it has an empty `[workspace]` table of its own and a
     committed `Cargo.lock`, which lists only the package.
   - It sets `publish = false`, the licence `MIT OR Apache-2.0`, and the edition and
     `rust-version` of the workspace.
   - It is not in the root `members`. Its own `[workspace]` table makes it a workspace root of its
     own, so the root manifest needs no `exclude` entry (the precedent has none). The `exclude`
     change in the C001-T-146 Targets can be dropped.
2. **No dependency.** `[dependencies]`, `[build-dependencies]` and `[dev-dependencies]` stay empty.
   Adding a dependency supersedes this ADR and needs a P-01 decision.
3. **One `unsafe` surface.**
   - **The declaration.** `GetConsoleProcessList` is declared once, in an `unsafe extern "system"`
     block with `#[link(name = "kernel32")]`. Its signature follows the Win32 documentation
     (`DWORD GetConsoleProcessList(LPDWORD, DWORD)`): `fn(*mut u32, u32) -> u32`.
   - **The function around it.** One function wraps the call. It returns the process IDs attached to
     the caller's console, or "no console" when the call returns 0. It retries with a larger buffer
     when the return value exceeds the buffer's length.
   - **Lints.** The package manifest sets `[lints.rust] unsafe_code = "deny"`. Only that function's
     module carries `#[allow(unsafe_code)]`, with a `SAFETY` comment.
   - **No other console function.** The program calls no function that changes a console:
     `AllocConsole`, `FreeConsole`, `AttachConsole` or `SetConsoleCtrlHandler`. The rest uses `std`
     only.
4. **Three roles in one executable** (`console-check.exe`):
   - the probe, when the only argument is a number of milliseconds (`$OXI_PROBE <ms>`, CAP-05
     convention);
   - the reader, under a fixed argument that C001-T-146 names;
   - the Git Bash wrapper of C001-TS-07546, when the executable's file name is `bash.exe` (the test
     copies it under that name). This role uses `std` only.

   The Windows code is under `#[cfg(windows)]`. On other systems, `main` prints that the program
   is Windows-only and exits with status 2, so formatting and lint runs on Linux succeed.
5. **Build.** The build command is `cargo build --locked --release --manifest-path
   tools/console-check/Cargo.toml --target-dir target/console-check`.
   - **Paths.** Both paths are relative, and cargo resolves them against the working directory of
     the command. Both resolve from the repository root. The executable is
     `target/console-check/release/console-check.exe` under that root.
   - **In CI.** The Windows-only step of `test` (`60-test-plan.md` §7) runs the command from the
     repository root, the step's default working directory, before the Windows test step. A build
     failure fails that step before any test runs.
   - **In the test support.** `crates/oxigent-it/src/console.rs` derives the repository root as
     `CARGO_MANIFEST_DIR/../..` (the package lies in `crates/oxigent-it`). It runs the same command
     with that root as its working directory: once per test process, in the parent role only, with
     the cargo of the test run. It then uses the executable under that root.
     - Cargo runs the tests of `oxigent-it` from `crates/oxigent-it`. From there, the command would
       find no manifest, or would build into a second target directory. The CLI harness derives its
       root the same way (`crates/oxigent-it/src/cli/harness.rs` › `build_oxigent`).
     - The CI step and the test support therefore build into one target directory,
       `target/console-check` under the root. After the CI step, the build of the test support does
       nothing. A local run builds the program itself.
     - The separate target directory keeps the nested build off the outer build's lock, as
       `trybuild` does for C001-TC-001.
     - A failed build or a missing executable fails the test (`60-test-plan.md` §5).
   - **Other systems.** Linux and macOS never build the program.
6. **CI coverage** of a package outside the workspace. The exact command-line spelling is to
   confirm in C001-T-146. Each command runs from the repository root, the job's default working
   directory, so its `--manifest-path` resolves as in rule 5.
   - **`deny` job:** a second `cargo deny check licenses bans advisories sources` run on
     `tools/console-check/Cargo.toml`, with the root `deny.toml`. With no dependency, it checks the
     program's own licence. It also makes any later dependency fail or show in the run.
   - **`fmt` job:** `cargo fmt --check --manifest-path tools/console-check/Cargo.toml`.
   - **`clippy` job:** `cargo clippy --locked --manifest-path tools/console-check/Cargo.toml
     --target x86_64-pc-windows-msvc -- -D warnings`, with that target added to the job's
     toolchain. A check build needs no Windows linker. If it does not run on Linux, the clippy run
     moves into the Windows build step of `test`, with the `clippy` component added there.
   - **The every-target check** of the Windows test step does not list the program, because
     `cargo test --workspace` does not see it (`60-test-plan.md` §7).

## Consequences

- **Good:**
  - No third-party code enters the repository for the console checks, and `cargo deny` coverage
    stays complete.
  - C001-CON-16 and the workspace's `unsafe_code = "forbid"` are untouched. The one `unsafe`
    declaration lies outside the workspace crates, as Q-consoletest-01 decided.
  - The program builds with nothing to download, in CI and on a developer machine. The CI step and
    the test support run the same command from the repository root, into one target directory, so
    they cannot drift apart.
  - One executable serves all three roles, and one build covers all six scenarios.
- **Bad:**
  - The foreign declaration is written by hand. A wrong signature would not fail the build; it
    would fail the must-fail step of C001-T-146, which checks that the probe lists the runtime test
    process.
  - The repository holds a second lock file and a second small package. Format, lint and licence
    checks cover them only through the extra CI commands of rule 6.
  - A first local run of the console checks spends a few seconds on the nested build.
- **Observation outside this decision** (for the conductor): `cargo deny` does not check the lock
  file of `scripts/ci/signature-sheets` (`syn`, `serde_json` and their dependencies) today. The
  second-run pattern of rule 6 could cover it as well.
- **Components:** no production component depends on the program. It serves the checks of
  C001-COMP-016's console rule (C001-ADR-013) and of the starts of C001-COMP-012, C001-COMP-010 and
  the session query for C001-COMP-005.
- **Constraints:**
  - C001-CON-16 (unchanged; met for every workspace crate).
  - Constitution Principle 2 (`.sdd/_constitution/constitution.md`, 'No `unsafe` code without an
    ADR that justifies it'): this ADR justifies the one `unsafe` declaration of rule 3.
- **Requirements and scenarios:** C001-AC-0532.1, C001-AC-0242.1, C001-AC-0775.1; C001-TS-0570 to
  C001-TS-0573, C001-TS-02100, C001-TS-07546 (C001-TC-124).
- **Tasks:** C001-T-146.
  - Its Targets take `tools/console-check/` with rules 1 to 4, the CI steps of rules 5 and 6, and
    the `docs/dependencies.md` line "console-check helper program, no dependency".
  - Its `windows` 0.62.2 assumption and the root `exclude` change are replaced by this ADR.
- **Related decision:** C001-ADR-013 (the mechanism these checks verify).
