---
id: "C001-T-104"
title: "Early NFR-001 benchmark: scenarios (a) and (b), information only"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-023, C001-T-102]
implements: [C001-NFR-001, C001-REQ-1001]
satisfies_ac: []
verified_by: [C001-TS-1001, C001-TC-091]
components: [C001-COMP-003, C001-COMP-004]
risk_refs: [C001-RISK-026]
estimate: S
report: { commit: 22afc86, completed_at: 2026-11-30, notes: "agent_step bench (a) 58.8 us, (b) 69.5 us per step locally; mock zero-delay fix" }
---

# C001-T-104 — Early NFR-001 benchmark: scenarios (a) and (b), information only

## Intent

Start the C001-NFR-001 benchmark at the end of C001-M-02 instead of the last milestone, so that a
trend in SDK-side time per agent step is visible from every later milestone tag and a miss of the
5 ms p95 budget surfaces while the settings, permission and session code is being built
(C001-RISK-026). Only scenarios (a) text-only step and (b) one tool call through dispatch exist at
this point; the report is information only. C001-T-089 adds scenarios (c) and (d), persistence,
three settings layers, the p95 reporter and the gate.

- **NFR:** C001-NFR-001 (no gate before C001-T-089).
- **DoD:** feeds C001-DOD-014.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/benches/agent_step.rs` › criterion benchmarks for scenarios (a) and (b) | Mocked model client with zero latency; a no-op tool; release profile |

## Preconditions

- C001-T-023 (turn loop with dispatch through the interim permission gate) and C001-T-102 (`bench` job) done.

## Step outline (no production code)

1. Script the mocked model client for a text-only step and a step with one no-op tool call.
2. Record each agent step's duration with `iter_custom`, at least 1 000 steps per scenario.
3. Let the `bench` job upload the raw report as `bench-report` (information only).
4. Record the first p95 values in the milestone report of C001-M-02; each later milestone report lists the current values.

## Verification

- `cargo bench -p oxigent-core --bench agent_step`

## Done when

- [ ] Scenarios (a) and (b) run in the `bench` job instead of its skip notice and the report is uploaded
- [ ] The C001-M-02 milestone report names both p95 values
- [ ] Progress reported
