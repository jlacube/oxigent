---
id: "C001-T-093"
title: "NFR-007 file-mode test and NFR-008 kill-injection test"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-035, C001-T-046, C001-T-054, C001-T-069, C001-T-102]
implements: [C001-NFR-007, C001-NFR-008, C001-REQ-0828, C001-REQ-0907, C001-REQ-0917]
satisfies_ac: []
verified_by: [C001-TS-0837, C001-TS-0911, C001-TS-0922]
components: [C001-COMP-006, C001-COMP-007, C001-COMP-012]
risk_refs: [C001-RISK-021, C001-RISK-030]
estimate: M
report: { commit: a0c7b87, completed_at: 2026-12-07, notes: "done run ci 47906816674 / 1 (run R, all legs green; nfr007_modes on Linux, macOS, Windows) and dispatched ci 47910300928 / 1 (nfr green on the three platforms: the nfr008_kill 200-run loop and ts_0906 with !cancelled()); D-053 fix a0c7b87; orphan reaping a0c0b87 not needed in nfr" }
---

# C001-T-093 — NFR-007 file-mode test and NFR-008 kill-injection test

## Intent

Check owner-only modes (files 0600, directories 0700) of every file a scripted session creates
under `~/.oxigent/` with umask 0022 on Linux and macOS; and kill a child process running a scripted
multi-turn session at a random point (SIGKILL, `TerminateProcess`), resume it, and compare the
restored history with the records the child reported complete, 200 runs per platform.

- **NFRs:** C001-NFR-007, C001-NFR-008.
- **Kill points of C001-TC-096 (C001-NFR-008 Method; critic CR-62):** the seeded random kill point falls after the child has reported its first completed transcript record. A new session creates its transcript only at the first turn's setup (C001-IF-010 §1, D-017), so a kill before that leaves nothing to resume. That window is outside the method (C001-RISK-030). The child reports its `session_start` record like every other record. The loop draws each kill delay from the time of that first report on.
- **Scenario sweep 2026-12-06:**
  - SW-B-10: the `nfr008_kill` step of the `nfr` job runs the ignored 200-run loop with
    `-- --ignored`; without it the loop never ran.
  - Q-slownfr-01 (20-plan questions-log Round 20): the 200-run loop's test name contains `nfr_loop`,
    and no other test of `nfr008_kill.rs` or `nfr007_modes.rs` has it (`handoff.md` rule "NFR loop
    test names (Q-slownfr-01)"). The `slow-tests` job skips the loop with `--skip nfr_loop`
    (C001-T-138); the `nfr008_kill` step selects the file, so it still runs it.
  - SW-B-11: a bin target cannot use the dev-dependencies of `oxigent-it` (the mocked model
    client). So the child is the test binary itself, re-run with a child-mode environment variable,
    as the kill-and-resume child of `crates/oxigent-it/tests/resume.rs` (C001-T-069) is. There is
    no bin target and no manifest change.
  - SW-B-13: C001-TS-0911 is `@unix`, so it runs only in the mode walk (C001-TC-095, Linux and
    macOS) and in C001-TC-068, not in the three-platform kill loop of C001-TC-096.
- **Defect D-053 (Q-d053-01, 20-plan questions-log Round 21, "Extend C001-T-093"):** the mode walk
  found the Bash tool's spill file at mode 0644 under umask 0022 on Linux and macOS (commit
  22a7c32, CI 47700308703): `bash/output.rs` › `bounded` writes it with `std::fs::write`, not with
  the owner-only file options that `store/spill.rs` › `SpillDir::write` uses. C001-REQ-0907 and
  C001-NFR-007 fail on it. P-01 put the fix in this task. That failing `nfr007_modes` run is the
  test-first evidence; the fix is step 1 below. C001-TS-0911 passed in C001-TC-068 only because it
  spills through a custom tool, which takes the `SpillDir::write` path. The conductor closes D-053
  when this task is done.
- **Evidence under D-055 (Q-d055evidence-01, 20-plan questions-log Round 24, "First all-green
  run"):** since spec G2 9da6ea8 every test leg is red on the `args.rs` help test until C001-T-142
  lands, and on Linux and macOS cargo stops before `oxigent-it`, so the `nfr007_modes` run of the
  D-053 fix has no Linux or macOS evidence yet. The D-053 code is committed (22a7c32, a0fad27);
  one commit remains, step 5 (the `!cancelled()` condition), made at the task's place in the list
  order, before C001-T-140 starts, as its last commit (critic CR-112). The task is reported `done`
  in the first `ci` run after C001-T-142 lands and after its own last commit in which every leg is
  green and its tests passed on Linux and macOS (and on Windows where they run there), recorded by
  run ID, as C001-T-096 does "after its last commit"; no dedicated run is needed. Its Done-when
  gained the `!cancelled()` condition and the rerun record of a hung `nfr` attempt
  (Q-d052blocking-01, Round 29); its other Done-when items are unchanged. No run with a red leg counts as its evidence (`handoff.md`, rule
  "D-055 order and evidence (20-plan questions-log Round 24)"). While D-052 is open, "every leg"
  means every blocking leg, not the job `test-windows-cli`; this task's tests are no `cli_*`
  targets, so they stay in the blocking legs (Q-d052windows-01, Round 27; `handoff.md`, rule "D-052
  recurrence and the Windows CLI job", point 4). A hung attempt of a blocking leg, the CLI runs
  of `nfr002_latency` in the Windows step of `test` and in the `nfr` job included, is recorded in
  D-052 and rerun by hand, and the green rerun attempt counts as this run or as the `nfr`
  evidence, by "run ID / attempt" (Q-d052blocking-01, Round 29; same rule, point 4, "A hang in a
  blocking leg"). Its place before C001-T-140 is not a wait:
  C001-T-140 starts without this task's `done` report (rule "D-055 order and evidence", point 2;
  critic CR-99).
- **DoD:** C001-DOD-022, C001-DOD-023.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-tools/src/bash/output.rs` › `bounded` | The spill file is written through the owner-only file options of `crates/oxigent-core/src/store/dir.rs` › `private_file_options` (write, create, truncate), as `crates/oxigent-core/src/store/spill.rs` › `SpillDir::write` does, so it is created with mode 0600 whatever the umask (D-053; C001-REQ-0907). The 64 MiB cut, the marker and the error text of a failed write stay as built. A `#[cfg(unix)]` module test asserts that a spilled file has no group or other bit |
| add | `crates/oxigent-it/tests/nfr007_modes.rs` › mode walk | Transcripts, spill files (a custom tool's and the Bash tool's, D-053), saved permissions, trust record; C001-TS-0911 under `#[cfg(unix)]` |
| add | `crates/oxigent-it/tests/nfr008_kill.rs` › kill-injection loop and child mode | The 200-run loop `#[ignore = "nfr"]`, with `nfr_loop` in its test name (Q-slownfr-01); the child is this test binary re-run in child mode (mocked model client, tool calls, completed records reported to the parent; SW-B-11) |
| modify | `.github/workflows/ci.yml` › job `nfr`, step `nfr008_kill` | `cargo test --release -p oxigent-it --test nfr008_kill -- --ignored` (SW-B-10). The step runs even when the `nfr002_latency` step before it fails: `if: ${{ !cancelled() }}` (Q-d052blocking-01, 20-plan questions-log Round 29; critic CR-103), so a D-052 hang in the Windows CLI runs of `nfr002_latency` no longer skips the 200-run loop. The condition is placed here, not in C001-T-139's split, because it is no part of the split and stays after D-052 closes |
| modify | `.github/workflows/ci.yml` › job `nfr`, step "ts_0906 kill and resume, 200 runs (C001-TC-070)" | Condition only: `if: ${{ !cancelled() }}`, for the same reason; the command of C001-T-069 and C001-T-138 is unchanged |

## Preconditions

- C001-T-035, C001-T-046, C001-T-054, C001-T-069 and C001-T-102 (`nfr` job) done.
- The plan revision that adds `bash/output.rs` to the Targets (Q-d053-01) is approved at G3; the
  task then leaves `blocked`.

## Step outline (no production code)

1. **D-053 fix, test first.** Keep the failing `nfr007_modes` run of 22a7c32 (CI 47700308703) as the
   test-first record in the report. Then write the Bash spill file in `bounded` through
   `private_file_options`, add the module test of the Targets row, and check that the existing
   bounded-output tests that C001-T-051 wrote still pass on the three platforms.
2. Run a session touching every own file kind under umask 0022, a Bash call whose output spills
   included; walk the storage directory and assert modes.
3. Spawn the child (this test binary in child mode), whose mocked model client answers with delays; wait for its first reported record; kill at a seeded random point between that report and the child's expected end; record from the child's exit status whether it was still running, and draw again when it was not; resume in the parent; compare histories; repeat 200 times. The report counts the kills that fell inside the run (critic CR-32; the method of C001-T-069 step 6). The 200-run loop is `#[ignore = "nfr"]` in the default test jobs; the `nfr` job of C001-T-102 runs it in release builds on all three platforms with `-- --ignored`, set in its `nfr008_kill` step by this task (SW-B-10).
4. Archive both reports.
5. Give the `nfr008_kill` and `ts_0906` steps of the `nfr` job the condition `!cancelled()` of the
   Targets, in a commit under this task's ID. Make it at the task's place in the list order, before
   C001-T-140 starts (`handoff.md`, rule "D-055 order and evidence", point 2; critic CR-112). It is
   the task's last commit, so the `nfr` run that is its evidence and the `done` run come after it.

## Verification

- `cargo test -p oxigent-tools bash::output`
- `cargo test -p oxigent-it --test nfr007_modes`
- `cargo test -p oxigent-it --test nfr008_kill --release -- --ignored`
- A run of `ci` dispatched on the milestone branch (`workflow_dispatch`): the `nfr` job runs the `nfr008_kill` and `ts_0906` steps on the three platforms, and `ci.yml` shows their `!cancelled()` condition

## Done when

- [ ] The Bash spill file is written through `private_file_options`; the report records the failing `nfr007_modes` run of 22a7c32 as the test-first evidence, and the module test of `bash/output.rs` passes on Linux and macOS (D-053)
- [ ] All modes are owner-only on Linux and macOS, the Bash tool's spill file included (C001-DOD-022)
- [ ] 200 of 200 runs resume with every completed record on each platform, and the report of each platform counts 200 kills that fell inside the run (C001-DOD-023)
- [ ] The `nfr` job runs the 200-run loop of `nfr008_kill` (`-- --ignored`) on all three platforms instead of its skip notice, and its `nfr008_kill` and `ts_0906` steps carry `if: ${{ !cancelled() }}` (Q-d052blocking-01)
- [ ] While D-052 is open, an `nfr` attempt whose Windows `nfr002_latency` step hung is recorded in D-052 and rerun by hand, and the green rerun attempt is named as the `nfr` evidence by "run ID / attempt" (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4, "A hang in a blocking leg")
- [ ] The 200-run loop's test name contains `nfr_loop` and no other test name of the two files does (`handoff.md` rule "NFR loop test names (Q-slownfr-01)"), so `slow-tests` does not run the loop
- [ ] The `done` report names, by run ID, the first `ci` run after C001-T-142 lands and after this task's last commit (step 5) in which every leg is green and this task's tests passed on Linux and macOS, and on Windows where they run there (Q-d055evidence-01); by "run ID / attempt" when it is a green rerun attempt of a run whose blocking leg hung (Q-d052blocking-01)
- [ ] Progress reported
