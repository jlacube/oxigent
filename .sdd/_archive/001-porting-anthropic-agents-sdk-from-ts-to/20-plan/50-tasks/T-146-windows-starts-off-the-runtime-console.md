---
id: "C001-T-146"
title: "Windows: start Bash commands, key-helper runs and the session query off the runtime's console (D-057)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-134, C001-T-145]
implements: [C001-REQ-0532, C001-REQ-0242, C001-REQ-0775]
satisfies_ac: [C001-AC-0532.1, C001-AC-0242.1, C001-AC-0775.1]
verified_by: [C001-TS-0570, C001-TS-0571, C001-TS-0572, C001-TS-0573, C001-TS-02100, C001-TS-07546, C001-TC-124]
components: [C001-COMP-016, C001-COMP-012, C001-COMP-010, C001-COMP-005]
risk_refs: [C001-RISK-005, C001-RISK-020, C001-RISK-021, C001-RISK-035]
estimate: L
report: { commit: d13142a, completed_at: 2026-12-08, notes: "commits 74c2230 64c90c6 ec1f335 d13142a (+ docs NFR-002 line); test-first: must-fail check passes, 10/26 red without the flag, 26/26 green with it; done run ci 47956902699 / 1 on d13142a all green (console checks in the blocking Windows step; deny, fmt, clippy cover tools/console-check); nfr dispatch 47956972518 / 1 green on 3 OS (Windows max 57.0 ms); ADR-013 outcomes in docs/dependencies.md" }
---

# C001-T-146 — Windows: start Bash commands, key-helper runs and the session query off the runtime's console

## Intent

D-057, the outside cause found for D-052: Git Bash started on the console of the runtime process
can take a key typed at that console, so the CLI app's next line read never ends. This task applies
the rule of C001-IF-012 §9 "Console on Windows" in the one place every Git Bash start goes through,
the process runner (C001-COMP-016): the Bash tool, the key helper and the session query. It also
builds the console checks of the CAP-05 test conventions, with their helper program outside the
workspace crates (Q-consoletest-01).

- **Decisions:** Q-winconsole-01 (10-spec questions-log Round 53, "All three"); Q-consoletest-01
  (Round 54, "Safe flags + outside helper"); spec critic CR-140, CR-141.
- **Design:** architecture §6.2, the D-057 entry: one rule in the runner, the callers
  (C001-COMP-012, C001-COMP-010, the session query's caller in C001-COMP-005) keep their calls.
- **Mechanism: C001-ADR-013, rules 1 to 6.** In short:
  - the runner registers `process-wrap`'s `CreationFlags(CREATE_NO_WINDOW)` on the `CommandWrap`
    beside `JobObject` and `KillOnDrop`, on Windows only (rule 1). A flag set directly on the inner
    command has no effect, because `JobObject::pre_spawn` replaces the command's creation flags;
  - the `process-wrap` features gain `creation-flags`, which adds no crate and no `windows`
    feature (rule 2);
  - the flag is a private `u32` constant of the runner, so `oxigent-core` takes no `windows` or
    `windows-sys` dependency (rule 3); no other creation flag is set (rule 4);
  - the suspended start, the job, kill-on-close, the empty standard input and the pipes stay as
    C001-ADR-003 verified them; Linux and macOS do not change (rule 5).
- **Outcome rule (C001-ADR-013, rule 7):** if the job no longer empties when the tree ends, or the
  Windows loop of C001-NFR-002 fails, the implementer raises a defect (`sdd defect add --ref
  C001-T-146`) and reports the task `blocked`. The conductor brings the fallback to P-01: candidate
  B of C001-OA-014 (`DETACHED_PROCESS` through the same wrapper) or a stop. The flag is never
  switched without that decision.
- **Console checks** (CAP-05 `acceptance.md`, "Console checks"; `60-test-plan.md` §4.9, §5):
  - Each check has a parent test that starts the runtime test process: this test binary, re-run
    with an exact test-name filter and a child-role environment variable, as C001-TC-070 does. The
    parent sets `CREATE_NEW_CONSOLE` ("the runtime process has a console") or `DETACHED_PROCESS`
    ("has no console") through std's safe `CommandExt::creation_flags`. Neither process calls a
    Windows console function.
  - The test names start with `gitbash_` (`@windows-gitbash`; `60-test-plan.md` §5).
    `console_off.rs` is not a `cli_*` target, so the checks run in the blocking Windows step of
    `test`, also while `test-windows-cli` exists, and never in `test-windows-no-gitbash`.
- **Helper program: C001-ADR-014, rules 1 to 6.** In short:
  - a standalone package `tools/console-check/` with an empty `[workspace]` table of its own and a
    committed `Cargo.lock` that lists only the package, like `scripts/ci/signature-sheets`. It is
    not a root member, and the root manifest needs no `exclude` entry (rule 1);
  - no dependency of any kind (rule 2); adding one needs a P-01 decision;
  - one `unsafe` surface: `GetConsoleProcessList` declared once in an `unsafe extern "system"`
    block with `#[link(name = "kernel32")]`, wrapped by one function, in the one module that carries
    `#[allow(unsafe_code)]` with a `SAFETY` comment; the package sets `unsafe_code = "deny"`; no
    function that changes a console (rule 3);
  - one executable `console-check.exe` with three roles (rule 4): the probe when the only argument
    is a number of milliseconds (`$OXI_PROBE <ms>`); the console-list reader under the fixed
    argument `list`; the Git Bash wrapper of C001-TS-07546 when the file name is `bash.exe` (the test
    copies it under that name; it recognises the session query by the fixed script of C001-IF-011
    §8, item 3). On other systems `main` prints that the program is Windows-only and exits with
    status 2;
  - built by the same command in CI and in the test support (rule 5), and covered by `deny`, `fmt`
    and `clippy` through extra commands (rule 6; Targets).
- **To verify on the Windows runner** (C001-ADR-013 rule 6, items 2 and 3):
  - the job still empties when the tree ends, the console host process that Windows starts for the
    shell's own console included;
  - C001-NFR-002 still holds (the `nfr` job's Windows loop of C001-TC-092).

  The outcomes go into `docs/dependencies.md`, section "C001-ADR-013". The "Verification outcome"
  section that C001-ADR-013 rule 6 appends to the ADR is the architect's: the implementer never
  edits an ADR (`handoff.md`, rule "Do not change requirements"), and the report hands the
  outcomes over. A failure of either point applies the outcome rule above.
- **Not in this task:** the closing count of D-057 and D-052 (100 Windows jobs of the full test
  step under CPU load, then the 10 counted runs; Q-winconsole-02, Q-d057count-01) belongs to
  C001-T-139, which depends on this task. A console check of C001-TC-124 that fails in the count
  is a defect against this task (C001-T-139, "Closing count").
  The `cli_*` targets stay in `test-windows-cli` until that count holds.
- **DoD:** C001-DOD-002, C001-DOD-005, C001-DOD-007 (feeds); C001-DOD-032 (the review record of the
  three starts through the runner).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `Cargo.toml` (workspace) › `[workspace.dependencies]` `process-wrap` | Feature `creation-flags` added to the pinned features (`tokio1`, `job-object`, `kill-on-drop`, `process-group`, `creation-flags`; default features off; C001-ADR-013 rule 2). No `exclude` entry (C001-ADR-014 rule 1). `Cargo.lock` gains no package |
| modify | `crates/oxigent-core/src/process/runner.rs` › `run` (Windows spawn) | `CreationFlags(CREATE_NO_WINDOW)` registered with `JobObject` and `KillOnDrop` for every start, under `#[cfg(windows)]`; the flag a private `u32` constant `0x0800_0000`; the suspended start, the job assignment, kill-on-close, the empty standard input and the pipes unchanged (C001-ADR-013 rules 1, 3 to 5; C001-IF-012 §9 "Console on Windows", items 3 and 4). Linux and macOS unchanged |
| add | `tools/console-check/Cargo.toml`, `tools/console-check/Cargo.lock`, `tools/console-check/src/` | The helper program of C001-ADR-014 rules 1 to 4: own empty `[workspace]`, `publish = false`, licence `MIT OR Apache-2.0`, the workspace's edition and `rust-version`, `[lints.rust] unsafe_code = "deny"`, no dependency; the probe (prints `pid=… console=…`), the reader (`list`) and the wrapper role |
| add | `crates/oxigent-it/src/console.rs` | Test support: derives the repository root as `CARGO_MANIFEST_DIR/../..` (the package lies in `crates/oxigent-it`, as `cli/harness.rs` › `build_oxigent` does); in the parent role only, runs once per test process `cargo build --locked --release --manifest-path tools/console-check/Cargo.toml --target-dir target/console-check` with the cargo of the test run and that root as its working directory, so both paths resolve from the repository root; then uses `target/console-check/release/console-check.exe` under that root; a failed build or a missing executable fails the test, never skips it (C001-ADR-014 rule 5; `60-test-plan.md` §5). Starts the runtime test process with its creation flags, runs the reader, parses probe lines, applies the rule "holds no process of the tree" |
| add | `crates/oxigent-it/tests/console_off.rs` | C001-TC-124: C001-TS-0570 to C001-TS-0573, C001-TS-02100, C001-TS-07546, `#[cfg(windows)]`, one test function per example row, names prefixed `gitbash_` |
| modify | `crates/oxigent-it/tests/console_off.rs` › `ts_0572` and the new helper `creation_times` (the tree check of C001-TS-0572, both rows: `gitbash_ts_0572_the_timeout_elapses`, `gitbash_ts_0572_the_developer_interrupts_the_turn`; D-063) | D-063 (closed 2026-12-08), decided under P-01's standing approval (mailbox cnd-0049, option 2 of impl-0055): the check stays instant, right after the call's result (C001-REQ-0518, C001-ADR-003). A process ID still listed counts as a process of the tree only when its creation time equals the one recorded at the start, so a recycled process ID is no failure; the same process ID with the same creation time still present at the result fails the test and is a product defect against C001-REQ-0518. Test-only. Built in a65c371 |
| modify | `.github/workflows/ci.yml` › job `test`, Windows-only step "Build the console-check helper program" | Before the Windows test step, run from the repository root (the step's default working directory), so both paths resolve from the repository root: `cargo build --locked --release --manifest-path tools/console-check/Cargo.toml --target-dir target/console-check` (C001-ADR-014 rule 5; `60-test-plan.md` §7). A build failure fails the step before any test runs. The every-target check of the Windows test step does not list the program (`cargo test --workspace` does not see it) |
| modify | `.github/workflows/ci.yml` › job `deny` | A second `cargo deny check licenses bans advisories sources` run on `tools/console-check/Cargo.toml` with the root `deny.toml` (C001-ADR-014 rule 6; the exact command-line spelling confirmed here and recorded in the report) |
| modify | `.github/workflows/ci.yml` › jobs `fmt` and `clippy` | `cargo fmt --check --manifest-path tools/console-check/Cargo.toml`; `cargo clippy --locked --manifest-path tools/console-check/Cargo.toml --target x86_64-pc-windows-msvc -- -D warnings` with that target added to the job's toolchain. If the clippy run does not work on Linux, it moves into the Windows build step of `test`, with the `clippy` component added there (C001-ADR-014 rule 6) |
| modify | `docs/dependencies.md` › table "Dependencies added by implementation tasks" | Row 1: `process-wrap` 11.0.0 (C001-ADR-003 pin), feature `creation-flags`, C001-T-146, `oxigent-core`, for C001-ADR-013 rule 2; no new third-party crate and no new `windows` feature. Row 2: "console-check helper program, no dependency", C001-T-146, `tools/console-check/` (own workspace, test tool, not shipped), for C001-ADR-014: its one foreign declaration, its build command and the CI commands that cover it |
| modify | `docs/dependencies.md` › new section "C001-ADR-013 — Windows console of runner starts" | The outputs of `cargo tree -e features -i windows --target x86_64-pc-windows-msvc` and `cargo deny check` showing no new crate and no new `windows` feature; the start-up time per command measured with the flag; the outcomes of the two "To verify" points |

## Preconditions

- C001-T-048, C001-T-049, C001-T-050, C001-T-090 and C001-T-134 done; C001-T-145 done.
- The 10-spec revision for D-057 approved at G2 (done, 2026-12-07), and this plan revision with
  C001-ADR-013 and C001-ADR-014 approved at G3.
- In the list order of `handoff.md`: after C001-T-145, before C001-T-139.

## Step outline (no production code)

1. Build the helper program and the test support of the Targets, and the CI build step. Show on
   the Windows runner that the probe, started from a test process with `CREATE_NEW_CONSOLE`, lists
   that process's ID: the check can fail, and the hand-written declaration of C001-ADR-014 rule 3 is
   right.
2. Write the six scenarios of C001-TC-124 and record that C001-TS-0570, C001-TS-0572, C001-TS-02100
   and C001-TS-07546 fail on the current runner (the tree is on the runtime's console).
3. Enable the `creation-flags` feature and register `CREATE_NO_WINDOW` through the `CreationFlags`
   wrapper in the runner, on Windows only. Confirm with `cargo tree` and `cargo deny check` that no
   crate and no `windows` feature was added.
4. Run the six scenarios on `win-gb`. Run the existing process-tree, Bash, key-helper and
   session-query tests on the three platforms.
5. Check the two "To verify" points: the console host of the shell is gone when the job is empty
   (recorded in the C001-TS-0572 test), and the `nfr` job's Windows loop of C001-TC-092 passes.
   Record both outcomes and the start-up time in `docs/dependencies.md`. A failure applies the
   outcome rule of the Intent.
6. Add the `deny`, `fmt` and `clippy` commands of C001-ADR-014 rule 6 and check them on the task's
   `ci` run.

## Verification

- `cargo test -p oxigent-it --test console_off` (Windows with Git Bash)
- `cargo test -p oxigent-core --test process_tree`
- `cargo test -p oxigent-tools bash`
- `cargo test -p oxigent --test key_helper`
- `cargo build --locked --release --manifest-path tools/console-check/Cargo.toml --target-dir target/console-check` (Windows, from the repository root; both paths resolve from the repository root)
- `cargo tree -e features -i windows --target x86_64-pc-windows-msvc` and `cargo deny check`
- A `ci` run on the task's commit: the build step and the six scenarios pass in the blocking Windows step of `test`; the `deny`, `fmt` and `clippy` jobs run their commands on `tools/console-check/`; every blocking leg is green; and a dispatched `nfr` run has its Windows `nfr002_latency` loop green

## Done when

- [ ] C001-TS-0570 (three rows), C001-TS-0571, C001-TS-0572 (two rows), C001-TS-0573, C001-TS-02100 (three rows) and C001-TS-07546 (two rows) pass on `win-gb` in the blocking Windows step of `test`
- [ ] The report records the must-fail run of step 1 and the failing runs of step 2 as test-first evidence
- [ ] No workspace crate holds `unsafe` code; `tools/console-check/` has no dependency, is no workspace member and has no root `exclude` entry
- [ ] The `deny`, `fmt` and `clippy` jobs cover `tools/console-check/` as C001-ADR-014 rule 6 states, with the exact commands in the report
- [ ] `docs/dependencies.md` has the two rows of the Targets (the `creation-flags` feature, the helper program with no dependency) and its "C001-ADR-013" section records the start-up time and the outcomes of the job check and of C001-NFR-002 on Windows; the report hands them to the architect for the "Verification outcome" of C001-ADR-013
- [ ] The existing process-tree, Bash, key-helper and session-query tests pass on the three platforms
- [ ] Progress reported
