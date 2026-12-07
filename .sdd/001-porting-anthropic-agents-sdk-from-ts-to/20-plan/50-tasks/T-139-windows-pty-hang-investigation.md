---
id: "C001-T-139"
title: "Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: blocked
depends_on: [C001-T-077, C001-T-085, C001-T-086, C001-T-088, C001-T-137, C001-T-144]
implements: [C001-REQ-0819, C001-REQ-1215, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-0823, C001-TS-1237]
components: [C001-COMP-015]
risk_refs: [C001-RISK-021, C001-RISK-027]
estimate: L
report: { commit: null, completed_at: null, notes: "D-052 reproduced in d052-repro 47854825460 / 1 (TS-0823, TS-1237, hang reports); 2 hangs in 50 jobs under CPU load, 0 in 39 without; T-093 orphan step hangs fixed in a0c7b87; blocked: D-057 outside cause (MSYS2 console master thread of the Bash tool's Git Bash on the CLI's console); P-01 rules how CI treats it (step 5); step 1 and test-windows-cli stay; repro workflow and diagnostic removed in 5828a83" }
---

# C001-T-139 — Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)

## Intent

On `windows-latest`, CLI tests that drive the binary through the pseudo-terminal harness hang now
and then until their 90 s timeout: C001-TS-0823 (`cli_trust.rs`, C001-T-086), waiting for
"One done." with empty standard output, and C001-TS-1237 (`cli_permission.rs`, C001-T-085), the
CLI not exiting after the second answer (D-052 in `change.md` names the CI runs; the run of Round
26 is below). Both pass on a rerun and locally, and the cause is unknown: the CLI or the harness. A
failing test binary also stopped the Windows test step, so the later binaries left no Windows
evidence in that run. This task makes a hang leave enough evidence to name its cause, keeps the
Windows CLI terminal tests out of the blocking Windows leg while D-052 is open, finds and fixes the
cause, and then brings those tests back into the blocking leg.

- **Decisions:**
  - Q-d052-01 (20-plan questions-log Round 21, "Investigation task"): no retry of a failed test is
    added, so a hang still fails the job it runs in.
  - Q-cievidence-01 (Round 22, "10 runs"): the number of counted runs.
  - Q-d052recur-01 (Round 26, option 1, "No, find the cause"): the hang recurred on main's code, so
    the "not reproduced" outcome of Q-d052repro-01 (Round 23) is dropped; Q-d052recur-01
    supersedes it. This task runs steps 2 and 3 now, under its own ID, and triggers the hang the
    way CI does, within its time box. D-052 closes as fixed, or as P-01 rules on a defect that
    names a cause outside the repository.
  - Q-d052windows-01 (Round 27, "Targeted: CLI tests apart"): while D-052 is open, the blocking
    Windows `test` leg skips the `cli_*` test binaries of `oxigent-it`, and a non-blocking Windows
    job runs them ("Windows CLI job" below).
  - Q-d052order-01 (Round 28, "Go on with T-140"): C001-T-140 starts when steps 2 and 3 have
    ended, without waiting for P-01's decision on a stop or an outside-cause defect ("Order").
  - Q-d052blocking-01 (Round 29, "Keep blocking, rerun counts"; critic CR-103): the Windows CLI
    runs outside the `cli_*` targets stay blocking, and a hung attempt of a blocking leg is
    recorded in D-052 and rerun by hand, its green rerun attempt counting for the other tasks'
    evidence, not for this task's counted runs ("Windows CLI job", "Counted runs").
- **D-052 evidence of Round 26** (recorded here and in `handoff.md`, rule "D-052 recurrence and the
  Windows CLI job"; the CLI has no command to add evidence to an open defect): PR #13 (`oracle.yml`
  only, no code change), `ci` run 47769870441 attempt 1, job `test (windows-latest)`, on main's
  code. `cli_trust` › `cli_trust_ts_0823_a_full_cli_session_leaves_claude_folders_untouched` timed
  out after waiting 90 s for "One done." with no output (`crates/oxigent-it/tests/cli_trust.rs:690`).
  main has no hang report of step 1, so the run left none; the job was rerun as attempt 2. The 60
  loop iterations of the first reproduction round (runs 47743950464 and 47745963084: `cli_trust`
  and `cli_permission` alone, `--test-threads=2`; loop removed in 8107426) gave no hang, so that
  loop does not trigger the hang; the full Windows test step did.
- **Order (Q-d055-01, Round 24, option A; Q-t139early-01, Round 25; Q-d052recur-01 and
  Q-d052windows-01, Rounds 26 and 27; Q-d052order-01, Round 28; `handoff.md`, rules "D-055 order
  and evidence" and "D-052 recurrence and the Windows CLI job"):**
  - Step 1 is built: the hang report, its self-tests and `--no-fail-fast` in a48f47a, green on
    Windows from PowerShell. Its self-tests and harness changes have run on Linux and macOS in no
    CI run yet, because cargo stops at `args.rs` there, so they wait for run R, the first `ci` run
    after C001-T-142 lands. A failure there is fixed at once under this task's ID (case (a) of
    Q-t139early-01).
  - Now, before C001-T-140 starts: the Windows CLI job is this task's first commit, then steps 2
    and 3 run. Case (b) of Q-t139early-01, a recurring hang, applies since Round 26.
  - Steps 2 and 3 end in one of three ways: the cause is named and the fix committed; a defect
    names a cause outside the repository (step 5); or the time box is used without a named cause
    (stop rule below). In each case C001-T-140 starts next, without waiting for P-01's decision
    on a stop or an outside-cause defect (Q-d052order-01, Round 28, "Go on with T-140").
  - Step 4 (the restoring commit and the counted runs) and the `done` report follow C001-T-144,
    also when the cause is fixed earlier. The edge C001-T-144 → C001-T-139 binds only them. The
    counted runs may not come before C001-T-144: Q-d055-01 option A puts them on a commit after
    C001-T-144, and Q-t139early-01 kept them there. Two facts point the same way: the `args.rs`
    help test keeps every test leg red until C001-T-142 lands; and counted runs between C001-T-142
    and C001-T-144 would freeze the branch for C001-T-143 and C001-T-144 and would not cover their
    terminal tests.
  - C001-T-096 is started too (edd6dfe, 5edbe6c). Its operator runs need the real API, not the
    Windows test step, so its operator runs and their commits may come before or after this task.
    None of its commits lands on the branch while the counted runs are under way ("Counted runs"
    below).
- **Status (for the implementer, who sets `status` and `report`; critic CR-102):**
  - `in-progress` now, for the Windows CLI job and steps 2 and 3.
  - When step 3 ends with the cause fixed: `blocked`, reason "waits for C001-T-144 (step 4)".
  - When it ends with an outside-cause defect or by the stop rule: `blocked` with that reason, for
    P-01.
  - The restoring commit of step 4 comes after C001-T-144 is reported done. It moves this task to
    `in-progress` and is the first counted-run commit ("Counted runs").
- **Windows CLI job (Q-d052windows-01; `handoff.md`, rule "D-052 recurrence and the Windows CLI
  job"):**
  - While D-052 is open, the Windows step of the blocking `test` leg runs every test target of the
    workspace except the `cli_*` test targets of `oxigent-it` (`crates/oxigent-it/tests/cli_*.rs`,
    `cli_harness.rs` included).
  - A separate job, `test-windows-cli`, runs exactly those targets from PowerShell, with
    `continue-on-error`, `--no-fail-fast` and the hang-report artifact. Its result never blocks a
    merge.
  - The split keeps a hang of the Windows `cli_*` targets out of the blocking legs, and only that
    (Q-d052blocking-01, Round 29). The CLI variants of `nfr002_latency` (C001-T-090) drive the
    binary through ConPTY but are no `cli_*` target, so they stay blocking: the smoke run in the
    Windows step of `test` and the 50-run loop in the Windows leg of the `nfr` job. So do the Linux
    and macOS `cli_*` targets in `test`, `msrv` and `coverage`. A hang there follows `handoff.md`,
    rule "D-052 recurrence and the Windows CLI job", point 4, "A hang in a blocking leg": recorded
    in D-052, rerun by hand, the green rerun attempt counting for the other tasks' evidence. The
    `!cancelled()` condition of the `nfr008_kill` and `ts_0906` steps of `nfr` is C001-T-093's
    (its Targets), not part of this task's split.
  - No test is marked ignored. The unit tests of `oxigent-cli` (`win_restore_`, `win_escape_`,
    `capture_`, `conversation_end_`, `listing_ts_1371` and the handler tests of D-050) are no
    `cli_*` targets, so they stay in the blocking leg.
  - `test-windows-no-gitbash` is not split. It selects tests by name (`nogitbash_`), not by
    binary. Its only test in a `cli_*` binary, `cli_single_turn` ›
    `nogitbash_cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result`, runs the
    binary with standard input closed and no pseudo-terminal, where no hang of D-052 has occurred.
    Moving it would need a second job without Git for Windows.
  - The `cli_*` targets rejoin the blocking leg, and `test-windows-cli` is removed, in this task's
    last commit (step 4), before the counted runs, so the counted runs run on the restored
    configuration. This is how the plan reads "the CLI tests rejoin the leg when D-052 closes"
    of Q-d052windows-01: in the restoring commit whose counted runs close D-052 (critic CR-105).
  - A hang during the count, in any job of a counted attempt ("Counted runs"), sends the task back
    to step 2, and its next commit, under this task's ID, restores the split as in the first commit (the Windows step of `test` without the
    `cli_*` targets, `test-windows-cli` back). The split stays until the task is back at step 4
    and makes a new restoring commit ("Counted runs").
- **A hang while C001-T-140 to C001-T-144 run:** a CLI test of a done task that reaches its harness
  timeout, in `test-windows-cli` or in any other job, is recorded as D-052 evidence in this task's
  report with its "run ID / attempt" and its hang-report artifact. The test is not marked ignored.
  - While steps 2 and 3 are under way, the report goes into step 2.
  - After a fix, the hang sends this task back to step 2 with that report, within what remains of
    its time box.
  - After a stop or an outside-cause defect, the report goes to P-01 with the others.
  - The task in progress goes on. Its Windows evidence is a later green attempt of
    `test-windows-cli` on its commit (`handoff.md`, same rule). A hang in a blocking leg is rerun
    by hand, and its green rerun attempt counts as that task's all-green run (same rule, point 4,
    "A hang in a blocking leg"; Q-d052blocking-01).
  - A timeout is the task in progress's own failure, fixed under that task's ID and not added to
    D-052 (Q-t139early-01, "added"; critic CR-106), when it occurs in a test that the task added,
    or when its hang report points to the task's own changes (for example the `pty` mixed modes or
    the `mock-api` hold step of C001-T-143). A timeout in a test of a done task whose change by the
    running task is an assertion only stays D-052 evidence (same rule, point 4, "Own failure").
- **Scenarios:** C001-TS-0823 and C001-TS-1237 keep their tests in the files of C001-T-086 and
  C001-T-085, which are done. This task runs them as the reproduction and regression targets of
  D-052; it changes their wording only if the cause lies in the test itself.
- **Counted runs (N = 10; Q-cievidence-01, Round 22; critic CR-89; counted-run commit redefined by
  Q-d055-01, Round 24, and Q-d052windows-01, Round 27):**
  - The counted-run commit is the head of the branch when the count starts. That is the restoring
    commit of step 4, made after C001-T-144 is reported done; after a reset that brought new
    commits of this task (a fix, a regression test, a review fix), it is the head after the last of
    them. This task reports `done` with that commit.
  - **Counted-run rule** (Q-cievidence-01, "10 clean runs"; critic CR-111): a counted attempt is a
    new `ci` run on the counted-run commit, or a re-run of all its jobs, started after the previous
    attempt ended; a re-run of failed jobs only is never a counted attempt. An attempt counts when
    every job that runs in it is green and no CLI test reaches its harness timeout. A CLI test that
    reaches its harness timeout in any job of a counted attempt, the Linux and macOS `cli_*`
    targets and the `nfr002_latency` smoke run included, resets the count to 0 and is D-052
    evidence. Such a hang shows that the fault reproduced, so it sends C001-T-139 back to step 2,
    and its next commit restores the split (critic CR-105). Any other red leg also resets the count
    to 0. The rerun rule of Q-d052blocking-01 (Round 29) does not apply to counted runs. This is
    the consistent reading of the existing rules, not a new decision.
  - The report records each counted attempt as "run ID / attempt" with its outcome, and every hang
    with its hang report (the `cli-hang-report` artifact where the job uploads one, otherwise the
    failure message in the job log). After a hang, the split stays until the task is back at step 4
    ("Windows CLI job"). For any other red leg (another failing test, a runner fault) the report
    names its cause; when the cause is a product or harness fault, a new defect is raised for it
    (`sdd defect add --ref C001-T-139`).
  - An attempt cancelled before its jobs end does not count and does not reset the count.
  - Every commit of the task comes before the counted runs: the regression test, the removal of the
    temporary reproduction workflow of step 2, the restoring commit and any review fix. Any commit
    on the branch before the 10th counted run, of this task or of any other, becomes the new
    counted-run commit and starts the count again at 0. So no other task commits to the branch
    while the count runs.

  The hangs of D-052 came within a few CI runs of each other, so 10 green attempts in a row make
  it unlikely that the fault is still there at that rate, at the cost of CI time only. P-01 chose
  this figure over 5 runs.
- **Time box and stop rule (C001-RISK-021):**
  - Time box: steps 2 and 3 together have one working day of implementer time, the reproduction
    attempts of step 2 included. It is counted from the first reproduction attempt. CI time during
    which the implementer only waits for an attempt counts as part of the day.
  - Stop rule: when the day ends without a named cause, whether or not the hang reproduced, the
    task stops at a commit boundary. The implementer keeps step 1 and the Windows CLI job, which
    protect the other tasks, removes the temporary reproduction workflow of step 2 in a commit
    under this task's ID (Targets), and reports the task `blocked` with the hang reports gathered
    and the readings of step 2 that they rule out. P-01 then decides the next step.
  - The stop rule is no way to be done: D-052 stays open, and the order of the list goes on with
    C001-T-140 without waiting for P-01's decision (Q-d052order-01, Round 28, "Go on with T-140";
    `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 2).
- **Size:** L (M until Rounds 26 and 27). Step 1 took half a day (done). The Windows CLI job and
  its restore add about a quarter of a day. Steps 2 and 3 keep their time box of one day, now for a
  search that has to end in a cause or a stop (Q-d052recur-01 dropped the "not reproduced" end) and
  that repeats the full Windows test step. That makes about 1¾ days, inside the L cap of
  `10-strategy.md` §6. The counted runs cost CI time, not implementer time.
- **Requirements:** C001-REQ-0819 and C001-REQ-1215 are the requirements of the two hanging
  scenarios, built by C001-T-086 and C001-T-085; this task lists them because a CLI-side fix
  changes their code path. C001-NFR-015 is the Windows leg of the CI matrix.
- **DoD:** C001-DOD-030 (the CI matrix passes 100 % of tests on Windows). The counted runs are its
  Windows evidence for the CLI terminal tests, because they run with the `cli_*` targets back in the
  blocking leg. After an outside-cause defect, the evidence is whatever P-01's ruling states.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/src/cli/pty.rs` › `wait_for`, `wait_for_line` (both through their private helper `wait_for_end`), `wait_timeout` (timeout paths) | Built in a48f47a. On a timeout, hand the hang report its part before the error is returned: the output read so far (raw bytes, escaped, and the text with the ConPTY sequences removed), whether the stream had ended, the marker waited for and the time waited; from `wait_timeout`, the child's process ID and its state from a non-blocking wait (running, or the exit status) before the child is killed |
| modify | `crates/oxigent-it/src/cli/harness.rs` › `wait_for_stdout`, `wait_for_line`, `wait_for_stderr`, `wait` (every timeout path: the terminal, the `pty` capture collector and the pipes) | Built in a48f47a. On every timeout, write a hang report before the error is returned: the parts of the `pty.rs` row, standard output captured so far, the child's process ID and state, and the time of each harness action of the run (spawn, every write with its bytes, every marker seen) relative to the spawn. `wait` covers the exit wait through `pty.rs` › `wait_timeout` that the C001-TS-1237 hang went through; `wait_for_stdout` covers the capture-collector wait of C001-TS-0823 |
| modify | `crates/oxigent-it/src/cli/harness.rs` › run and process types | Built in a48f47a. Keep the action log that the hang report reads; give the report the request log of the run's mock Messages API (below); write the report to the failure message and to `target/cli-hang/<test name>.txt` |
| modify | `crates/oxigent-it/src/mock_api/mod.rs` › request log | Built in a48f47a. Each received request with its arrival time, and whether and when a response was sent or is still held, readable by the harness during a run |
| modify | `.github/workflows/ci.yml` › job `test-windows-no-gitbash`, step "Run the nogitbash_ groups" | Built in a48f47a: `python scripts/ci/run_filtered_tests.py nogitbash_ --workspace --no-fail-fast`. The job is not split (Intent, "Windows CLI job") |
| modify | `.github/workflows/ci.yml` › job `test`, step "cargo test --workspace --all-targets (Windows, from PowerShell)" (the first commit now, and again after a hang during the count) | Built with `--no-fail-fast` and the `cli-hang-report` upload in a48f47a. While D-052 is open, the step runs every test target of the workspace except the `cli_*` test targets of `oxigent-it`, still from PowerShell, with `--no-fail-fast` and its current features. It prints the names of the targets it leaves out. The implementer chooses how it selects the targets (for example the workspace without `oxigent-it`, then `oxigent-it` with its targets named from `cargo metadata`). Every-target check (critic CR-108): the expected list is every target that `cargo test --workspace --all-targets` with the features of `test` runs, that is the lib, bin, integration-test, example and bench targets of every workspace package. The check compares that list with the union of the targets this step selects and those `test-windows-cli` selects, prints the list, and fails the step when a target of the list is in neither. The Linux and macOS step is unchanged |
| add | `.github/workflows/ci.yml` › job `test-windows-cli` (the first commit now, and again after a hang during the count) | `windows-latest`, with the triggers and the `if` of `test`, `continue-on-error: true` and `shell: pwsh` (C001-ADR-011 rule 5). It runs only the `cli_*` test targets of `oxigent-it` with `--no-fail-fast` and the features of `test` (cargo's `--test` takes a glob, for example `--test 'cli_*'`), and on failure uploads `target/cli-hang/` as the artifact `cli-hang-report-cli` |
| add | temporary reproduction workflow under `.github/workflows/` (step 2) | Repeats the full Windows test step as `test` ran it before the split: `cargo test --workspace --all-targets --no-fail-fast` with the features of `test`, from PowerShell, with the default number of test threads, `cli_*` targets included. It keeps the hang reports and the test report of each attempt as artifacts. Identical parallel jobs (a matrix) are allowed. Trigger (critic CR-107, CR-110; the route of f4e23e7): `push` to the milestone branch, with `paths` limited to the workflow file itself, because a workflow that is not on the default branch cannot be dispatched (C001-T-096, "Oracle route"). New attempts come from a re-run of its run or from a push that changes the file; no pull request, other push or schedule starts it. Removed in a commit of this task when step 3 ends, in every way it ends (the fix committed, an outside-cause defect raised, or a stop at the time box); re-added on a return to step 2 (a hang after a fix or during the count) and removed again when that step 3 ends. No counted-run commit holds it |
| modify | the code at fault, once found (step 3) | In the CLI app (`crates/oxigent-cli/src/`) or in the harness (`crates/oxigent-it/src/cli/`); named in the report with the evidence that points to it |
| modify | `.github/workflows/ci.yml` › job `test`, Windows step (step 4, the restoring commit) | Back to the command of a48f47a: every test target, the `cli_*` targets of `oxigent-it` included, with `--no-fail-fast` and the `cli-hang-report` upload |
| delete | `.github/workflows/ci.yml` › job `test-windows-cli` (step 4, the restoring commit) | Removed together with the restore of the row above |

## Preconditions

- C001-T-077, C001-T-085, C001-T-086, C001-T-088 and C001-T-137 done (step 1 to step 3).
- The Windows CLI job and steps 2 and 3 run now, before C001-T-140 starts. This is case (b) of
  Q-t139early-01, which applies since Q-d052recur-01 (Round 26). Step 1 is built (a48f47a). Its
  Linux and macOS evidence comes in run R, and a failure there is case (a) of Q-t139early-01.
- For step 4 and the `done` report only: C001-T-144 reported done (the edge C001-T-144 →
  C001-T-139), also when the cause was fixed earlier; for the counted runs, step 3 ended with the
  cause fixed.
- No new crate (`handoff.md`, rule "No `unsafe` code"): the process state comes from the
  `portable-pty` child handle and the standard library.

## Step outline (no production code)

1. **Evidence on a hang, and the Windows CLI job.**
   - *Built (a48f47a):* the hang report of the Targets and the `--no-fail-fast` and artifact steps,
     proved by self-tests in `crates/oxigent-it/tests/cli_harness.rs`, one per kind of timeout,
     each with a short timeout:
     - a marker wait on the terminal (`wait_for_stderr`) in a run whose script holds back the
       mock's answer: the report names the held request, the last harness write and a running child;
     - a marker wait on the captured standard output (`wait_for_stdout` in the `pty` capture mode),
       the same run: the report holds the captured standard output so far;
     - an exit wait (`wait`) on a child that does not exit: the report gives the child's state
       from the non-blocking wait taken before the kill.

     They are green on Windows; the Linux and macOS evidence comes in run R (case (a) of
     Q-t139early-01 for a failure there).
   - *Now, the first commit (Q-d052windows-01):* the Windows step of `test` without the `cli_*`
     targets of `oxigent-it`, with its target check, and the job `test-windows-cli` (Targets). Check
     on the `ci` run of that commit that the step lists the targets it leaves out, that its check
     passes, and that `test-windows-cli` runs every `cli_*` target from PowerShell.
2. **Reproduce the way CI does (now, after the Windows CLI job; Q-d052recur-01).**
   - Add the temporary reproduction workflow of the Targets. Run the full Windows test step from
     PowerShell again and again, inside the time box, until at least one hang report exists.
   - The hung attempts of `test-windows-cli` and of other tasks' runs during this time give hang
     reports too; each is recorded as D-052 evidence with its "run ID / attempt".
   - Do not repeat the isolated loop of the first round (60 iterations without a hang).
   - Record each attempt as "run ID / attempt" with its outcome. Check each of these readings
     against the reports, and record which ones they confirm or rule out:
     - the CLI never sent the next model request, or the mock still holds or never sent its answer
       (mock request log);
     - the harness wrote an answer before the prompt it answers had been shown in full, so the
       CLI's discard of typed-ahead input before a prompt (C001-REQ-1244) took the answer (action
       log against the transcript);
     - the harness stopped reading the ConPTY output while it waited, so the child blocked on a
       full output pipe (child running, transcript stalled mid-line);
     - the child exited and the harness missed its exit (the non-blocking wait reports an exit
       status);
     - the hang needs the conditions of the full step that the isolated loop lacked: the default
       number of test threads, or the state that earlier test binaries leave (load, leftover
       processes or consoles).
   - The temporary workflow runs on a push to the milestone branch that changes its own file, and
     on nothing else (Targets; route of f4e23e7). Start each further attempt by re-running its run
     or by pushing a change to the file. Remove it in a commit of this task when step 3 ends,
     whichever way it ends, a stop at the time box included; re-add it on a return to step 2
     (Targets). So no counted-run commit holds it.
3. **Fix.**
   - Fix the cause in the module at fault: in the CLI app when it shows a CLI fault against
     C001-IF-004, or in the harness when the harness breaks a CAP-12 test-setup rule. A fault that a
     requirement does not cover is a spec defect (`sdd defect add`), not a silent change.
   - Add a regression test that forces the order or timing that caused the hang, where the cause
     allows one (for example an answer written right after the prompt's first line), and run it on
     the three platforms.
   - Commit the fix at once under this task's ID; then set the task `blocked` ("waits for
     C001-T-144 (step 4)"). `test-windows-cli` keeps running the `cli_*` targets through
     C001-T-140 to C001-T-144. A hang there after the fix sends the task back to step 2 (Intent, "A
     hang while C001-T-140 to C001-T-144 run").
   - When the time box ends first, follow the stop rule of the Intent.
4. **Restore and count.**
   - After C001-T-144 is reported done, with the cause fixed and every other commit of the task
     made (fix, regression test, removal of the reproduction workflow, review fixes), make the
     restoring commit of the Targets. It brings the `cli_*` targets back into the Windows step of
     `test` and removes `test-windows-cli`, and it moves this task to `in-progress`.
   - Then start one counted attempt of `ci` on the counted-run commit at a time (a new run or a
     re-run of all jobs, never of failed jobs only), each after the previous one ended, until 10
     attempts in a row count (Intent, "Counted runs", counted-run rule). Record each attempt as
     "run ID / attempt" with its outcome.
   - A CLI test that reaches its harness timeout in any job resets the count and sends the task
     back to step 2 with its report; the next commit of the task restores the split of step 1
     until it is back here (Intent, "Windows CLI job"). A rerun of a hung attempt does not save
     the count. Any other red leg resets the count; name its cause in the report and raise a
     defect when it is a product or harness fault. Any new commit on the branch restarts the count
     on that commit.
5. **Outside cause.** When the reports point to a cause outside the repository (for example the
   ConPTY of the runner image or the GitHub runner itself), raise a defect that names it, with the
   reports as evidence (`sdd defect add --ref C001-T-139`), and stop there. P-01 rules how CI
   treats it: whether `test-windows-cli` stays, whether the restoring commit and counted runs
   follow, and how C001-DOD-030 is evidenced. This task then does what the ruling says.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_permission`
- The Windows legs of `test` and `test-windows-no-gitbash` run with `--no-fail-fast`. A run with one deliberately failing test (a temporary commit, reverted) showed the later test binaries ran and the step failed
- On the `ci` run of the first commit, the Windows step of `test` names the `cli_*` targets it leaves out, prints the list of the every-target check (every lib, bin, integration-test, example and bench target of `cargo test --workspace --all-targets`) and that check passes, and `test-windows-cli` runs every `cli_*` target from PowerShell without blocking the run
- Every reproduction attempt of step 2 is in the report as "run ID / attempt", with its outcome and its hang report, and so is every hung attempt of `test-windows-cli`
- On the restoring commit, the Windows step of `test` runs the `cli_*` targets again and `test-windows-cli` is gone
- 10 counted runs in a row on the counted-run commit (step 4), each recorded as "run ID / attempt" in the report, with every reset and its cause

## Done when

- [ ] A test that times out in the harness writes the hang report of the Targets on every timeout path, proved by the three self-tests of step 1 on Linux and macOS (run R) and on Windows
- [ ] Both Windows test steps run with `--no-fail-fast` and upload `cli-hang-report` on failure; a failing test still fails the step
- [ ] From the first commit until the restoring commit, `test-windows-cli` ran the `cli_*` targets of `oxigent-it`, every test target of the workspace ran in it or in the Windows step of `test`, and no test was marked ignored
- [ ] The temporary reproduction workflow of step 2 ran only on a push to the milestone branch that changed its own file (`paths` limited to that file) or on a re-run of such a run, and was removed when step 3 ended (after a stop too), so no counted-run commit holds it
- [ ] One of these holds:
  - the cause is named in the report with its evidence (the readings of step 2 confirmed or ruled out) and fixed in the module at fault, with a regression test where the cause allows one; the restoring commit brought the `cli_*` targets back into the Windows step of `test` and removed `test-windows-cli`; and 10 counted runs in a row on the counted-run commit (Intent, "Counted runs"; Q-cievidence-01, Q-d055-01, Q-d052windows-01) count under the counted-run rule: each a new run or a re-run of all jobs, with every job green, both Windows legs included, and no CLI test reaching its harness timeout, each recorded as "run ID / attempt";
  - a defect names a cause outside the repository, with the hang reports as evidence (step 5), P-01 has ruled how CI treats it, and CI follows that ruling
- [ ] Every reset of the count is in the report with its cause, and each product or harness fault among them has its defect
- [ ] C001-TS-0823 and C001-TS-1237 pass on the three platforms (on Windows in the counted runs, or as P-01's ruling of step 5 states)
- [ ] Progress reported. The conductor closes D-052 when this task is done: as fixed, or as P-01's ruling on the outside-cause defect states (`handoff.md`, rule "D-052 recurrence and the Windows CLI job"). The stop rule of the Intent leaves the task `blocked` and D-052 open
