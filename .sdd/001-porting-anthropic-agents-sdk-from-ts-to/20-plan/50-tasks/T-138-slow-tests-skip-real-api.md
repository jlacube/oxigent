---
id: "C001-T-138"
title: "The slow-tests job skips the real-API tests"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-069, C001-T-102, C001-T-105]
implements: [C001-REQ-0503, C001-REQ-0504, C001-REQ-0616]
satisfies_ac: []
verified_by: [C001-TC-051, C001-TC-064, C001-TC-070]
components: [C001-COMP-014]
risk_refs: [C001-RISK-021]
estimate: S
report: { commit: "8303409", completed_at: 2026-12-06, notes: "Run 47645197056: all 3 slow-tests legs stopped at real_api_smoke (3 key-check panics each, no other failure; resume and oxigent-tools never ran). Dispatched scheduled 47665839219: slow-tests green x3, TS-0506/0508/0631 passed on each leg (first 3-platform pass), no real_api_/nfr_loop test run. Dispatched ci 47665881821: nfr green x3, renamed loop 200 kills inside the run, nfr002/nfr008 skip notices as before." }
---

# C001-T-138 — The slow-tests job skips the real-API tests

## Intent

Fix defect D-051. The `slow-tests` job that C001-T-102 built runs every ignored test of the
workspace, so it also runs the opt-in real-API smoke tests of C001-T-105. Without
`ANTHROPIC_API_KEY` they fail at their key check on the three platforms, and the C001-M-06 exit
criterion (latest `slow-tests` run green, `75-rollout.md` step 1) cannot be met. The same job also
runs the `#[ignore = "nfr"]` timing loops in a debug build, although their thresholds are set for
the release build of the `nfr` job. This task makes the job skip every test whose name contains
`real_api_` and every test whose name contains `nfr_loop`; by the two `handoff.md` naming rules
these are exactly the real-API tests and the NFR loops. It renames the one existing NFR loop so
that the skip finds it, and keeps the `nfr` job running exactly the loops it runs today. The job
also gets `--no-fail-fast`, so that one failing test binary no longer hides the results of the
others.

- **Decisions:** Q-d051-01 (20-plan questions-log Round 19, "Skip real_api_") and Q-slownfr-01
  (Round 20, "Second rule nfr_loop"). The naming rules they set are the `handoff.md` rules
  "Real-API test names (D-051)" and "NFR loop test names (Q-slownfr-01)".
- **Real-API test names as built:** the three tests of `crates/oxigent-it/tests/real_api_smoke.rs`
  (`real_api_one_text_turn`, `real_api_one_custom_tool_round` and `real_api_web_search` of
  C001-T-065) already start with `real_api_`, so no rename is needed.
- **NFR loops as built (read on 2026-12-06):** the workspace has one `#[ignore = "nfr"]` test, the
  200-run loop of C001-TS-0906 (C001-TC-070) that C001-T-069 built:
  `crates/oxigent-it/tests/resume.rs:1368` › `ts_0906_killed_process_keeps_every_completed_record_200_runs`.
  The `nfr` job selects it by its exact name (`ci.yml:358`,
  `--test resume -- --ignored --exact <name>`), so the rename needs the same change there. The
  `nfr002_latency` and `nfr008_kill` steps (`ci.yml:343-356`) select by test file and print a skip
  notice until C001-T-090 and C001-T-093 add their files; a test name does not change what they run,
  and this task leaves them as they are.
- **The smoke run keeps its name.** The 5-run smoke test
  `ts_0906_killed_process_keeps_every_completed_record` (`resume.rs:1357`) runs in the default
  `test` job and is also the child entry point of the kill loop: `kill_and_resume` spawns the test
  binary with that name and `--exact` (`resume.rs:1283`, `spawn_child` at `:680`). It must not
  contain `nfr_loop` and is not renamed. The new loop name no longer starts with the smoke test's
  name.
- **Placement:** C001-T-069, C001-T-102 and C001-T-105 are done and keep their status and reports;
  the jobs and the test name change here. The task comes after C001-T-137 and after rollout steps 2
  and 3 of C001-M-06 (version and CHANGELOG, already done in 0fcc8bc), and before the step 1 check,
  the merge of the milestone pull request (#11) and the tag `v0.1.0-alpha.6` (step 4;
  `75-rollout.md`, "C001-M-06 pre-release"). Its dispatched runs on the milestone branch are the
  `slow-tests` and `nfr` runs of that step 1 check.
- **The `@slow` tests as built (read on 2026-12-06):** `crates/oxigent-tools/tests/bash_run.rs` ›
  `bash_run_default_timeout_ts_0506` (C001-TS-0506) and
  `bash_run_a_timeout_above_the_maximum_is_capped_ts_0508` (C001-TS-0508), both of C001-TC-051, and
  `crates/oxigent-tools/tests/web_fetch_fetch.rs` › `web_fetch_fetch_the_300_s_deadline_ts_0631_slow`
  (C001-TS-0631, C001-TC-064). None has a platform gate, and C001-DOD-006 requires them on Linux,
  macOS and Windows, so each `slow-tests` leg runs all three. The last green `slow-tests` run
  (46349202144) predates C001-T-105 and these tests, and no green run has shown them pass yet.
- **Links:** `implements` and `verified_by` name the `@slow` requirements and test cases that
  `slow-tests` runs (C001-TC-051 of C001-T-051, C001-TC-064 of C001-T-063) and the loop that the
  `nfr` job runs under its new name (C001-TC-070).
- **DoD:** feeds C001-DOD-014, C001-DOD-015 and C001-DOD-023 through the scheduled job and the `nfr`
  job, as C001-T-102 does.

## Targets

| Kind | Target | Change |
|---|---|---|
| rename | `crates/oxigent-it/tests/resume.rs` › `ts_0906_killed_process_keeps_every_completed_record_200_runs` | Becomes `ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs`; the body, the `#[ignore = "nfr"]` mark and the smoke test stay as they are (Q-slownfr-01) |
| modify | `.github/workflows/ci.yml` › job `nfr`, step `ts_0906 kill and resume, 200 runs (C001-TC-070)` | The `--exact` filter names the new test name; the rest of the command stays (`--release -p oxigent-it --test resume -- --ignored --exact <name> --nocapture`) |
| modify | `.github/workflows/ci.yml` › comment of job `nfr` (`:327-329`) | States that every loop the job runs has `nfr_loop` in its name (`handoff.md` rule "NFR loop test names (Q-slownfr-01)") |
| modify | `.github/workflows/scheduled.yml` › job `slow-tests`, step `run` | `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` (today `scheduled.yml:48` runs `cargo test --workspace -- --ignored`) |
| modify | `.github/workflows/scheduled.yml` › comment of job `slow-tests` (`:36-38`) | Drops the sentence that C001-TC-064 is Linux-only; states that the job runs the `@slow` tests of C001-TC-051 and C001-TC-064 on the three platforms (C001-DOD-006) and leaves out every `real_api_` test (D-051) and every `nfr_loop` test (Q-slownfr-01), with the two `handoff.md` rules, and that `--no-fail-fast` lets every test binary report |

## Preconditions

- C001-T-069 (the C001-TS-0906 loop), C001-T-102 and C001-T-105 are done.
- C001-T-137 is done, and rollout steps 2 and 3 of C001-M-06 are done (0fcc8bc).
- No test of the workspace other than NFR loops has `nfr_loop` in its name, and none other than the
  real-API tests has `real_api_` anywhere in its name (both read on 2026-12-06; recheck before the
  push).

## Step outline (no production code)

1. Read the per-leg results of the last `slow-tests` run, 47645197056 (the job log of each of the
   three legs). Note every test that failed besides the three real-API tests, and whether each of
   the three `@slow` tests (Intent) ran and passed on each leg; a test may be missing from a leg
   when cargo stopped at a failing test binary before `oxigent-tools`. Record the findings in the
   task report. A failure that the skips of this task do not remove is not fixed here: raise a
   defect that names the leg and the test (`sdd defect add --ref <owning task>`), and it blocks the
   green run of step 5.
2. Rename the 200-run loop of C001-TS-0906 in `resume.rs` and change the `--exact` filter of the
   matching `nfr` step in `ci.yml` to the new name, in the same commit; update the `nfr` job comment
   (Targets).
3. Add `--no-fail-fast` and both skip filters to the `slow-tests` command and update its job
   comment (Targets).
4. Check locally with test listings, no test run (Verification): the `slow-tests` filters keep the
   three `@slow` tests and leave out the three real-API tests and the renamed loop; no other test
   name holds `real_api_` or `nfr_loop`; the `nfr` step filter still selects the renamed loop and
   only it; the smoke test still runs by default.
5. Push to the milestone branch. Dispatch the scheduled workflow on it: each `slow-tests` leg runs
   C001-TS-0506, C001-TS-0508 and C001-TS-0631 (expected to pass on the three platforms,
   C001-DOD-006) and no `real_api_` or `nfr_loop` test, and ends green. Dispatch the `ci` workflow
   on it: each `nfr` leg runs the renamed loop to 200 kills inside the run and shows the two skip
   notices of `nfr002_latency` and `nfr008_kill`, as before, and ends green.
6. Record both run IDs in the task report, with the first three-platform pass of C001-TS-0506,
   C001-TS-0508 and C001-TS-0631, or the defect that names the failing leg.

## Verification

- `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop --list` lists exactly the three `@slow` tests `bash_run_default_timeout_ts_0506`, `bash_run_a_timeout_above_the_maximum_is_capped_ts_0508` and `web_fetch_fetch_the_300_s_deadline_ts_0631_slow` (C001-TC-051, C001-TC-064), on every platform; it does not list `real_api_one_text_turn`, `real_api_one_custom_tool_round`, `real_api_web_search` or `ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs`
- `cargo test --workspace -- --include-ignored --list` holds `real_api_` only in the names of the three real-API tests above and `nfr_loop` only in the name of the renamed loop
- `cargo test -p oxigent-it --test resume -- --ignored --exact ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs --list` lists exactly that test
- `cargo test -p oxigent-it --test resume -- --list` still lists `ts_0906_killed_process_keeps_every_completed_record` (the smoke run of the default `test` job)
- `gh run view 47645197056` and the logs of its three `slow-tests` jobs: the failures besides the real-API tests and the per-leg outcome of the three `@slow` tests (step 1)
- `gh workflow run scheduled.yml --ref <branch>`: `slow-tests` is green on `ubuntu-latest`, `macos-latest` and `windows-latest`, each leg's log shows the three `@slow` tests passed, and no leg's log names a `real_api_` or `nfr_loop` test as run
- `gh workflow run ci.yml --ref <branch>`: `nfr` is green on the three platforms; its C001-TC-070 step runs `ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs`, and its `nfr002_latency` and `nfr008_kill` steps print their skip notices as before

## Done when

- [ ] The per-leg results of run 47645197056 are in the report (step 1)
- [ ] The `slow-tests` job runs `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` (D-051, Q-d051-01, Q-slownfr-01), and its comment no longer says that C001-TC-064 is Linux-only
- [ ] The 200-run loop of C001-TS-0906 is named `ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs`, its smoke test keeps its name, and no other test name contains `nfr_loop`
- [ ] No test name other than the three real-API tests contains `real_api_` (`handoff.md` rule "Real-API test names (D-051)")
- [ ] A dispatched `slow-tests` run is green on the three platforms, with C001-TS-0506, C001-TS-0508 and C001-TS-0631 passed on each leg and no real-API test and no NFR loop test run; its run ID is in the report
- [ ] A dispatched `nfr` run is green on the three platforms and runs the same loops as before the change: the C001-TS-0906 200-run loop under its new name, and the skip notices of `nfr002_latency` and `nfr008_kill`; its run ID is in the report
- [ ] Progress reported
