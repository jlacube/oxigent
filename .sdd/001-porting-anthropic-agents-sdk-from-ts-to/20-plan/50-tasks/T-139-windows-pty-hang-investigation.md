---
id: "C001-T-139"
title: "Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: blocked
depends_on: [C001-T-077, C001-T-085, C001-T-086, C001-T-088, C001-T-137]
implements: [C001-REQ-0819, C001-REQ-1215, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-0823, C001-TS-1237]
components: [C001-COMP-015]
risk_refs: [C001-RISK-021, C001-RISK-027]
estimate: M
report: { commit: null, completed_at: null, notes: "blocked: D-055: step 4 counted runs need green Windows legs; test leg fails only on args.rs help synopsis (PR run 47743954713, --no-fail-fast); step 1 a48f47a done; step 2 not reproduced in 60 iterations (runs 47743950464, 47745963084); loop removed (last commit)" }
---

# C001-T-139 — Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)

## Intent

On `windows-latest`, CLI tests that drive the binary through the pseudo-terminal harness hang now
and then until their 90 s timeout: C001-TS-0823 (`cli_trust.rs`, C001-T-086), waiting for
"One done." with empty standard output, and C001-TS-1237 (`cli_permission.rs`, C001-T-085), the
CLI not exiting after the second answer (D-052 in `change.md` names the CI runs). Both pass on a rerun and
locally, and the cause is unknown: the CLI or the harness. A failing test binary also stops the
Windows test step, so the later binaries leave no Windows evidence in that run. This task makes a
hang leave enough evidence to name its cause, finds and fixes the cause, and lets the Windows test
steps run every test binary after a failure.

- **Decisions:** Q-d052-01 (20-plan questions-log Round 21, "Investigation task"). No retry of a
  failed test is added (option 2 was not chosen), so a hang still fails the run. Q-cievidence-01
  (Round 22, "10 runs") fixes the number of counted runs. Q-d052repro-01 (Round 23, "Done, close
  as not reproduced") decides the outcome when the hang does not reproduce (below).
- **Placement:** early in C001-M-07 (`handoff.md`), after C001-T-093 and C001-T-094, which are
  already started: the Windows evidence of every later task depends on a test step that runs to
  its end. The CLI tasks C001-T-142, C001-T-143 and C001-T-144 depend on this task, because their
  scenarios run in the same harness on Windows. C001-T-096 is started too (edd6dfe); its remaining
  work and its operator runs need the real API and the operator, not the Windows test step, so it
  may finish before or after this task (`handoff.md`, rule "Defects D-052, D-053 and D-054").
- **Scenarios:** C001-TS-0823 and C001-TS-1237 keep their tests in the files of C001-T-086 and
  C001-T-085, which are done. This task runs them as the reproduction and regression targets of
  D-052; it changes their wording only if the cause lies in the test itself.
- **Counted runs (N = 10; Q-cievidence-01, 20-plan questions-log Round 22, "10 runs"; critic
  CR-89):**
  - A counted run is one workflow run attempt of `ci` on the task's last commit (the commit
    reported with `done`), started after the previous attempt ended. A rerun of a run is a new
    attempt. The report records each one as "run ID / attempt".
  - An attempt counts when both Windows legs (the Windows leg of `test` and
    `test-windows-no-gitbash`) are green, with no CLI test reaching its timeout.
  - A hang in a Windows leg resets the count to 0 and sends the task back to step 2 with its hang
    report.
  - Any other red Windows leg (another failing test, a runner fault) also resets the count to 0.
    The report names its cause; when the cause is a product or harness fault, a new defect is
    raised for it (`sdd defect add --ref C001-T-139`).
  - An attempt cancelled before its Windows legs end does not count and does not reset the
    count.
  - Every commit of the task comes before the counted runs: the regression test, the removal of
    the temporary loop step of step 2 and any review fix. A later commit makes it the task's last
    commit and starts the count again at 0.

  The hangs of D-052 came within a few CI runs of each other, so 10 green attempts in a row make
  it unlikely that the fault is still there at that rate, at the cost of CI time only. P-01 chose
  this figure over 5 runs.
- **Hang not reproduced (Q-d052repro-01, 20-plan questions-log Round 23, "Done, close as not
  reproduced"):** when the 60 loop iterations of step 2 give no hang, the task does not stay open.
  It is done with the hang report of step 1, `--no-fail-fast` on both Windows test steps and 10
  counted runs on its last commit. The report records "not reproduced", and the conductor closes
  D-052 as "not reproduced". A hang in a counted run means the fault did reproduce: the count
  resets and the task goes back to step 2 with that report. A hang after the task is done reopens
  D-052 with its hang report (trigger of C001-RISK-021).
- **Size:** M. The report machinery and the CI steps are half a day; the search is open-ended, so
  the task is time-boxed: when the hang has reproduced and the task has used its day without a
  named cause, the implementer keeps step 1 and its CI changes (they protect the later tasks),
  reports the task `blocked` with the hang reports gathered, and P-01 decides the next step
  (C001-RISK-021). A hang that does not reproduce follows the "Hang not reproduced" rule instead.
  The counted runs cost CI time, not implementer time.
- **Requirements:** C001-REQ-0819 and C001-REQ-1215 are the requirements of the two hanging
  scenarios, built by C001-T-086 and C001-T-085; this task lists them because a CLI-side fix
  changes their code path. C001-NFR-015 is the Windows leg of the CI matrix.
- **DoD:** C001-DOD-030 (the CI matrix passes 100 % of tests on Windows).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/src/cli/pty.rs` › `wait_for`, `wait_for_line` (both through their private helper `wait_for_end`), `wait_timeout` (timeout paths) | On a timeout, hand the hang report its part before the error is returned: the output read so far (raw bytes, escaped, and the text with the ConPTY sequences removed), whether the stream had ended, the marker waited for and the time waited; from `wait_timeout`, the child's process ID and its state from a non-blocking wait (running, or the exit status) before the child is killed |
| modify | `crates/oxigent-it/src/cli/harness.rs` › `wait_for_stdout`, `wait_for_line`, `wait_for_stderr`, `wait` (every timeout path: the terminal, the `pty` capture collector and the pipes) | On every timeout, write a hang report before the error is returned: the parts of the `pty.rs` row, standard output captured so far, the child's process ID and state, and the time of each harness action of the run (spawn, every write with its bytes, every marker seen) relative to the spawn. `wait` covers the exit wait through `pty.rs` › `wait_timeout` that the C001-TS-1237 hang went through; `wait_for_stdout` covers the capture-collector wait of C001-TS-0823 |
| modify | `crates/oxigent-it/src/cli/harness.rs` › run and process types | Keep the action log that the hang report reads; give the report the request log of the run's mock Messages API (below); write the report to the failure message and to `target/cli-hang/<test name>.txt` |
| modify | `crates/oxigent-it/src/mock_api/mod.rs` › request log | Each received request with its arrival time, and whether and when a response was sent or is still held, readable by the harness during a run |
| modify | `.github/workflows/ci.yml` › job `test`, step "cargo test --workspace --all-targets (Windows, from PowerShell)" | `--no-fail-fast` added to its `cargo test` command, so one failing test binary no longer stops the later ones; the step still fails when any test failed |
| modify | `.github/workflows/ci.yml` › job `test-windows-no-gitbash`, step "Run the nogitbash_ groups" | The command becomes `python scripts/ci/run_filtered_tests.py nogitbash_ --workspace --no-fail-fast`: the script passes its extra arguments to `cargo test` before `--` (`scripts/ci/run_filtered_tests.py`, `cmd = ["cargo", "test", *extra, "--", name_filter]`), and it still returns the failing exit status |
| modify | `.github/workflows/ci.yml` › Windows legs of `test` and `test-windows-no-gitbash` | On failure, upload `target/cli-hang/` as the artifact `cli-hang-report` |
| modify | the code at fault, once found (step 3) | In the CLI app (`crates/oxigent-cli/src/`) or in the harness (`crates/oxigent-it/src/cli/`); named in the report with the evidence that points to it |

## Preconditions

- C001-T-077, C001-T-085, C001-T-086, C001-T-088 and C001-T-137 done.
- No new crate (`handoff.md`, rule "No `unsafe` code"): the process state comes from the
  `portable-pty` child handle and the standard library.

## Step outline (no production code)

1. **Evidence on a hang.** Build the hang report of the Targets and the `--no-fail-fast` and
   artifact steps. Prove the report with self-tests in `crates/oxigent-it/tests/cli_harness.rs`,
   one per kind of timeout, each with a short timeout:
   - a marker wait on the terminal (`wait_for_stderr`) in a run whose script holds back the mock's
     answer: the report names the held request, the last harness write and a running child;
   - a marker wait on the captured standard output (`wait_for_stdout` in the `pty` capture mode),
     the same run: the report holds the captured standard output so far;
   - an exit wait (`wait`) on a child that does not exit: the report gives the child's state from
     the non-blocking wait taken before the kill.
2. **Reproduce.** Run the two test binaries in a loop on the Windows runner (a dispatched run of a
   temporary loop step, 30 iterations of `cli_trust` and `cli_permission`, removed before the
   counted runs of step 4) until at least one hang report exists, or 30 iterations pass. Check each of these
   readings against the report, and record which ones it confirms or rules out:
   - the CLI never sent the next model request, or the mock still holds or never sent its answer
     (mock request log);
   - the harness wrote an answer before the prompt it answers had been shown in full, so the
     CLI's discard of typed-ahead input before a prompt (C001-REQ-1244) took the answer (action
     log against the transcript);
   - the harness stopped reading the ConPTY output while it waited, so the child blocked on a
     full output pipe (child running, transcript stalled mid-line);
   - the child exited and the harness missed its exit (non-blocking wait reports an exit status).

   When 30 iterations pass without a hang, keep the loop in a second dispatched run of 30. When
   that run also passes (60 iterations without a hang), record "not reproduced" in the report,
   remove the loop step, and go to step 4 with the report machinery in place; the task then ends
   by the "Hang not reproduced" rule of the Intent (Q-d052repro-01). Remove the loop step in every
   case before step 4, so that the counted runs run on the task's last commit.
3. **Fix.** Fix the cause in the module at fault: in the CLI app when it shows a CLI fault
   against C001-IF-004, or in the harness when the harness breaks a CAP-12 test-setup rule. A
   fault that a requirement does not cover is a spec defect (`sdd defect add`), not a silent
   change. Add a regression test that forces the order or timing that caused the hang, where the
   cause allows one (for example an answer written right after the prompt's first line), and
   run it on the three platforms.
4. **Counted runs.** With every commit of the task made (fix and regression test when there are
   any, loop step removed, review fixes), start one attempt of `ci` on the task's last commit at a
   time, each after the previous one ended, until 10 attempts in a row count (Intent, "Counted
   runs"). Record each attempt as "run ID / attempt" with its outcome. A hang resets the count and
   sends the task back to step 2 with its report. Any other red Windows leg resets the count; name
   its cause in the report and raise a defect when it is a product or harness fault. A new commit
   restarts the count on that commit.
5. **Outside cause.** When the reports point to a cause outside the repository (for example the
   ConPTY of the runner image or the GitHub runner itself), raise a defect that names it with the
   reports as evidence (`sdd defect add --ref C001-T-139`) and stop there: P-01 decides how CI
   treats it.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_permission`
- The Windows legs of `test` and `test-windows-no-gitbash` run with `--no-fail-fast`; a run with one deliberately failing test (a temporary commit, reverted) shows the later test binaries ran and the step failed
- 10 counted runs in a row on the task's last commit (step 4), each recorded as "run ID / attempt" in the report, with every reset and its cause

## Done when

- [ ] A test that times out in the harness writes the hang report of the Targets on every timeout path, proved by the three self-tests of step 1 (terminal marker, captured standard output marker, exit) on Linux, macOS and Windows
- [ ] Both Windows test steps run with `--no-fail-fast` and upload `cli-hang-report` on failure; a failing test still fails the step
- [ ] The temporary loop step of step 2 is removed before the counted runs
- [ ] One of these holds:
  - the cause is named in the report with its evidence, fixed in the module at fault with a regression test where the cause allows one, and 10 counted runs in a row on the task's last commit (Intent, "Counted runs"; Q-cievidence-01) have both Windows legs green, each recorded as "run ID / attempt";
  - the hang did not reproduce in the 60 loop iterations of step 2, the report says "not reproduced", and 10 counted runs in a row on the task's last commit have both Windows legs green, each recorded as "run ID / attempt" (Q-d052repro-01);
  - a defect names a cause outside the repository with the hang reports as evidence (step 5)
- [ ] Every reset of the count is in the report with its cause, and each product or harness fault among them has its defect
- [ ] C001-TS-0823 and C001-TS-1237 pass on the three platforms
- [ ] Progress reported; the conductor closes D-052 when this task is done, as fixed or as "not reproduced" (`handoff.md`, rule "Defects D-052, D-053 and D-054")
