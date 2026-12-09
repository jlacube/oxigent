---
id: "C001-OA-015"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-015 — Where the console-check helper program lives and how it is built

## Problem

The console checks of the CAP-05 test conventions ("Console checks"; C001-TC-124) need one small
Windows console program with these roles:

- the **console probe**: started as `$OXI_PROBE <ms>`, it prints its process ID and the IDs on its
  console;
- the **console-list reader**: it prints the IDs on the runtime's console;
- the **Git Bash wrapper** of C001-TS-07546: copied as `bash.exe`, it starts the probe and the real
  Git Bash.

P-01 chose "Safe flags + outside helper" (Q-consoletest-01, Round 54 of the 10-spec questions log):
the program lies outside the workspace crates, so C001-CON-16 stays unchanged. The convention leaves
two points to 20-plan: where the program lives and how it is built.

The probe and the reader need one Win32 function that `std` does not offer:
`GetConsoleProcessList` (`kernel32`), a foreign call that is `unsafe` in Rust. The wrapper role
needs `std` only.

**Already fixed by the test plan** (`60-test-plan.md` §2 row `console-check`, §5 and §7 `test`):

- a Windows-only step "Build the console-check helper program" in the `test` job, before the
  Windows test step, runs `cargo build --locked --release` on the program's own manifest and lock
  file, into a target directory of its own;
- a test of C001-TC-124 fails, never skips, when it cannot get the program.

Open there, for the planner: whether `fmt` and `clippy` cover the program.

**Binding.**

- Principle 7 and C001-NFR-005: dependencies are vetted. `cargo deny check licenses bans
  advisories sources` runs on every pull request, on the root workspace only.
- C001-NFR-015: the Windows legs of CI.
- The plan's toolchain rules: `--locked`, the MSRV and edition of the workspace.

**Precedent.** `scripts/ci/signature-sheets` (C001-T-008):

- it is a package with its own empty `[workspace]` table and its own `Cargo.lock`, and the `doc`
  job runs it with `cargo run --locked --manifest-path`;
- the root manifest lists it neither in `members` nor in `exclude`;
- `cargo deny` does not check its lock file today.

**Out of scope.** The test support `crates/oxigent-it/src/console.rs` and the scenarios (C001-T-146);
the creation flags of the runtime test process, which the convention fixes; the runner's mechanism
(C001-OA-014).

## Criteria
| Criterion | Weight (%) |
|---|---|
| No third-party code outside `cargo deny` (supply chain, C001-NFR-005) | 30 |
| Fit with the console-check convention: an executable started from Git Bash as `$OXI_PROBE <ms>`, the reader, the wrapper copied as `bash.exe`, a start-up short against the 1 500 ms wait under CPU load | 25 |
| Build in tests and CI: `--locked`, no network access, the toolchain of the run, no second toolchain | 20 |
| Low review effort and a console call that can be checked | 15 |
| Workspace lints and C001-CON-16 untouched | 10 |

## Candidates
- **A. Standalone package with no dependency** — `tools/console-check/`, with its own empty
  `[workspace]` table and a `Cargo.lock` that lists only the package itself. `GetConsoleProcessList`
  is declared in one `unsafe extern "system"` block linked to `kernel32`.
- **B. Standalone package on `windows-sys` 0.61.2** — the same package, with `windows-sys` (already
  in the workspace lock through `tokio`, `mio`, `socket2` and `tempfile`) pinned exactly, its own
  lock file, and a second `cargo deny` run on its manifest in the `deny` job.
- **C. Standalone package on `windows` 0.62.2** — the planner's draft. The same package with the
  `windows` crate (already in the workspace lock through `process-wrap`), its own lock file, and the
  same second `cargo deny` run.
- **D. PowerShell script** — the call declared with `Add-Type` (C# platform invoke), with no Rust
  build.
- **E. C program** — compiled by the test support with the MSVC compiler `cl.exe`.

## Scores
| Candidate | No code outside cargo deny | Fit with the convention | Build in tests and CI | Review effort | Lints untouched | Weighted |
|---|---|---|---|---|---|---|
| A. No dependency | 5 | 5 | 5 | 4 | 5 | 4.85 |
| B. `windows-sys` 0.61.2 | 4 | 5 | 4 | 5 | 5 | 4.50 |
| C. `windows` 0.62.2 | 3 | 5 | 3 | 5 | 5 | 4.00 |
| D. PowerShell script | 5 | 1 | 3 | 3 | 5 | 3.30 |
| E. C program, `cl.exe` | 5 | 5 | 2 | 3 | 5 | 4.10 |

Justifications:

- **A.**
  - Supply chain 5: no third-party crate. The lock file holds the package alone, so `cargo deny`
    has nothing to miss.
  - Fit 5: a native console executable.
  - Build 5: nothing to download, and `--locked` holds by construction. A nested `cargo build` from
    a test already works in this repository (`trybuild` in C001-TC-001).
  - Review 4: one hand-written declaration, checked against the documented signature
    `DWORD GetConsoleProcessList(LPDWORD, DWORD)`. Step 1 of C001-T-146 shows at run time that the
    probe lists the runtime test process, so a wrong declaration fails visibly.
  - Lints 5.
- **B.**
  - Supply chain 4: two crates (`windows-sys`, `windows-link`) at versions that `cargo deny`
    already passes in the workspace graph. They sit in a second lock file, which needs the extra
    `cargo deny` run and must be kept on the workspace's versions.
  - Fit 5.
  - Build 4: the crates must be in the local registry cache, which holds them after any workspace
    build.
  - Review 5: generated bindings.
  - Lints 5.
- **C.**
  - Supply chain 3: more than ten crates in the second lock file (the `windows` family as in the
    workspace lock, among them the procedural macros `windows-implement` and `windows-interface`
    with `syn`). Covered only by the extra `cargo deny` run.
  - Fit 5.
  - Build 3: a longer first build, procedural macros included.
  - Review 5.
  - Lints 5.
  - C has no advantage over B for one function.
- **D.**
  - Supply chain 5: no package; .NET compiles the declaration at run time.
  - Fit 1: Git Bash cannot start a `.ps1` file as `$OXI_PROBE <ms>`, and a script cannot be copied
    as `bash.exe`. Each start would also compile C# for one to three seconds under load (to
    verify), against the 1 500 ms rows of C001-TS-07546.
  - Build 3: depends on the PowerShell version of the runner.
  - Review 3: the declaration is a string, which nothing checks before the first run.
  - Lints 5.
- **E.**
  - Supply chain 5.
  - Fit 5.
  - Build 2: the test support must find the MSVC developer environment, which a developer machine
    with only `rustup`'s linker set-up may lack. It is also a second toolchain.
  - Review 3: a second language with no Rust lints.
  - Lints 5.

Arithmetic (weights 0.30, 0.25, 0.20, 0.15, 0.10):
A = 1.50 + 1.25 + 1.00 + 0.60 + 0.50 = 4.85;
B = 1.20 + 1.25 + 0.80 + 0.75 + 0.50 = 4.50;
C = 0.90 + 1.25 + 0.60 + 0.75 + 0.50 = 4.00;
D = 1.50 + 0.25 + 0.60 + 0.45 + 0.50 = 3.30;
E = 1.50 + 1.25 + 0.40 + 0.45 + 0.50 = 4.10.

## Sensitivity

A leads B by 0.35.

- **Weights.** A minus B equals the supply-chain weight plus the build weight minus the review
  weight. B overtakes A only if the review weight exceeded the other two together (50 % today),
  which is not plausible for a single declaration.
- **Scores.** If the second `cargo deny` run were counted as full coverage (B's supply-chain score
  5), A would lead by 0.05: a near tie. The tie-breakers then favour A:
  - no network or registry access inside a nested test build;
  - no second lock file to keep on the workspace's versions;
  - the one declaration is checked at run time by the must-fail step of C001-T-146.
- **C.** C, the planner's draft, trails B on supply chain and build with no gain, so no plausible
  change puts it first.

## Presented
1. A. Standalone package with no dependency (recommended) — 4.85
2. B. Standalone package on `windows-sys` 0.61.2, with a second `cargo deny` run — 4.50

## Recommendation

**A. Standalone package with no dependency.** It adds no third-party code anywhere, so `cargo deny`
coverage is complete by construction. It builds offline with `--locked`, and its single foreign
declaration is short to review and is checked by the must-fail step of C001-T-146. No near tie on
the scores as given: the margin to B is 0.35. With B's supply-chain score raised to 5, the
tie-breakers in Sensitivity apply.

## Rejected
- C. Standalone package on `windows` 0.62.2 — the same `unsafe` calls as B with more than ten
  crates, procedural macros among them, in a lock file that `cargo deny` does not check without an
  extra run; no gain for one function.
- D. PowerShell script — Git Bash cannot start it as `$OXI_PROBE <ms>`, it cannot be copied as
  `bash.exe`, and its start-up time works against the 1 500 ms rows of C001-TS-07546.
- E. C program built with `cl.exe` — a second toolchain and language for one call, and the MSVC
  developer environment may be missing on a developer machine.
