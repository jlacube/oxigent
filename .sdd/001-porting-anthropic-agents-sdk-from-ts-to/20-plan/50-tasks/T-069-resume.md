---
id: "C001-T-069"
title: "Resume: restore conversation, mode, totals and the recorded working directory"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-016, C001-T-034, C001-T-042, C001-T-068]
implements: [C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0929, C001-REQ-0930]
satisfies_ac: []
verified_by: [C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0921, C001-TS-0922, C001-TS-0940, C001-TS-0941, C001-TS-0942, C001-TS-0943, C001-TS-0944, C001-TS-0945, C001-TS-0906, C001-TS-0909, C001-TS-0946]
components: [C001-COMP-007, C001-COMP-003]
risk_refs: [C001-RISK-030]
estimate: L
report: { commit: 5dbf303, completed_at: 2026-12-03, notes: "Resume restores history, system prompt, cwd, model, mode and usage from the transcript; dangling tool calls get interrupted results; response flushed before tools run (TS-0922); TS-0906/0909/0916-0922/0940-0946 in oxigent-it/tests/resume.rs (17 pass), 200-run kill loop 200/200 and added to CI nfr job; fork rows of TS-0920/0941/0944/0945 deferred to T-070 as ignored tests; summary message form is a placeholder until T-074; TS-0942 uses trust_decision(true); workspace 1254 passed, clippy clean; M-05 exit evidence TS-0906: CI nfr run 47469627044 (caffffa) 200/200 runs, 200 kills inside the run, on ubuntu-latest, macos-latest and windows-latest" }
---

# C001-T-069 — Resume

## Intent

Resume a session into the same transcript: restore history from the last compaction, model,
permission mode (no restored `bypassPermissions` without the opt-in) and usage totals; close a
dangling tool call without rerunning it; take tools, directories and rules from the resuming query;
run in the recorded working directory, warning when the `cwd` option differs and failing when that
directory no longer exists. A storage failure at start fails the start with `Error::Storage`.

- **Interfaces:** C001-IF-001 §10; C001-IF-009; C001-IF-010 §1, §4; `errors.md` ERR-STO-001; `60-architecture/sequences/resume.md`.
- **Scenarios moved here (D-016, Q-sessionscenarios-01):** C001-TS-0906 (a killed process keeps every completed record) and C001-TS-0909 (a cut last line after a kill does not corrupt later appends). Both need a resume, which C001-T-067 does not have. They run in C001-TC-070 as `60-test-plan.md` §12 maps them.
  - C001-TS-0906 kills a child process at a seeded random point. The point falls between the child's first reported completed record and its expected end (C001-NFR-008 Method; note under C001-TS-0906; critic CR-32). The child is the test binary started again in a child mode: it runs the scripted 5-turn session against the mocked model client, whose answers come with delays, and reports each completed record on its standard output. The `kill-child` helper of C001-T-093 is built later, in C001-M-07, and may reuse this child mode.
  - The 200-run loop of C001-TS-0906 is `#[ignore]` in the default test jobs and runs in the `nfr` job, like C001-TC-096; a smoke run of a few iterations stays in the default `test` job (critic CR-32).
- **New scenario (Q-resumestorage-01, D-017):** C001-TS-0946, storage failures at the start of a resume or a continue, in C001-TC-070.
- **Size:** 16 scenarios, within L (13 to 24, `10-strategy.md` §6). The estimate stays L.
- **DoD:** C001-DOD-009, C001-DOD-023 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/restore.rs` › transcript reader and state rebuild | Ignores a final line without `\n` |
| modify | `crates/oxigent-core/src/session/mod.rs` › resumed start | Recorded directory, settings and trust of that directory. Interrupted-call result appended at start through the transcript append of C001-T-067, which cuts a final line without `\n` first |
| modify | `crates/oxigent/src/start.rs` › storage failures at the start of a resume or continue | A failed append of the interrupted-call result fails the start with `Error::Storage` naming the transcript, before any request, and releases the session lock (Q-resumestorage-01) |
| add | `crates/oxigent-core/tests/resume.rs` › tests | Every scenario; the kill-and-resume loop of C001-TS-0906 with the test binary as its child, as an `#[ignore]` 200-run test and a smoke test of a few runs; the module-level check of a resume and a continue with persistence off (critic CR-35) |
| modify | `.github/workflows/ci.yml` › `nfr` job | One step that runs the ignored 200-run test of C001-TS-0906 in `resume.rs` on the three platforms, in release builds like C001-TC-096, with the job default `bash` (it delivers no Ctrl+C) |

## Preconditions

- C001-T-016, C001-T-034, C001-T-042 and C001-T-068 done.
- The `nfr` job of C001-T-102 exists (done in C001-M-01).

## Step outline (no production code)

1. Read records; rebuild history from the last compact boundary (C001-REQ-0912).
2. Restore model and mode (C001-REQ-0913); downgrade a recorded bypass without opt-in to `default` with a warning (C001-REQ-0914); restore totals (C001-REQ-0915).
3. Close a dangling call with an interrupted result, never rerun it (C001-REQ-0917).
   - The first append to the resumed transcript cuts a final line without `\n` first (C001-IF-009; C001-TS-0909). The transcript append of C001-T-067 does this.
   - A failed append of the interrupted-call result fails the start with `Error::Storage` (ERR-STO-001) naming the transcript. No model request is sent, the transcript is unchanged, and the session lock taken by C001-T-068 is released (C001-IF-010 §1; Q-resumestorage-01; C001-TS-0946).
   - With persistence off no interrupted-call result is appended (C001-REQ-0925; C001-IF-010 §1), so this step cannot fail the start (critic CR-35).
4. Use tools, directories and rules of the resuming query (C001-REQ-0916).
5. Switch to the recorded working directory (C001-REQ-0929), warn on a differing `cwd` option (C001-REQ-0930), fail when it is gone; append to the same transcript (C001-REQ-0911).
6. Write the kill-and-resume test of C001-TS-0906 (critic CR-32):
   - the child's mocked model client answers with delays, so the child runs long enough for a kill to fall inside the session;
   - each run draws a seeded random kill point between the child's first reported record and its expected end;
   - each run records from the child's exit status whether the child was still running when killed, and draws again when it was not;
   - the report counts the kills that fell inside the run, and the seed of a failing run is printed;
   - the 200-run loop is `#[ignore]` in the default test jobs and runs in a step of the `nfr` job, like C001-TC-096; a smoke run of a few iterations, the count the C001-TC-070 row of `60-test-plan.md` sets, stays in the default `test` job.

## Verification

- `cargo test -p oxigent-core --test resume` (C001-TS-0906 as the smoke run)
- `cargo test -p oxigent-core --test resume --release -- --ignored` (the 200-run loop of C001-TS-0906, as the `nfr` job runs it)

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009); C001-TS-0906 as its smoke run in the `test` job
- [ ] The latest `nfr` run of C001-TS-0906 passes 200 of 200 runs on Linux, macOS and Windows, each kill inside the run, and its report gives the count of kills that fell inside the run
- [ ] C001-TS-0946 passes on resume and on continue, for the lock file and for the interrupted-call append: `Error::Storage` first and only, 0 requests, transcript unchanged, lock released
- [ ] Module-level check (critic CR-35): a resume and a continue with persistence off, of a session whose read-only transcript ends with an unanswered call, start without error, leave the transcript byte-identical and take the lock
- [ ] Progress reported
