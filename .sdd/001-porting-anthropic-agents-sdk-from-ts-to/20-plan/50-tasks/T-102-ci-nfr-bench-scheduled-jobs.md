---
id: "C001-T-102"
title: "Set up the nfr, bench and scheduled CI jobs"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-002]
implements: [C001-REQ-0503, C001-REQ-0504, C001-REQ-0616, C001-NFR-001, C001-NFR-002, C001-NFR-005, C001-NFR-008]
satisfies_ac: []
verified_by: [C001-TS-0506, C001-TS-0508, C001-TS-0631]
components: [C001-COMP-014]
risk_refs: [C001-RISK-021]
estimate: M
report: { commit: c6bf75e, completed_at: 2026-11-29, notes: "nfr and bench jobs in ci.yml, audit and slow-tests in scheduled.yml; dispatch runs 46253586634 and 46254044461 green with skip notices; never on PRs." }
---

# C001-T-102 — Set up the nfr, bench and scheduled CI jobs

## Intent

Create the CI jobs that run outside pull requests, so that the NFR loops, the benchmark, the weekly
advisories run and the `@slow` scenarios have a home from the first milestone, each skipping with a
printed notice until its test file exists. Split from C001-T-002, which owns the pull-request jobs.

- **Jobs:** `nfr`, `bench` (`ci.yml`), `audit`, `slow-tests` (`scheduled.yml`), as listed in `60-test-plan.md` §7.
- **Links:** `implements` and `verified_by` name the `@slow` scenarios and their requirements (C001-REQ-0503, C001-REQ-0504, C001-REQ-0616); C001-T-051 and C001-T-063 build and test them, and this task's `slow-tests` job runs them with `--ignored`.
- **DoD:** C001-DOD-019 (weekly audit), feeds C001-DOD-014, C001-DOD-015 and C001-DOD-023.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `.github/workflows/ci.yml` › jobs `nfr` (matrix), `bench` | Run on push to the main branch and by manual dispatch before each milestone tag; `nfr` also nightly; never on pull requests |
| add | `.github/workflows/scheduled.yml` › jobs `audit`, `slow-tests` | Weekly `cargo audit`; weekly and pre-tag `cargo test -- --ignored` for `@slow` |

## Preconditions

- C001-T-002 done.

## Step outline (no production code)

1. Job `nfr` on `ubuntu-latest`, `macos-latest`, `windows-latest` (Git Bash present): release-build runs of the `oxigent-it` test targets `nfr002_latency` (C001-T-090) and `nfr008_kill` (C001-T-093); each step skips with a printed notice while its test file does not exist; reports are uploaded as artifacts (`latency-report`, `kill-injection-report`).
2. Job `bench`: `cargo bench -p oxigent-core --bench agent_step` on Linux and, for information, on macOS and Windows; skips with a printed notice while `crates/oxigent-core/benches/agent_step.rs` does not exist. Until C001-T-089 adds the gate, it uploads the raw report as `bench-report` for information (C001-T-104 starts the benchmark in C001-M-02).
3. Scheduled workflow: weekly `cargo audit`; `slow-tests` weekly and by manual dispatch before each milestone tag with `cargo test --workspace -- --ignored`. A red scheduled run notifies the repository owner.
4. Document in the workflow files that `nfr`, `bench` and `slow-tests` are checked before each milestone tag (`75-rollout.md`, `60-test-plan.md` §8).

## Verification

- `gh workflow run ci.yml --ref <branch>` shows `nfr` and `bench` green with their skip notices
- `gh workflow run scheduled.yml --ref <branch>` shows `audit` and `slow-tests` green

## Done when

- [ ] `nfr` and `bench` run on a push to the main branch and by manual dispatch, and pass on the skeleton with their skip notices
- [ ] The scheduled `audit` and `slow-tests` jobs run weekly and by manual dispatch
- [ ] Progress reported
