---
id: "C001-T-016"
title: "Usage and cost accounting per model"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-009, C001-T-010]
implements: [C001-REQ-0230, C001-REQ-0231, C001-REQ-0232, C001-REQ-0233, C001-REQ-0234]
satisfies_ac: []
verified_by: [C001-TS-02059, C001-TS-02060, C001-TS-02061, C001-TS-02062, C001-TS-02063, C001-TS-02064, C001-TS-02065, C001-TS-02066, C001-TS-02067]
components: [C001-COMP-002]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-016 — Usage and cost accounting per model

## Intent

Account token usage and estimated cost once per model response, per model and for the session,
from the prices of the model table; handle models without a price. The runtime reports these
totals in result messages (C001-T-019) and the budget limit reads them (C001-T-029).

- **Interfaces:** C001-IF-002 §3 (`Usage`, `ModelUsage`); C001-IF-015.
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/usage.rs` › usage accumulator | Counts each response once, keyed by response ID |
| add | `crates/oxigent-model/src/cost.rs` › cost estimate | Prices from the table; unknown price per C001-REQ-0234 |

## Preconditions

- C001-T-009 and C001-T-010 done.

## Step outline (no production code)

1. Accumulate input, output, cache-creation and cache-read tokens per model from final usage events, once per response (C001-REQ-0233).
2. Compute cost per model and session total from table prices (C001-REQ-0231, C001-REQ-0232).
3. Apply the no-price rule of C001-REQ-0234 (cost reported as unknown, diagnostics warning).
4. Expose the turn view (C001-REQ-0230) and the session view.

## Verification

- `cargo test -p oxigent-model usage cost`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] Progress reported
