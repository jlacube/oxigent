---
id: "C001-T-146"
title: "Windows: start Bash commands, key-helper runs and the session query off the runtime's console (D-057)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-134, C001-T-145]
implements: [C001-REQ-0532, C001-REQ-0242, C001-REQ-0775]
satisfies_ac: [C001-AC-0532.1, C001-AC-0242.1, C001-AC-0775.1]
verified_by: [C001-TS-0570, C001-TS-0571, C001-TS-0572, C001-TS-0573, C001-TS-02100, C001-TS-07546, C001-TC-124]
components: [C001-COMP-016, C001-COMP-012, C001-COMP-010, C001-COMP-005]
risk_refs: [C001-RISK-005, C001-RISK-020, C001-RISK-021]
estimate: L
report: { commit: null, completed_at: null, notes: null }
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
- **Mechanism** [ASSUMPTION: the mechanism ADR of the plan revision confirms `CREATE_NO_WINDOW`]:
  the runner passes `CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` wrapper, combined
  with the `JobObject` wrapper. A flag set directly on the inner command has no effect, because
  `JobObject::pre_spawn` replaces the command's creation flags (architecture §6.2; spec critic,
  check 3). The wrapper needs the crate feature `creation-flags` of `process-wrap` 11.0.0. The
  feature brings no new crate.
- **Console checks** (CAP-05 `acceptance.md`, "Console checks"):
  - Each check has a parent test that starts the runtime test process: this test binary, re-run
    with an exact test-name filter and a child-role environment variable, as C001-TC-070 does. The
    parent sets `CREATE_NEW_CONSOLE` ("the runtime process has a console") or `DETACHED_PROCESS`
    ("has no console") through std's safe `CommandExt::creation_flags`. Neither process calls a
    Windows console function.
  - The console probe and the console-list reader are one helper program outside the workspace
    crates, so the workspace keeps `unsafe_code = "forbid"` (C001-CON-16). Open placement
    [ASSUMPTION: a standalone Rust package `tools/console-check/` with its own `[workspace]` table and
    `Cargo.lock`, listed in the root `exclude`, using the `windows` crate at the version already in
    the workspace lock (0.62.2) and `unsafe` code for `GetConsoleProcessList`; the test support of
    `oxigent-it` builds it once per test run with `cargo build --locked --release --manifest-path
    tools/console-check/Cargo.toml` into its own target directory, on Windows only].
  - The wrapper of C001-TS-07546 [ASSUMPTION: a third role of the same helper program, copied under
    the file name `bash.exe` into the test's temporary directory and named by the Git Bash path
    option; it recognises the start of the session query by the fixed script of C001-IF-011 §8,
    item 3].
- **To verify on the Windows runner** (architecture §6.2), recorded in `docs/dependencies.md`:
  - the job still empties when the tree ends, the console host process that Windows starts for the
    shell's own console included;
  - C001-NFR-002 still holds (the `nfr` job's Windows loop of C001-TC-092).

  A failure of either is a defect (`sdd defect add --ref C001-T-146`), not a silent change.
- **Not in this task:** the closing count of D-057 and D-052 (100 Windows CLI jobs under CPU load
  plus the 10 counted runs, Q-winconsole-02) belongs to C001-T-139, which the plan revision makes
  depend on this task.
- **DoD:** C001-DOD-002, C001-DOD-005, C001-DOD-007 (feeds); C001-DOD-032 (the review record of the
  three starts through the runner).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `Cargo.toml` (workspace) › `[workspace.dependencies]` `process-wrap`; `[workspace]` `exclude` | Feature `creation-flags` added to the pinned features; `tools/console-check` excluded from the workspace |
| modify | `crates/oxigent-core/src/process/runner.rs` › `run` (Windows spawn) | `CreationFlags(CREATE_NO_WINDOW)` combined with `JobObject` for every start; the suspended start, the job assignment, kill-on-close, the empty standard input and the pipes unchanged (C001-IF-012 §9 "Console on Windows", items 3 and 4). Linux and macOS unchanged |
| add | `tools/console-check/` (outside the workspace) | The helper program: the console probe (`<ms>`, prints `pid=… console=…`), the console-list reader, and the wrapper role of C001-TS-07546 |
| add | `crates/oxigent-it/src/console.rs` | Test support: builds the helper program, starts the runtime test process with its creation flags, runs the reader, parses probe lines, applies the rule "holds no process of the tree" |
| add | `crates/oxigent-it/tests/console_off.rs` | C001-TC-124: C001-TS-0570 to C001-TS-0573, C001-TS-02100, C001-TS-07546, `#[cfg(windows)]` |
| modify | `docs/dependencies.md` › `process-wrap` section | The `creation-flags` feature line, the helper program and its `windows` dependency, and the two outcomes of "To verify" |

## Preconditions

- C001-T-048, C001-T-049, C001-T-050, C001-T-090 and C001-T-134 done; C001-T-145 done.
- The 10-spec revision for D-057 approved at G2, and this plan revision with its mechanism ADR
  approved at G3.

## Step outline (no production code)

1. Build the helper program and the test support of the Targets. Show on the Windows runner that
   the probe, started from a test process with `CREATE_NEW_CONSOLE`, lists that process's ID: the
   check can fail.
2. Write the six scenarios of C001-TC-124 and record that C001-TS-0570, C001-TS-0572, C001-TS-02100
   and C001-TS-07546 fail on the current runner (the tree is on the runtime's console).
3. Enable the `creation-flags` feature and pass `CREATE_NO_WINDOW` through the `CreationFlags`
   wrapper in the runner, on Windows only.
4. Run the six scenarios on `win-gb`. Run the existing process-tree, Bash, key-helper and
   session-query tests on the three platforms.
5. Check the two "To verify" points: the console host of the shell is gone when the job is empty
   (recorded in the C001-TS-0572 test), and the `nfr` job's Windows loop of C001-TC-092 passes.
   Record both outcomes in `docs/dependencies.md`.

## Verification

- `cargo test -p oxigent-it --test console_off` (Windows with Git Bash)
- `cargo test -p oxigent-core --test process_tree`
- `cargo test -p oxigent-tools bash`
- `cargo test -p oxigent --test key_helper`
- A `ci` run on the task's commit: the six scenarios pass in the blocking Windows leg of `test`, and
  the `nfr` job's Windows `nfr002_latency` loop passes

## Done when

- [ ] C001-TS-0570 (three rows), C001-TS-0571, C001-TS-0572 (two rows), C001-TS-0573, C001-TS-02100 (three rows) and C001-TS-07546 (two rows) pass on `win-gb`
- [ ] The report records the failing runs of step 2 as test-first evidence
- [ ] No workspace crate holds `unsafe` code; the helper program is outside the workspace
- [ ] `docs/dependencies.md` records the `creation-flags` feature, the helper program, and the outcomes of the job check and of C001-NFR-002 on Windows
- [ ] The existing process-tree, Bash, key-helper and session-query tests pass on the three platforms
- [ ] Progress reported
