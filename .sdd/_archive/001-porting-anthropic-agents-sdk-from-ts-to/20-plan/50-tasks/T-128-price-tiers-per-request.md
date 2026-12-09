---
id: "C001-T-128"
title: "Price each request at its prompt-length tier"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-065, C001-T-118, C001-T-126]
implements: [C001-REQ-0232]
satisfies_ac: []
verified_by: [C001-TS-02097, C001-TS-02098]
components: [C001-COMP-002]
risk_refs: [C001-RISK-009]
estimate: S
report: { commit: b0a7b2f, completed_at: 2026-12-02, notes: "Per-request tier pricing via request_cost_usd; TS-02097 and TS-02098 pass" }
---

# C001-T-128 — Price each request at its prompt-length tier

## Intent

Estimate cost per request so that a model's `price_tiers` (C001-IF-015, Q-modeltable-01, defect
D-002) apply: a request whose prompt tokens (input + cache read + cache creation) exceed a tier's
threshold is priced, for all its input and output tokens, at that tier's input and output prices;
cache and web-search prices stay the base prices (C001-REQ-0232). Per-model cost and the session
total are sums of per-request costs. C001-T-016 is done, so the change is a new task.

- **Interfaces:** C001-IF-015 `price_tiers`; C001-IF-002 §3 (`Usage`, `ModelUsage`).
- **Scenarios:** C001-TS-02097 and C001-TS-02098 are `@mock-model` turns, so they run with the usage and cost scenarios of C001-T-118 (C001-TC-014, `usage_cost.rs`).
- **Same pricing everywhere:** every request goes through the one per-request pricing function, the secondary requests that the session ledger of C001-T-065 records included (C001-REQ-0627); the budget limit of C001-T-029 reads the same total.
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-model/src/cost.rs` › cost estimate (created by C001-T-016) | Price each response's usage at its tier when it is counted; accumulate per model and per session |
| modify | `crates/oxigent-model/src/usage.rs` › usage accumulator (created by C001-T-016) | Hands each response's usage to the pricing function once, keyed by response ID as before |
| modify | `crates/oxigent-core/tests/usage_cost.rs` › tests (created by C001-T-016, extended by C001-T-118) | C001-TS-02097 (five rows on the threshold) and C001-TS-02098 (two requests of one turn on different tiers) |

## Preconditions

- C001-T-065 (session ledger), C001-T-118 and C001-T-126 done.

## Step outline (no production code)

1. Compute the prompt tokens of each response's usage and select the tier through the lookup of C001-T-126.
2. Price input and output at the tier's prices, cache read, cache creation and web searches at the base prices; add the result to the model's and the session's cost.
3. Keep the unpriced-model rule of C001-REQ-0234 and the once-per-response rule of C001-REQ-0233.
4. Write the module-level threshold cases and the two scenarios, compared within 1e-9 USD.

## Verification

- `cargo test -p oxigent-model usage cost`
- `cargo test -p oxigent-core --test usage_cost`

## Done when

- [ ] C001-TS-02097 and C001-TS-02098 pass on Linux, macOS and Windows; the other scenarios of C001-TC-014 still pass (C001-DOD-002)
- [ ] Progress reported
