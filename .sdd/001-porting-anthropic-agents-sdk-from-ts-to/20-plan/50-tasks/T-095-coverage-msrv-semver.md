---
id: "C001-T-095"
title: "Coverage gate, MSRV and semver-check evidence"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-076, C001-T-088, C001-T-093, C001-T-094]
implements: [C001-NFR-010, C001-NFR-012, C001-NFR-014, C001-REQ-0122]
satisfies_ac: []
verified_by: [C001-TS-01042, C001-TS-01043, C001-TS-01055]
components: [C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-COMP-011, C001-COMP-014]
risk_refs: [C001-RISK-022]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-095 — Coverage gate, MSRV and semver-check evidence

## Intent

Turn the coverage report of C001-T-002 into a gate of at least 80 % line coverage per library crate,
confirm the MSRV job and the `rust-version` declarations against the toolchain of the day, and
record the semver-check outcome (or the statement that neither public crate is published yet).

- **NFRs:** C001-NFR-010, C001-NFR-012, C001-NFR-014.
- **Terminal reasons of the suite (`60-test-plan.md` §8, critic CR-12):** C001-TS-01055 (from C001-T-007) collects the terminal reason of every result message the test suite produces and fails on a value outside the nine reasons of the scenario; it runs as the C001-T-095 extension of C001-TC-003, a step of the `coverage` job. With the recording hook and the CI step the estimate is M (was S, critic CR-14).
- **DoD:** C001-DOD-001, C001-DOD-025, C001-DOD-027, C001-DOD-029.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `.github/workflows/ci.yml` › job `coverage` | Fails below 80 % for each of the five library crates; step `terminal-reasons` fails on a terminal reason outside the nine of C001-TS-01055 |
| modify | `crates/oxigent-it/src/` and the shared test helpers of the `oxigent-core` tests › recording hook | Records the terminal reason of each result message a test receives into one file per test run |
| add | `docs/release-record.md` › MSRV, coverage and semver evidence | Links to CI runs |
| modify | `crates/oxigent-it/tests/downstream_compat.rs` › semver step (created by C001-T-006) | Run cargo-semver-checks between the rustdoc of a normal build and of the `cfg(oxigent_semver_probe)` build of `oxigent-protocol` and `oxigent`; assert the classification "minor" (last clause of C001-TS-01042); skip with a printed notice where cargo-semver-checks is not installed |
| modify | `.github/workflows/ci.yml` › job `semver` | Also run `cargo test -p oxigent-it --test downstream_compat`, where cargo-semver-checks is installed, so the semver step executes |

## Preconditions

- C001-T-076, C001-T-088, C001-T-093 and C001-T-094 done.

## Step outline (no production code)

1. Set per-crate thresholds in the coverage job; add tests where a crate falls short.
2. Re-check that the MSRV equals latest stable minus 2 and that every manifest declares it.
3. Record the cargo-semver-checks result or the "not published" statement.
4. Complete C001-TS-01042 in the downstream suite of C001-TC-001: the probe variants of C001-T-006 and C001-T-018 must be classified as a minor change; the probe comparison needs no publication.
5. Add the recording hook for terminal reasons to the shared test helpers and the `terminal-reasons` step of the `coverage` job, which reads the recorded values after the suite and fails on a value outside the nine reasons of C001-TS-01055.

## Verification

- `cargo test -p oxigent-it --test downstream_compat` (Linux, with cargo-semver-checks installed)
- The `coverage` job step `terminal-reasons` passes and lists the reasons it saw

- `cargo llvm-cov --workspace --summary-only`
- `cargo semver-checks -p oxigent -p oxigent-protocol` (after a first publication)

## Done when

- [ ] Each library crate has ≥ 80 % line coverage (C001-DOD-027)
- [ ] MSRV and semver evidence recorded (C001-DOD-025, C001-DOD-029)
- [ ] C001-TS-01042 and C001-TS-01043 pass in the `semver` job with the semver step executed, not skipped
- [ ] C001-TS-01055 passes in the `coverage` job: every recorded terminal reason is one of the nine (C001-DOD-001)
- [ ] Progress reported
