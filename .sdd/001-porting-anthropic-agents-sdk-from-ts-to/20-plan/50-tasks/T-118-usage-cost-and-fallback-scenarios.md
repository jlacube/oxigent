---
id: "C001-T-118"
title: "Usage, cost and fallback scenarios over HTTP"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-029]
implements: [C001-REQ-0213, C001-REQ-0214, C001-REQ-0215, C001-REQ-0230, C001-REQ-0231, C001-REQ-0232, C001-REQ-0233, C001-REQ-0234]
satisfies_ac: []
verified_by: [C001-TS-02059, C001-TS-02060, C001-TS-02061, C001-TS-02062, C001-TS-02063, C001-TS-02064, C001-TS-02065, C001-TS-02066, C001-TS-02067, C001-TS-02026, C001-TS-02027, C001-TS-02028, C001-TS-02030, C001-TS-02031, C001-TS-02032]
components: [C001-COMP-002, C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 1a454d3, completed_at: 2026-11-30, notes: "usage_cost and fallback_http extensions; no production change" }
---

# C001-T-118 — Usage, cost and fallback scenarios over HTTP

## Intent

Run, as written, the usage and cost scenarios of C001-T-016 and the fallback scenarios of
C001-T-025 that need the turn loop, the options builder, per-model usage or HTTP retries
(`60-test-plan.md` §8 rules 1 and 2). C001-T-029 has every part (C001-T-016, C001-T-025, C001-T-023,
C001-T-027); the plan re-review split these extensions from it to keep it within the L cap (critic
CR-14).

- **Extension of C001-TC-014 (`crates/oxigent-core/tests/usage_cost.rs`):** C001-TS-02059 to C001-TS-02067, usage and cost in the messages of running turns with the mocked model client.
- **Extension of C001-TC-023 (`crates/oxigent-it/tests/fallback_http.rs`):** C001-TS-02026 to C001-TS-02028 and C001-TS-02030 to C001-TS-02032, the fallback walk through the builder and over HTTP with 529 retries against `mock-api`.
- **Interfaces:** C001-IF-002 §3, §5; C001-IF-001 §4; C001-IF-014 §7; C001-IF-015.
- **DoD:** C001-DOD-001, C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/tests/usage_cost.rs` › session tests with the mocked model client | Extension of C001-TC-014 |
| add | `crates/oxigent-it/tests/fallback_http.rs` › tests through `query()` against `mock-api` | Extension of C001-TC-023 |

## Preconditions

- C001-T-029 done; through it C001-T-016, C001-T-023, C001-T-025 and C001-T-027.

## Step outline (no production code)

1. Usage and cost: script responses with usage events, shared response IDs, several models and an unpriced model; assert turn usage, per-model usage and cost, and the warning.
2. Fallback: build options with fallback lists (rejected and accepted forms), script refusals and 529 sequences on `mock-api` on the paused clock; assert the model of each request, the switch report and per-model usage.
3. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test usage_cost`
- `cargo test -p oxigent-it --test fallback_http`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-002)
- [ ] Progress reported
