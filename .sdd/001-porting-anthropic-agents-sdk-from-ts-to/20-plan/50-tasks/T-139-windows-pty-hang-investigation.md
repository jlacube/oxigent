---
id: "C001-T-139"
title: "Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-077, C001-T-085, C001-T-086, C001-T-088, C001-T-137]
implements: [C001-REQ-0819, C001-REQ-1215, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-0823, C001-TS-1237]
components: [C001-COMP-015]
risk_refs: [C001-RISK-021, C001-RISK-027]
estimate: M
report: { commit: null, completed_at: null, notes: null }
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
  (Round 22, "10 runs") fixes the number of clean runs.
- **Placement:** early in C001-M-07 (`handoff.md`), after C001-T-093 and C001-T-094, which are
  already started: the Windows evidence of every later task depends on a test step that runs to
  its end. The CLI tasks C001-T-142, C001-T-143 and C001-T-144 depend on this task, because their
  scenarios run in the same harness on Windows.
- **Scenarios:** C001-TS-0823 and C001-TS-1237 keep their tests in the files of C001-T-086 and
  C001-T-085, which are done. This task runs them as the reproduction and regression targets of
  D-052; it changes their wording only if the cause lies in the test itself.
- **Number of clean runs (N = 10; Q-cievidence-01, 20-plan questions-log Round 22, "10 runs"):**
  the cause counts as fixed when 10 consecutive CI runs on the fix commit have green Windows legs
  (the Windows leg of `test` and `test-windows-no-gitbash`) with no CLI test reaching its timeout.
  The hangs of D-052 came within a few CI runs of each other, so 10 clean runs in a row make it
  unlikely that the fault is still there at that rate, at the cost of CI time only. P-01 chose
  this figure over 5 runs.
- **Size:** M. The report machinery and the CI steps are half a day; the search is open-ended, so
  the task is time-boxed: when it has used its day without a named cause, the implementer keeps
  step 1 and its CI changes (they protect the later tasks), reports the task `blocked` with the
  hang reports gathered, and P-01 decides the next step (C001-RISK-021).
- **Requirements:** C001-REQ-0819 and C001-REQ-1215 are the requirements of the two hanging
  scenarios, built by C001-T-086 and C001-T-085; this task lists them because a CLI-side fix
  changes their code path. C001-NFR-015 is the Windows leg of the CI matrix.
- **DoD:** C001-DOD-030 (the CI matrix passes 100 % of tests on Windows).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/src/cli/pty.rs` › `wait_for`, `wait_for_line`, `wait_for_end` (timeout paths) | On a timeout, write a hang report before the error is returned: the transcript read so far (raw bytes, escaped, and the text with the ConPTY sequences removed), standard output captured so far, the child's process ID and its state from a non-blocking wait (running, or the exit status), the marker waited for, and the time of each harness action of the run (spawn, every write with its bytes, every marker seen) relative to the spawn |
| modify | `crates/oxigent-it/src/cli/harness.rs` › run and process types | Keep the action log that the hang report reads; give the report the request log of the run's mock Messages API (below); write the report to the failure message and to `target/cli-hang/<test name>.txt` |
| modify | `crates/oxigent-it/src/mock_api/mod.rs` › request log | Each received request with its arrival time, and whether and when a response was sent or is still held, readable by the harness during a run |
| modify | `.github/workflows/ci.yml` › job `test`, step "cargo test --workspace --all-targets (Windows, from PowerShell)"; job `test-windows-no-gitbash`, its `cargo test --workspace --all-targets` step | `--no-fail-fast` added, so one failing test binary no longer stops the later ones; the step still fails when any test failed |
| modify | `.github/workflows/ci.yml` › Windows legs of `test` and `test-windows-no-gitbash` | On failure, upload `target/cli-hang/` as the artifact `cli-hang-report` |
| modify | the code at fault, once found (step 3) | In the CLI app (`crates/oxigent-cli/src/`) or in the harness (`crates/oxigent-it/src/cli/`); named in the report with the evidence that points to it |

## Preconditions

- C001-T-077, C001-T-085, C001-T-086, C001-T-088 and C001-T-137 done.
- No new crate (`handoff.md`, rule "No `unsafe` code"): the process state comes from the
  `portable-pty` child handle and the standard library.

## Step outline (no production code)

1. **Evidence on a hang.** Build the hang report of the Targets and the `--no-fail-fast` and
   artifact steps. Prove the report with a self-test in `crates/oxigent-it/tests/cli_harness.rs`:
   a run whose script holds back the mock's answer and a `wait_for` with a short timeout produce a
   report that names the held request, the last harness write and a running child.
2. **Reproduce.** Run the two test binaries in a loop on the Windows runner (a dispatched run of a
   temporary loop step, 30 iterations of `cli_trust` and `cli_permission`, removed before the task
   is done) until at least one hang report exists, or 30 iterations pass. Check each of these
   readings against the report, and record which ones it confirms or rules out:
   - the CLI never sent the next model request, or the mock still holds or never sent its answer
     (mock request log);
   - the harness wrote an answer before the prompt it answers had been shown in full, so the
     CLI's discard of typed-ahead input before a prompt (C001-REQ-1244) took the answer (action
     log against the transcript);
   - the harness stopped reading the ConPTY output while it waited, so the child blocked on a
     full output pipe (child running, transcript stalled mid-line);
   - the child exited and the harness missed its exit (non-blocking wait reports an exit status).

   When 30 iterations pass without a hang, keep the loop in a second dispatched run of 30; when
   that run also passes, go to step 4 with the report machinery in place and record that the
   fault did not reproduce.
3. **Fix.** Fix the cause in the module at fault: in the CLI app when it shows a CLI fault
   against C001-IF-004, or in the harness when the harness breaks a CAP-12 test-setup rule. A
   fault that a requirement does not cover is a spec defect (`sdd defect add`), not a silent
   change. Add a regression test that forces the order or timing that caused the hang, where the
   cause allows one (for example an answer written right after the prompt's first line), and
   run it on the three platforms.
4. **Clean runs.** Run CI 10 times in a row on the fix commit (reruns of the workflow) and record
   the run IDs. Every Windows leg is green and no CLI test reaches its timeout. A hang in these
   runs sends the task back to step 2 with its report.
5. **Outside cause.** When the reports point to a cause outside the repository (for example the
   ConPTY of the runner image or the GitHub runner itself), raise a defect that names it with the
   reports as evidence (`sdd defect add --ref C001-T-139`) and stop there: P-01 decides how CI
   treats it.

## Verification

- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_trust`
- `cargo test -p oxigent-it --test cli_permission`
- The Windows legs of `test` and `test-windows-no-gitbash` run with `--no-fail-fast`; a run with one deliberately failing test (a temporary commit, reverted) shows the later test binaries ran and the step failed
- 10 consecutive CI runs on the fix commit, run IDs in the report

## Done when

- [ ] A test that times out in the harness writes the hang report of the Targets, proved by the self-test of step 1 on Linux, macOS and Windows
- [ ] Both Windows test steps run with `--no-fail-fast` and upload `cli-hang-report` on failure; a failing test still fails the step
- [ ] Either the cause is named in the report with its evidence, fixed in the module at fault with a regression test where the cause allows one, and 10 consecutive CI runs on the fix commit (Q-cievidence-01) have green Windows legs with no CLI test reaching its timeout, their run IDs in the report; or a defect names a cause outside the repository with the hang reports as evidence (step 5)
- [ ] C001-TS-0823 and C001-TS-1237 pass on the three platforms
- [ ] The temporary loop step of step 2 is removed
- [ ] Progress reported; the conductor closes D-052 when this task is done
