---
id: "C001-T-094"
title: "NFR-009 property tests on every malformed-input kind"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067, C001-T-073]
implements: [C001-NFR-009, C001-REQ-0146, C001-REQ-1112]
satisfies_ac: []
verified_by: [C001-TS-01090, C001-TS-1130]
components: [C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-007, C001-COMP-009]
risk_refs: [C001-RISK-021]
estimate: M
report: { commit: d12eb1d, completed_at: 2026-12-07, notes: "done run ci 47906816674 / 1 (7c09efd, run R after T-142 landed): every blocking leg and test-windows-cli green; nfr009_props passed on Linux, macOS and Windows" }
---

# C001-T-094 — NFR-009 property tests on every malformed-input kind

## Intent

Consolidate the property tests of C001-NFR-009 to one generator per input kind, 10 000 cases each
on every CI run: settings files, project-context files, session transcripts, Messages API event
streams and model-produced tool inputs (including Bash command text and permission rule strings);
keep failing seeds as regression cases.

- **NFR:** C001-NFR-009 (0 panics).
- **Scenario sweep 2026-12-06:**
  - SW-B-17: CI sets no `PROPTEST_CASES`, so each generator sets its case count in code
    (`ProptestConfig::with_cases(10_000)`).
  - SW-B-16: on Linux the shell-path row of C001-TC-097 would be an ordinary Bash call. It runs in
    a child process with `SHELL` removed and a `PATH` that holds no bash, and expects the
    shell-not-found error result.
  - C001-TS-01090 as revised at G2 (065fd8e): the panic hook does not count the "boom" handler's
    own panic (Q-panichook-01), and the `max_turns` 0 row expects the typed configuration error at
    build with 0 panics (Q-maxturnszero-01).
- **Evidence under D-055 (Q-d055evidence-01, 20-plan questions-log Round 24, "First all-green
  run"):** `nfr009_props` passed on Windows (run 47702667716), but since spec G2 9da6ea8 every test
  leg is red on the `args.rs` help test until C001-T-142 lands, and on Linux and macOS cargo stops
  before `oxigent-it`. The task stays in the list order before C001-T-140 and is reported `done`
  in the first `ci` run after C001-T-142 lands in which every leg is green and its tests passed on
  Linux, macOS and Windows, recorded by run ID; no dedicated run is needed. No run with a red leg
  counts as its evidence (`handoff.md`, rule "D-055 order and evidence (20-plan questions-log
  Round 24)"). While D-052 is open, "every leg" means every blocking leg, not the job
  `test-windows-cli`; this task's tests are no `cli_*` targets, so they stay in the blocking legs
  (Q-d052windows-01, Round 27; `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point
  4). Its place before C001-T-140 is not a wait: C001-T-140 starts without this task's `done`
  report (rule "D-055 order and evidence", point 2; critic CR-99).
- **DoD:** C001-DOD-024.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr009_props.rs` › generators and runners | One per input kind, each with `ProptestConfig::with_cases(10_000)` in code (SW-B-17); the shell-path row in a child process without `SHELL` and without bash on `PATH` (SW-B-16) |
| add | `crates/oxigent-it/proptest-regressions/` › kept seeds | Committed |

## Preconditions

- C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067 and C001-T-073 done.

## Step outline (no production code)

1. Write generators for each input kind, structured and byte-level.
2. Drive each parser or entry point; assert typed error, skipped-entry warning or error tool result, never a panic.
3. Set 10 000 cases per kind in code, so every CI run uses them; keep regression seeds.

## Verification

- `cargo test -p oxigent-it --test nfr009_props --release` (10 000 cases per kind without any environment variable)

## Done when

- [ ] 10 000 cases per input kind run with 0 panics and the kept seeds pass (C001-DOD-024)
- [ ] The `done` report names, by run ID, the first `ci` run after C001-T-142 lands in which every leg is green and this task's tests passed on Linux, macOS and Windows (Q-d055evidence-01)
- [ ] Progress reported
