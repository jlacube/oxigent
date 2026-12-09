---
id: "C001-T-139"
title: "Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-077, C001-T-085, C001-T-086, C001-T-088, C001-T-137, C001-T-144, C001-T-146]
implements: [C001-REQ-0819, C001-REQ-1215, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-0823, C001-TS-1237]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-021, C001-RISK-027]
estimate: L
report: { commit: d9de1a5, completed_at: 2026-12-09, notes: "D-052 fixed by the Windows console line reader (3ee77fc, 287a7ac, 1c648ba, 0dbfa81; C001-ADR-015); closing count 100/100 (d057-count 48100656645 /1-10 on 949836f); counted runs on d9de1a5: ci 48149211267 /1-9 clean, /10 every test green with deny red only for the serde 1.0.229 yank, waived by P-01 (Q-countedyank-01, 20-plan Round 35)" }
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
  - Q-countedyank-01 (Round 35, option 2): run 10's red `deny` leg waived ("Outcome"), and a red
    leg with an external cause and every test green no longer resets a count ("Counted runs" and
    "Closing count", bullets "External cause").
- **D-057, the cause found (steps 2 and 3 ended 2026-12-07, 17:10Z, before the time box ended;
  "Time box and stop rule", "Time used"):** the
  MSYS2 console master thread of the Bash tool's Git Bash, started on the CLI's console, takes a
  console input record typed right after a Bash call (D-057 in `change.md`; hang reports of
  d052-repro 47854825460 / 1; 2 hangs in 50 jobs under CPU load, 0 in 39 without). Step 5 raised
  D-057 as a cause outside the repository, and P-01 ruled "Fix in repo: revise spec" (mailbox
  cnd-0014). So D-057 is an in-repo mitigation, not an outside-cause outcome of step 5:
  - the 10-spec revision added C001-REQ-0242, C001-REQ-0243, C001-REQ-0532 and C001-REQ-0775
    (10-spec questions-log Rounds 53 and 54; G2 approved 2026-12-07);
  - C001-T-145 (interrupt and cancel end a key-helper run) and C001-T-146 (the runner starts every
    Git Bash off the runtime's console, C001-ADR-013) build the fix. C001-T-146 is the fix of step
    3; its console checks (C001-TC-124) are the regression tests of D-057;
  - this task resumes after C001-T-146 is done, with the closing count of Q-winconsole-02 (10-spec
    questions-log Round 53, "100 under load"), whose jobs run the full Windows test step
    (Q-d057count-01, 20-plan questions-log Round 31, "Full step, like the repro"; "Closing count"
    below), and then step 4.
- **The Windows reader, the cause named on 2026-12-08 (20-plan questions-log Rounds 33 and 34;
  10-spec questions-log Round 56; C001-ADR-015):**
  - *Closing count reset.* The first attempt of the closing count, d057-count 47962695670 / 1 on
    the count commit 84c8808, had 9 green jobs. Job 6 (147128823641) reset the count:
    C001-TS-1234 reached its harness timeout, and the answer typed after the prompt was never
    echoed (mailbox impl-0036). That test starts no Git Bash before its prompt, so D-057's inferred
    cause does not explain the hang. The return to step 2 ran from 02:04Z to 03:46Z, 1 h 42 min of
    the 2 h 01 min left. It gave 40 green jobs and no reading at a lost read, so the stop rule
    applied (1fae187; impl-0037, impl-0038).
  - *Q-d052stop-02 (Round 33, "One more day of repro").* A new step-2 time box of 8 h ("Time box
    and stop rule", "Time used"). The extended diagnostic gave a reading at the lost read:
    d052-repro 48004076871, attempt 17 (impl-0049). The CLI's Windows reader, a line-mode
    `ReadConsoleW` through std's standard input, stayed pending for 88 s with the 6 end-of-input
    key events unread in the console input buffer. The input had been typed ahead of the first
    read. None of the readings of step 2 explains this: no input was discarded, the harness kept
    reading, and the child was still running. The box ended before a fix could be built, so the
    stop rule applied (63364e5; impl-0050).
  - *Q-d052fix-01 (Round 34, "Rewrite Windows reader").* This reading is the named cause candidate
    of D-052. The fault is the CLI's own reader, so step 3 fixes it under this task's ID: the
    Windows reader stops relying on a blocking line-mode read and builds the line from key events.
    It keeps echo, Ctrl+Z, Ctrl+C and the discard of C001-T-083 (mailbox
    cnd-0039). A regression test types ahead, then ends the input. The step-3 time box is 2
    working days ("Time box and stop rule"). The fix stays free of `unsafe` code (C001-CON-16).
  - *Q-adr010-01 (Round 34, "Amend ADR-010, poll").* The pinned `crossterm_winapi` gives no safe
    wait with a timeout, so the reader polls the console input event count, about every 10 ms, on
    the reader thread only. No new crate, no new feature and no console-mode change. The console's
    editing extras (arrow-key line editing, F7 history, Insert/overtype) are dropped and recorded
    as a parity note (mailbox cnd-0040). C001-ADR-015 records this choice and supersedes the
    Windows reader part of C001-ADR-010. C001-IF-004, "Line reading on a Windows console", states
    the key rules as built (G2 of 2026-12-08, a0dcb76).
  - *Q-minttyahead-01 (10-spec Round 56, "Read ahead on a pipe"; critic CR-146).* When standard
    input is no console, as under Git Bash's mintty, the Windows reader reads lines as they arrive,
    as on Linux and macOS. A line typed during a turn then enters the type-ahead queue, and the
    next prompt drops it with the ERR-CLI-009 notice (C001-REQ-1243, C001-REQ-1244). Only a partial
    line held by the MSYS layer can survive (architecture §6.1; C001-RISK-016). Mailbox cnd-0043;
    built in 287a7ac.
  - *DEL and C1 filter (mailbox cnd-0044, under P-01's standing approval).* The line editor adds
    and echoes nothing for U+007F to U+009F, as for U+0000 to U+001F except Tab, so no raw C1
    control such as U+009B reaches a VT console. It gets a unit test.
  - D-057 stays a fix of C001-T-145 and C001-T-146: its console checks (C001-TC-124) passed in every
    job of the count. D-052 and D-057 still close together when this task is done. "Closing
    count", "Counted runs" and the closing rule are unchanged, except that the count commit now
    holds the step-3 commits and D-052's resolution names them.
- **Outcome (2026-12-09; done on d9de1a5, reported in f3f81f1):**
  - Counted runs 1 to 9 on the counted-run commit d9de1a5, `ci` 48149211267 / 1 to 9, were clean.
  - Run 10 (48149211267 / 10): every test green and no CLI test at its harness timeout; only the
    `deny` job was red, because serde, serde_core and serde_derive 1.0.229 were yanked on
    crates.io between runs 9 and 10 (mailbox impl-0067). P-01 waived that red leg for these
    counted runs (Q-countedyank-01, 20-plan questions-log Round 35; mailbox cnd-0055).
  - Lock fix 55881ad under this task's ID, after the `done` report: `Cargo.lock` only, serde,
    serde_core and serde_derive to 1.0.230 (Targets). Green in `ci` 48185019326, `deny` included
    (mailbox impl-0068, impl-0069).
  - The conductor closed D-052 and D-057 on 2026-12-09.
  - P-01's answer also changed the rule for later counts: a red leg with an external cause no
    longer resets the count ("Counted runs", bullet "External cause").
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
  - Since D-057 (Intent, "D-057, the cause found"), the closing count, step 4 and the `done` report
    also follow C001-T-146 (edge C001-T-146 → C001-T-139). In the list of `handoff.md` the order is
    C001-T-144, C001-T-145, C001-T-146, then this task.
  - Step 4 (the restoring commit and the counted runs) and the `done` report follow C001-T-144,
    also when the cause is fixed earlier. The edge C001-T-144 → C001-T-139 binds only them. The
    counted runs may not come before C001-T-144: Q-d055-01 option A puts them on a commit after
    C001-T-144, and Q-t139early-01 kept them there. Two facts point the same way: the `args.rs`
    help test keeps every test leg red until C001-T-142 lands; and counted runs between C001-T-142
    and C001-T-144 would freeze the branch for C001-T-143 and C001-T-144 and would not cover their
    terminal tests.
  - C001-T-096 is started too (edd6dfe, 5edbe6c). Its operator runs need the real API, not the
    Windows test step, so its operator runs and their commits may come before or after this task.
    None of its commits lands on the branch while the closing count or the counted runs are under
    way, that is from the count commit to the 10th counted run ("Closing count", "Counted runs"
    below; `handoff.md`, rule "Defects D-052, D-053 and D-054", bullet "C001-T-096 and
    C001-T-139").
- **Status (for the implementer, who sets `status` and `report`; critic CR-102):**
  - `in-progress` now, for the Windows CLI job and steps 2 and 3.
  - When step 3 ends with the cause fixed and C001-T-144 is not yet done: `blocked`, reason
    "waits for C001-T-144 (step 4)".
  - When it ends with an outside-cause defect or by the stop rule: `blocked` with that reason, for
    P-01.
  - **Now (D-057):** steps 2 and 3 ended with D-057, and P-01's ruling made it an in-repo fix
    (cnd-0014). The task stays `blocked`; when this plan revision is approved, the implementer
    resets its reason to "waits for C001-T-146 (D-057 fix) and C001-T-144 (step 4)". It is no
    longer blocked "for P-01".
  - The first job of the closing count, after C001-T-146 and C001-T-144 are reported done, moves
    the task to `in-progress` ("Closing count").
  - **Now (2026-12-08, the Windows reader):** the stop rules of 03:46Z and 13:51Z left the task
    `blocked` for P-01. Since P-01's answer to Q-d052fix-01 (mailbox cnd-0039) it is `in-progress`
    for step 3. C001-T-144 and C001-T-146 are done, so after the step-3 end commit the closing count
    follows at once, and the task stays `in-progress`. A stop at the end of the step-3 time box
    sets it `blocked` for P-01 ("Time box and stop rule").
  - The restoring commit of step 4 comes after C001-T-144 is reported done and after the closing
    count holds. It is the first counted-run commit ("Counted runs").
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
  The same holds while C001-T-145 and C001-T-146 run. A hang on a commit that holds C001-T-146's
  runner change counts as a hang after a fix (next points).
  - While steps 2 and 3 are under way, the report goes into step 2.
  - After a fix, the hang sends this task back to step 2 with that report, within what remains of
    its time box (since 2026-12-08, what remains of the step-3 box; "Time box and stop rule", "Time
    used").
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
- **Closing count of D-057 and D-052 (Q-winconsole-02, 10-spec questions-log Round 53, "100 under
  load"; Q-d057count-01, 20-plan questions-log Round 31, "Full step, like the repro"; critic CR-113
  to CR-116; `60-test-plan.md` §7, D-052 note):** the cause is inferred, not caught in a run, so a
  count confirms it. The order is: the 100 jobs below, then the restoring commit, then the 10
  counted runs. The plan confirms this order of the test plan: Q-winconsole-02 makes the 100 jobs
  the condition for the `cli_*` targets to leave `test-windows-cli`, and the 10 counted runs must
  run on the restored configuration.
  - **Count commit (critic CR-114):** the head of the milestone branch on which a push that changes
    `.github/workflows/d057-count.yml` starts the count workflow: the push that adds the file, or a
    later push that changes only that file (for example one comment line). It comes after the last
    commit that resets the count ("Commits during the count"). It holds every commit of C001-T-146
    and C001-T-144, both reported done, and, since 2026-12-08, the step-3 end commit of this task
    (the Windows reader fixed, the reproduction workflow and its diagnostic removed), with the split
    of step 1 still in place. All 100 jobs run on
    it: the run that the push starts and the re-runs of all its jobs, which repeat the same commit.
  - **Workflow and load (Q-d057count-01):** the temporary workflow `.github/workflows/d057-count.yml`,
    on the route of the step 2 workflow (`push` to the milestone branch with `paths` limited to its
    own file; new attempts by a re-run of all its jobs). Each attempt runs 10 identical jobs (a
    matrix) on `windows-latest`. Each job is the job of d052-repro 47854825460 / 1 without its
    temporary console-mode diagnostic (removed in 5828a83):
    - the same CPU load: every logical processor but one kept busy by PowerShell background jobs,
      started before the tests;
    - then, in the same `shell: pwsh` step, the full Windows test step as `test` ran it before the
      split: `cargo test --workspace --all-targets --no-fail-fast` with the features of `test` and
      the default number of test threads, the `cli_*` targets of `oxigent-it` included;
    - before that step, the setup of the Windows leg of `test`, the step "Build the console-check
      helper program" of C001-ADR-014 included, so the console checks of C001-TC-124 run as they do
      in `test`;
    - the hang reports (`target/cli-hang/`) and the test report of the step kept as artifacts of
      each job, and the processes left after the step listed, as d052-repro did.
  - **Count rule (critic CR-113):** the count is the number of green jobs on the count commit: jobs
    whose test step ended with every test passed, so with no test at its harness timeout. It holds
    at 100. A CLI test, here, is a test that drives the CLI binary: the `cli_*` targets of
    `oxigent-it` and the CLI variants of the `nfr002_latency` smoke run.
    - A CLI test that reaches its harness timeout in any job of the count resets the count to 0. It
      is D-052 evidence with its hang report, and it shows that the fixes on the count commit
      (C001-T-146 and, since 2026-12-08, the Windows reader of step 3) did not remove the hang.
    - A red job in which a CLI test fails without a timeout also resets the count to 0, because a
      dropped input record can end in a wrong answer instead of a wait. It does not reset only when
      its hang report or test report shows a cause other than unread input; the report names that
      cause, the job neither counts nor resets, and a product or harness fault gets its defect
      (`sdd defect add --ref C001-T-139`).
    - A failing console check of C001-TC-124 resets the count to 0 too, since it is the regression
      test of D-057. It is a fault of the fix, not a return to step 2: it gets its defect
      (`sdd defect add --ref C001-T-146`), and the count restarts on a new count commit after the
      fix of that defect.
    - A red job in which only other tests fail neither counts nor resets. The report names the
      cause, and a product or harness fault gets its defect.
    - A runner fault (a job that ends before its test step ends without a failing test, for example
      a lost runner or a failed setup step) and a cancelled job neither count nor reset.
    - **External cause (Q-countedyank-01, Round 35; planner reading (c), `10-strategy.md`
      §4.11):** a job red for a cause outside the repository
      with every test passed is covered by the bullet above: it neither counts nor resets. It is
      classified, reported, recorded and fixed as in "Counted runs", bullet "External cause". When its
      cause needs a fix commit (for example a `Cargo.lock` update), that commit does not reset the
      count under "Commits during the count": the count goes on from where it was on a new count
      commit, a push after the fix that changes `d057-count.yml`.
    - After a reset by a hang or a failing CLI test, the task goes back to step 2 with that report,
      within what remains of its time box ("Time box and stop rule", "Time used"). When none
      remains, the stop rule applies: `blocked`, P-01 decides, and D-052 and D-057 stay open.
    - A count after a new fix starts at 0 on a new count commit.
  - **Commits during the count (critic CR-114):** no commit that changes `crates/`, `tools/`,
    `Cargo.toml`, `Cargo.lock` or `.github/workflows/` lands on the branch between the count commit
    and the restoring commit, except the restoring commit itself. The freeze binds every task;
    C001-T-096 commits nothing from the count commit to the 10th counted run (`handoff.md`, rule
    "Defects D-052, D-053 and D-054", bullet "C001-T-096 and C001-T-139"). A commit that breaks the
    freeze resets the count to 0, except the fix of an external cause ("Count rule", bullet
    "External cause"), which carries the count on. The count then needs a new count commit: a push after it that
    changes `d057-count.yml` (a comment line is enough), because the `paths` filter starts no run on
    the new head and a re-run repeats the old commit. Commits that change only `.sdd/` or `docs/`
    neither reset the count nor move the count commit; the re-runs still run on the count commit.
  - **Record:** the report records each job as "run ID / job" with its outcome, every hang and every
    failing CLI test with its hang report or test report, every reset with its cause, and the count
    of green jobs.
  - **Removal:** the restoring commit removes the count workflow, so no counted-run commit holds
    it. A return to step 2 after a reset in the count also removes it, in its first commit, the one
    that re-adds the reproduction workflow of step 2, so the branch holds one temporary Windows
    workflow at a time. The next closing count adds it again on a new count commit. A return from
    the counted runs finds it already removed.
- **Counted runs (N = 10; Q-cievidence-01, Round 22; critic CR-89; counted-run commit redefined by
  Q-d055-01, Round 24, and Q-d052windows-01, Round 27):**
  - The counted-run commit is the head of the branch when the count starts. That is the restoring
    commit of step 4, made after C001-T-144 is reported done and the closing count holds; after a
    return to step 2, the closing count runs again on a new count commit before the next restoring
    commit. After a reset that brought new
    commits of this task (a fix, a regression test, a review fix), it is the head after the last of
    them. Or it is the fix commit of an external cause, the count spanning both commits (bullet
    "External cause"). This task reports `done` with that commit.
  - **Counted-run rule** (Q-cievidence-01, "10 clean runs"; critic CR-111): a counted attempt is a
    new `ci` run on the counted-run commit, or a re-run of all its jobs, started after the previous
    attempt ended; a re-run of failed jobs only is never a counted attempt. An attempt counts when
    every job that runs in it is green and no CLI test reaches its harness timeout. A CLI test that
    reaches its harness timeout in any job of a counted attempt, the Linux and macOS `cli_*`
    targets and the `nfr002_latency` smoke run included, resets the count to 0 and is D-052
    evidence. Such a hang shows that the fault reproduced, so it sends C001-T-139 back to step 2,
    and its next commit restores the split (critic CR-105). Any other red leg also resets the count
    to 0, except a leg with an external cause (next bullet). The rerun rule of Q-d052blocking-01
    (Round 29) does not apply to counted runs. The rule as it stood before Round 35 is the
    consistent reading of the existing rules, not a new decision; the external-cause exception
    comes from Q-countedyank-01 with the planner readings (a) to (c) of `10-strategy.md` §4.11.
  - **External cause (Q-countedyank-01, 20-plan questions-log Round 35, extracted instruction 2;
    planner readings (a) and (b), `10-strategy.md` §4.11):**
    a red leg whose cause lies outside the repository does not reset the count, when every test
    that ran in the attempt passed and no test reached its harness timeout. Examples: a crates.io
    yank or a new advisory that turns the `deny` job red; a runner outage; a network outage of
    the runner (a download or a setup step that fails).
    - *Who classifies:* the implementer, with evidence from the job log (for example the
      `error[yanked]` line with crate and version, the advisory ID, or the runner or network
      error). The implementer reports the classification and its evidence to the conductor at
      once, before the next counted attempt starts. A case that is not clearly outside the
      repository, or in which it is not clear that every test passed, goes to P-01, and no
      counted attempt starts before the ruling.
    - *Record:* the report records the attempt as "run ID / attempt" with its cause and its
      evidence. The attempt does not count, does not reset and does not break "in a row": the
      count stays where it was.
    - *Fix:* when the cause needs a change in the repository (for example a `Cargo.lock` update
      away from a yanked version), the fix is a separate commit under this task's ID that changes
      only what the cause needs, with its own green `ci` run. That commit becomes the counted-run
      commit, and the count goes on from where it was instead of restarting from 0, spanning both
      commits; its green
      `ci` run, when it is a counted attempt, is the next one. When the fix needs more than
      `Cargo.lock` or a CI setup step (a manifest, product code or a test), the case goes to P-01
      before the fix is committed. When the cause needs no change (an outage), the next counted
      attempt runs on the same commit.
    - A failing test, a test that reaches its harness timeout and a hang still reset the count to
      0, whatever their cause; a hang of a CLI test still sends the task back to step 2.
  - The report records each counted attempt as "run ID / attempt" with its outcome, and every hang
    with its hang report (the `cli-hang-report` artifact where the job uploads one, otherwise the
    failure message in the job log). After a hang, the split stays until the task is back at step 4
    ("Windows CLI job"). For any other red leg (another failing test, or an external cause of the
    bullet above) the report names its cause; when the cause is a product or harness fault, a new defect is raised for it
    (`sdd defect add --ref C001-T-139`).
  - An attempt cancelled before its jobs end does not count and does not reset the count.
  - Every commit of the task comes before the counted runs: the regression test, the removal of the
    temporary reproduction workflow of step 2, the count workflow of the closing count, the
    restoring commit and any review fix. Any commit
    on the branch before the 10th counted run, of this task or of any other, becomes the new
    counted-run commit and starts the count again at 0, except the fix of an external cause
    (bullet "External cause"), with which the count goes on. So no other task commits to the
    branch while the count runs.

  The hangs of D-052 came within a few CI runs of each other, so 10 green attempts in a row make
  it unlikely that the fault is still there at that rate, at the cost of CI time only. P-01 chose
  this figure over 5 runs.
- **Time box and stop rule (C001-RISK-021):**
  - Time box: steps 2 and 3 together have one working day of implementer time, the reproduction
    attempts of step 2 included. It is counted from the first reproduction attempt. CI time during
    which the implementer only waits for an attempt counts as part of the day.
  - **Time used (critic CR-115):** the first reproduction attempt started at 11:11Z on 2026-12-07
    (mailbox impl-0003). P-01 set one working day at 8 h, so the box ended at 19:11Z (mailbox
    cnd-0008, "8 h, ends 20:11"). Steps 2 and 3 ended at 17:10Z with D-057 (impl-0013), so 2 h
    01 min remain.
  - **Time used on 2026-12-08 (20-plan questions-log Rounds 33 and 34):**
    - The return to step 2 after the reset of the closing count ran from 02:04Z to 03:46Z: 1 h 42
      min of the 2 h 01 min, without a named cause. The stop rule applied (1fae187; mailbox
      impl-0038).
    - **Step-2 box of Q-d052stop-02:** 8 h of implementer time, CI waits included, as above
      (mailbox cnd-0031). It started at 05:51Z with the first new reproduction attempt (8d61c24
      re-added the workflow and the extended diagnostic) and ended at 13:51Z. The reading at the
      lost read came at 13:09Z, after 7 h 18 min (impl-0049). The box ended before P-01 had
      answered, so the stop rule applied (63364e5; impl-0050).
    - **Step-3 box of Q-d052fix-01:** 2 working days, 16 h of implementer time, for step 3 (mailbox
      cnd-0039, cnd-0040). It counts from the first step-3 commit, 2334c95 at 14:20Z on 2026-12-08,
      which re-added the reproduction workflow and the diagnostic (impl-0052). CI waits count as
      above. The closing count is outside the box: it costs CI time, about one working day
      (Q-d052fix-01). Step 3 ends with the step-3 end commit, which removes the workflow and the
      diagnostic. If the box ends first, the stop rule applies.
  - **Use of the remainder:** every return to step 2 after the D-057 fix drew on those 2 h 01 min.
    Since the step-3 box, a return draws on what remains of that box when step 3 ends, under the
    same rules. A return is a reset of the closing count by a hang or a failing CLI test ("Closing
    count"), a hang in a
    counted attempt ("Counted runs"), or a hang on a commit with C001-T-146's runner change in any
    other job ("A hang while C001-T-140 to C001-T-144 run"). The clock runs from the first action of
    the return, the reading of the hang report included, and counts as above (CI waits count). It
    stops when that step 3 ends with a fix committed (then a new closing count on a new count
    commit) or with an outside-cause defect. A later return uses what the earlier ones left. When
    the remainder is used without a named cause, the stop rule applies.
  - Stop rule: when the day, or a later box that P-01 set, ends without a named cause, whether or
    not the hang reproduced, the task stops at a commit boundary. The same holds when the step-3
    box ends before the step-3 end commit, that is without the fix committed and its regression
    test green on the three platforms. The implementer keeps step 1 and the Windows CLI job, which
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
  `10-strategy.md` §6. The counted runs cost CI time, not implementer time. D-057 keeps L: the fix
  is C001-T-145 and C001-T-146, and the count workflow of the closing count reuses the step 2
  workflow; the 100 jobs cost CI time. Since Q-d057count-01 (Round 31) each job runs the full
  Windows test step under load, as d052-repro did, where an attempt of 10 such jobs took about
  45 min (mailbox impl-0011). Ten attempts, one at a time, make the count about one working day of
  CI time before the restoring commit. The implementer only starts and records the attempts, so
  the estimate stays L.
  - **Above the L cap since 2026-12-08:** P-01 set two more time boxes for this task: 8 h for step
    2 (Q-d052stop-02) and 2 working days for step 3 (Q-d052fix-01). They add up to 3 working days
    of implementer time on top of the 1¾ days above, which is more than the 2 days of the sizing
    rule (`10-strategy.md` §6). The task is not split, because P-01 placed both boxes in it and
    the work runs under its ID. The estimate stays L in the totals. The 3 days are added to the
    calendar of C001-M-07 outside the sum of the estimates (`10-strategy.md` §4.10 and §6;
    `40-work-breakdown.md`).
- **Requirements:** C001-REQ-0819 and C001-REQ-1215 are the requirements of the two hanging
  scenarios, built by C001-T-086 and C001-T-085; this task lists them because a CLI-side fix
  changes their code path. C001-NFR-015 is the Windows leg of the CI matrix. C001-REQ-1243,
  C001-REQ-1244 and C001-REQ-1245 (the type-ahead queue, the discard before a prompt and the
  answer never sent as a message, built by C001-T-083 to C001-T-085 and C001-T-106) are listed
  since step 3: the Windows reader of C001-ADR-015 and the read-ahead on a pipe
  (Q-minttyahead-01) change how their lines are read on Windows.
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
| add | temporary reproduction workflow under `.github/workflows/` (step 2) | Repeats the full Windows test step as `test` ran it before the split: `cargo test --workspace --all-targets --no-fail-fast` with the features of `test`, from PowerShell, with the default number of test threads, `cli_*` targets included. It keeps the hang reports and the test report of each attempt as artifacts. Identical parallel jobs (a matrix) are allowed. Trigger (critic CR-107, CR-110; the route of f4e23e7): `push` to the milestone branch, with `paths` limited to the workflow file itself, because a workflow that is not on the default branch cannot be dispatched (C001-T-096, "Oracle route"). New attempts come from a re-run of its run or from a push that changes the file; no pull request, other push or schedule starts it. Removed in a commit of this task when step 3 ends, in every way it ends (the fix committed, an outside-cause defect raised, or a stop at the time box); re-added on a return to step 2 (a hang after a fix or during the count) and removed again when that step 3 ends. No counted-run commit holds it. File `.github/workflows/d052-repro.yml`, with the extended console-mode diagnostic (mode and input events waiting) in `crates/oxigent-cli/src/input.rs`, `terminal/mod.rs` and `terminal/windows.rs`. On 2026-12-08 it was re-added in 8d61c24 for the step-2 box and removed by the stop rule in 63364e5. It was re-added in 2334c95, the first step-3 commit (mailbox cnd-0040), to run the type-ahead regression test looped under CPU load. The step-3 end commit removes it with the diagnostic (mailbox cnd-0039) |
| modify | the code at fault, once found (step 3) | In the CLI app (`crates/oxigent-cli/src/`) or in the harness (`crates/oxigent-it/src/cli/`); named in the report with the evidence that points to it. For D-057 the fix lies in the process runner and is built by C001-T-146 (and C001-T-145), not under this task's ID (Intent, "D-057, the cause found"). For the lost wake-up of the Windows console read (impl-0049), the fix is the CLI's Windows reader, under this task's ID: the next five rows (Intent, "The Windows reader"; C001-ADR-015) |
| modify | `crates/oxigent-cli/src/input.rs` › `LineReader::stdin` and its read mode (step 3; C001-ADR-015 rules 2, 3 and 9) | The read mode is chosen at the start (Q-minttyahead-01). For a Windows console it is the on-request mode: the reader thread reads only while the conversation or a prompt asks for a line, through the key-event reader of the next row (3ee77fc). The ask-one-line protocol of C001-T-100 stays as it is. For every other standard input (a pipe or a file, Git Bash's mintty included) it is the read-ahead mode: lines are read as they arrive, as on Linux and macOS, into the type-ahead queue, so the prompt's discard drops them with the ERR-CLI-009 count (C001-REQ-1243, C001-REQ-1244; mailbox cnd-0043; 287a7ac). Unit test `read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt` on every platform |
| modify | `crates/oxigent-cli/src/terminal/windows.rs` › `ConsoleLines` (step 3; C001-ADR-015 rules 4, 6, 7, 8 and 10) | No blocking line-mode read stays pending. On the reader thread the reader polls `number_of_console_input_events` about every 10 ms. Once an event exists, it takes events one at a time with `read_single_input_event`, so a line's later keys stay in the console buffer for the next read and for the discard of C001-T-083, which is unchanged. It echoes to `CONOUT$`. The console mode is never changed, so Ctrl+C stays a `CTRL_C_EVENT`. It uses only the safe API of the pinned `crossterm_winapi` 0.9.1: no new crate, no new feature and no `unsafe` code (C001-CON-16, C001-ADR-015). Built in 3ee77fc |
| add | `crates/oxigent-cli/src/terminal/line_editor.rs` › `LineEditor` (step 3; C001-ADR-015 rule 5) | A line editor that builds the line from key events and works on every platform, by the key rules of C001-IF-004, "Line reading on a Windows console": repeat count; Alt+numpad characters on the Alt release (1c648ba); surrogate pairs, with a lone half dropped; Backspace and Ctrl+H; Ctrl+Z as a line's first character, then Enter, as the end of input; Enter or Ctrl+M ends the line; no line-length limit (C001-ADR-015 rule 5). Control characters U+0000 to U+001F except Tab, and U+007F to U+009F (DEL and the C1 range; mailbox cnd-0044), add nothing and are not echoed. Unit tests of each rule, the DEL and C1 range included. Module declared in `terminal/mod.rs`. Built in 3ee77fc and 1c648ba; the DEL and C1 filter in 0dbfa81 |
| modify | `crates/oxigent-it/tests/cli_session_line.rs` › `cli_session_line_type_ahead_then_end_of_input_d052` (step 3) | The regression test of the lost read, in the order of the hang: input typed before the first read, then the end of input (Ctrl+Z, Enter) right after the answer. 25 runs per test on the three platforms, and looped under CPU load in the reproduction workflow while it exists (mailbox cnd-0039, cnd-0040; 3ee77fc) |
| modify | `docs/parity-notes.md` and `docs/dependencies.md` (step 3) | `docs/parity-notes.md`, section "C001-CAP-12 — CLI app", row C001-IF-004 "Terminal input": the console editing extras that the Windows reader no longer offers (arrow-key line editing, F7 history, Insert/overtype), Q-adr010-01 (3ee77fc). `docs/dependencies.md`: a section for C001-ADR-015 that records the calls of the pinned `crossterm_winapi` 0.9.1 the reader uses (its rule 10), with no new crate or feature |
| add | `.github/workflows/d057-count.yml` (closing count) | Temporary workflow of the closing count (Intent, "Closing count"; Q-d057count-01): `push` to the milestone branch with `paths` limited to this file, the push's head being the count commit; a matrix of 10 identical `windows-latest` jobs, each the job of d052-repro 47854825460 / 1 without its console-mode diagnostic: the setup of the Windows leg of `test` with the console-check helper build of C001-ADR-014, then one `shell: pwsh` step that sets the CPU load of d052-repro and runs `cargo test --workspace --all-targets --no-fail-fast` with the features of `test` and the default number of test threads, `cli_*` targets included; it keeps `target/cli-hang/` and the test report as artifacts and lists the processes left after the step. A later push that changes only this file (a comment line) makes a new count commit after a reset |
| delete | `.github/workflows/d057-count.yml` (step 4, the restoring commit; or the first commit of a return to step 2) | Removed in the restoring commit, so no counted-run commit holds it; also removed in the first commit of a return to step 2 after a reset in the count, and added again by the next closing count |
| modify | `.github/workflows/ci.yml` › job `test`, Windows step (step 4, the restoring commit) | Back to the command of a48f47a: every test target, the `cli_*` targets of `oxigent-it` included, with `--no-fail-fast` and the `cli-hang-report` upload |
| delete | `.github/workflows/ci.yml` › job `test-windows-cli` (step 4, the restoring commit) | Removed together with the restore of the row above |
| modify | `Cargo.lock` › `serde`, `serde_core`, `serde_derive` (after the `done` report) | 1.0.229, yanked on crates.io between counted runs 9 and 10, to 1.0.230; nothing else changes (`cargo update -p serde`). The fix of the external cause of run 10, a separate commit with its own green `ci` (48185019326), as P-01's waiver states (Q-countedyank-01; mailbox cnd-0055; Intent, "Outcome"). Built in 55881ad |

## Preconditions

- C001-T-077, C001-T-085, C001-T-086, C001-T-088 and C001-T-137 done (step 1 to step 3).
- The Windows CLI job and steps 2 and 3 run now, before C001-T-140 starts. This is case (b) of
  Q-t139early-01, which applies since Q-d052recur-01 (Round 26). Step 1 is built (a48f47a). Its
  Linux and macOS evidence comes in run R, and a failure there is case (a) of Q-t139early-01.
- For step 4 and the `done` report only: C001-T-144 reported done (the edge C001-T-144 →
  C001-T-139), also when the cause was fixed earlier; for the counted runs, step 3 ended with the
  cause fixed.
- For the closing count, step 4 and the `done` report (D-057): C001-T-145 and C001-T-146 reported
  done (the edge C001-T-146 → C001-T-139), and this plan revision approved at G3. The task is
  `in-progress` now, in step 3 of the Windows reader (Intent, "Status").
- No new crate (`handoff.md`, rule "No `unsafe` code"): the process state comes from the
  `portable-pty` child handle and the standard library.
- For step 3 of the Windows reader: P-01's answers Q-d052fix-01 and Q-adr010-01 (mailbox cnd-0039,
  cnd-0040) and C001-IF-004, "Line reading on a Windows console", as approved at G2 on 2026-12-08.
  C001-ADR-015 records the reader; the reader uses only the safe API of the pinned
  `crossterm_winapi` 0.9.1.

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

     The reading of 2026-12-08 (impl-0049) fits none of these. The CLI's pending console read was
     not woken while key events waited in the console buffer (Intent, "The Windows reader").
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
   - Commit the fix at once under this task's ID; then, only when C001-T-144 is not yet done, set
     the task `blocked` ("waits for C001-T-144 (step 4)"). `test-windows-cli` keeps running the `cli_*` targets through
     C001-T-140 to C001-T-144. A hang there after the fix sends the task back to step 2 (Intent, "A
     hang while C001-T-140 to C001-T-144 run").
   - When the time box ends first, follow the stop rule of the Intent.
   - **D-057 (ended this way on 2026-12-07):** the cause lies in the process runner, so step 5
     applied and P-01 ruled an in-repo fix (Intent, "D-057, the cause found"). The fix and its
     regression tests are C001-T-146 (with C001-T-145), not a commit of this task.
   - **The Windows reader (since 2026-12-08; Q-d052fix-01, Q-adr010-01, Q-minttyahead-01;
     C001-ADR-015):** the reading at the lost read names the CLI's console read (Intent, "The
     Windows reader"). Step 3 runs within its 2-day box ("Time box and stop rule"):
     1. First step-3 commit: re-add the reproduction workflow and the extended diagnostic
        (2334c95). The box counts from it.
     2. Rebuild the Windows console reader on polled key events and the line editor (Targets,
        `input.rs`, `terminal/windows.rs`, `terminal/line_editor.rs`; 3ee77fc, 1c648ba). Read
        ahead when standard input is no console (287a7ac). Filter DEL and the C1 range, with its
        unit test (mailbox cnd-0044).
     3. Add the type-ahead regression test (Targets, `cli_session_line.rs`). Run it 25 times per
        test on the three platforms, and loop it under CPU load in the reproduction workflow, as
        part of the full Windows test step. A hang with the new reader in that loop goes into the
        report as a step-2 reading.
     4. Keep the existing CLI scenarios green on Linux, macOS and Windows; they are the guard of
        echo, Ctrl+Z, Ctrl+C and the discard of C001-T-083.
     5. Record the dropped editor extras in `docs/parity-notes.md` and the C001-ADR-015 section in
        `docs/dependencies.md`.
     6. If the fix turns out to need a new crate, a new `crossterm_winapi` feature, a console-mode
        change or `unsafe` code, stop and ask: that goes to P-01 (mailbox cnd-0040).
     7. Step-3 end commit: remove the reproduction workflow and the diagnostic (mailbox cnd-0039).
        The closing count of step 4 follows on a count commit that holds it.
4. **Closing count, restore and counted runs.**
   - **Closing count (D-057):** after C001-T-146 and C001-T-144 are reported done, and since
     2026-12-08 after the step-3 end commit, push the count
     workflow of the Targets; the head of that push is the count commit. Run its attempts, one at a
     time, each a re-run of all its jobs, until 100 green jobs count under the count rule (Intent,
     "Closing count"). A hang, or a failing CLI test with no cause other than unread input shown,
     resets the count and sends the task back to step 2, within what remains of the step-3 box
     (Intent, "Time box and stop rule"); that return removes the count workflow in its first
     commit. A commit that breaks the freeze resets the count; push a change to the count workflow
     (a comment line) to start it again on a new count commit.
   - After C001-T-144 is reported done, with the cause fixed, the closing count held and every other
     commit of the task made (fix, regression test, removal of the reproduction workflow, review
     fixes), make the restoring commit of the Targets. It brings the `cli_*` targets back into the
     Windows step of `test`, removes `test-windows-cli` and the count workflow.
   - Then start one counted attempt of `ci` on the counted-run commit at a time (a new run or a
     re-run of all jobs, never of failed jobs only), each after the previous one ended, until 10
     attempts in a row count (Intent, "Counted runs", counted-run rule). Record each attempt as
     "run ID / attempt" with its outcome.
   - A CLI test that reaches its harness timeout in any job resets the count and sends the task
     back to step 2 with its report; the next commit of the task restores the split of step 1
     until it is back here (Intent, "Windows CLI job"). A rerun of a hung attempt does not save
     the count. Any other red leg resets the count; name its cause in the report and raise a
     defect when it is a product or harness fault. Any new commit on the branch restarts the count
     on that commit. The exception is a red leg with an external cause and every test passed: it
     neither counts nor resets, and its fix commit, if one is needed, carries the count on
     (Intent, "Counted runs", bullet "External cause").
5. **Outside cause (used once: D-057).** When the reports point to a cause outside the repository
   (for example the ConPTY of the runner image or the GitHub runner itself), raise a defect that
   names it, with the reports as evidence (`sdd defect add --ref C001-T-139`), and stop there. P-01
   rules how CI treats it: whether `test-windows-cli` stays, whether the restoring commit and
   counted runs follow, and how C001-DOD-030 is evidenced. This task then does what the ruling says.
   - D-057 was raised this way (impl-0013). P-01 ruled "Fix in repo: revise spec" (cnd-0014): the
     cause is removed in the repository by C001-T-145 and C001-T-146, `test-windows-cli` stays until
     the closing count holds, and the restoring commit and the 10 counted runs follow as in step 4.
     So the task ends the first way of "Done when" (the cause fixed), not by an outside-cause
     ruling, and it resumes at step 4 after C001-T-146.
   - If C001-T-146 stops under the outcome rule of C001-ADR-013 (rule 7), this task stays `blocked`
     until P-01's decision on the fallback, and then follows it.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_permission`
- `cargo test -p oxigent-cli line_editor`
- `cargo test -p oxigent-cli read_ahead`
- `cargo test -p oxigent-it --test cli_session_line type_ahead`
- `cargo clippy --workspace --all-targets -- -D warnings` on Windows (the reader code is `#[cfg(windows)]`)
- The Windows legs of `test` and `test-windows-no-gitbash` run with `--no-fail-fast`. A run with one deliberately failing test (a temporary commit, reverted) showed the later test binaries ran and the step failed
- On the `ci` run of the first commit, the Windows step of `test` names the `cli_*` targets it leaves out, prints the list of the every-target check (every lib, bin, integration-test, example and bench target of `cargo test --workspace --all-targets`) and that check passes, and `test-windows-cli` runs every `cli_*` target from PowerShell without blocking the run
- Every reproduction attempt of step 2 is in the report as "run ID / attempt", with its outcome and its hang report, and so is every hung attempt of `test-windows-cli`
- The closing count: 100 green jobs of the count workflow (the full Windows test step under CPU load) on the count commit under the count rule, each recorded as "run ID / job", with every reset and its cause
- On the restoring commit, the Windows step of `test` runs the `cli_*` targets again, and `test-windows-cli` and the count workflow are gone
- 10 counted runs in a row on the counted-run commit (step 4), each recorded as "run ID / attempt" in the report, with every reset and its cause

## Done when

- [ ] A test that times out in the harness writes the hang report of the Targets on every timeout path, proved by the three self-tests of step 1 on Linux and macOS (run R) and on Windows
- [ ] Both Windows test steps run with `--no-fail-fast` and upload `cli-hang-report` on failure; a failing test still fails the step
- [ ] From the first commit until the restoring commit, `test-windows-cli` ran the `cli_*` targets of `oxigent-it`, every test target of the workspace ran in it or in the Windows step of `test`, and no test was marked ignored
- [ ] The temporary reproduction workflow of step 2 ran only on a push to the milestone branch that changed its own file (`paths` limited to that file) or on a re-run of such a run, and was removed when step 3 ended (after a stop too), so no counted-run commit holds it
- [ ] One of these holds:
  - the cause is named in the report with its evidence (the readings of step 2 confirmed or ruled out) and fixed in the module at fault, with a regression test where the cause allows one (for D-057: C001-T-146 and C001-T-145 done, with C001-TC-124 as the regression tests; for the lost console read: the Windows reader of step 3, with the type-ahead regression test); for D-057, the closing count holds: 100 green jobs of the count workflow, each running the full Windows test step under CPU load, on the count commit under the count rule, before the restoring commit (Q-winconsole-02, Q-d057count-01); the restoring commit brought the `cli_*` targets back into the Windows step of `test` and removed `test-windows-cli`; and 10 counted runs in a row on the counted-run commit (Intent, "Counted runs"; Q-cievidence-01, Q-d055-01, Q-d052windows-01) count under the counted-run rule: each a new run or a re-run of all jobs, with every job green, both Windows legs included, and no CLI test reaching its harness timeout, each recorded as "run ID / attempt";
  - a defect names a cause outside the repository, with the hang reports as evidence (step 5), P-01 has ruled how CI treats it, and CI follows that ruling
- [ ] The Windows reader of step 3 (C001-ADR-015) is committed under this task's ID. Its unit tests (`line_editor`, the DEL and C1 range included, and the read-ahead on a pipe) and the type-ahead regression test `cli_session_line_type_ahead_then_end_of_input_d052` pass on Linux, macOS and Windows. The existing CLI scenarios pass on the three platforms. No crate, `crossterm_winapi` feature, console-mode change or `unsafe` code was added. The dropped editor extras are in `docs/parity-notes.md` and the C001-ADR-015 section is in `docs/dependencies.md`
- [ ] The step-2 and step-3 time boxes are in the report with their time used (Q-d052stop-02: 05:51Z to 13:51Z on 2026-12-08; Q-d052fix-01: from 2334c95), and the step-3 end commit removed the reproduction workflow and its diagnostic before the count commit
- [ ] Every reset of the count is in the report with its cause, and each product or harness fault among them has its defect
- [ ] C001-TS-0823 and C001-TS-1237 pass on the three platforms (on Windows in the counted runs, or as P-01's ruling of step 5 states)
- [ ] Progress reported. The conductor closes D-052 and D-057 together when this task is done after the D-057 fix: D-057 as fixed in the repository by C001-T-145 and C001-T-146 and confirmed by the closing count, D-052 as fixed by the same commits and the Windows reader of step 3 with the 10 counted runs; each resolution names the commits of C001-T-146 (for D-052 also the step-3 commits of this task), the count commit with its 100 jobs and the counted-run commit with its 10 attempts (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", "Closing rule"). The stop rule of the Intent leaves the task `blocked` and both defects open
