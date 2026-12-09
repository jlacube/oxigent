---
id: "C001-T-016"
title: "Usage and cost accounting per model"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-009, C001-T-010]
implements: [C001-REQ-0230, C001-REQ-0231, C001-REQ-0232, C001-REQ-0233, C001-REQ-0234]
satisfies_ac: []
verified_by: [C001-TC-014]
components: [C001-COMP-002]
risk_refs: []
estimate: M
report: { commit: b906f73, completed_at: 2026-11-29, notes: "ResponseUsage from SSE, accumulator deduplicated by response ID, per-model cost incl. web search, unpriced model reported once" }
---

# C001-T-016 — Usage and cost accounting per model

## Intent

Account token usage and estimated cost once per model response, per model and for the session,
from the prices of the model table; handle models without a price. The runtime reports these
totals in result messages (C001-T-019) and the budget limit reads them (C001-T-029).

- **Interfaces:** C001-IF-002 §3 (`Usage`, `ModelUsage`); C001-IF-015.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** C001-TS-02059 to C001-TS-02067 observe usage and cost in the messages of a running turn, so they run in the C001-T-118 extension of C001-TC-014 (`usage_cost.rs`); this task owns the module-level part of C001-TC-014.
- **Spec revision of 2026-12-02 (Q-modeltable-01, defect D-002):** a model's `price_tiers` (C001-IF-015) price each request by its prompt tokens (C001-REQ-0232); the per-request pricing and C001-TS-02097, C001-TS-02098 are C001-T-128. The task stays done.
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

- [ ] The module-level part of C001-TC-014 passes on Linux, macOS and Windows: usage counted once per response ID, per-model accumulation, cost from the table prices with web-search requests, an unpriced model reported; its scenarios count through the C001-T-118 extension (C001-DOD-002)
- [ ] Progress reported
