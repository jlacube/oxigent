---
id: "C001-T-076"
title: "Compaction failure bounds: prompt too long, refill breaker and failed summary"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-074]
implements: [C001-REQ-1011, C001-REQ-1012, C001-REQ-1013, C001-REQ-1014, C001-REQ-1015]
satisfies_ac: []
verified_by: [C001-TS-1036, C001-TS-1037, C001-TS-1038, C001-TS-1039, C001-TS-1040, C001-TS-1041, C001-TS-1042, C001-TS-1043, C001-TS-1044, C001-TS-1045, C001-TS-1046, C001-TS-1047]
components: [C001-COMP-008]
risk_refs: []
estimate: M
report: { commit: 775d0bc, completed_at: 2026-12-04, notes: "REQ-1011/1012 triggers and the prompt_too_long and api_error endings were built in C001-T-074; this task adds the refill breaker (REFILL_LIMIT 3: the first response after each of 3 consecutive compactions of a turn reaching the threshold ends the turn as rapid_refill_breaker, count reset per turn) and the summary request rejected as too long ending as prompt_too_long; errors texts state the prompt is too long / the window refilled; TS-1036..1047 in oxigent-core/tests/compaction_failures.rs (session level in oxigent-core rather than in context/compact.rs, where the flow lives in the session); workspace 1393 passed (-j 1, 2 threads), clippy clean" }
---

# C001-T-076 — Compaction failure bounds

## Intent

Bound every compaction failure: compact once when a request exceeds the context window, compact
after the stop reason `model_context_window_exceeded`, end the turn when the prompt stays too long,
stop repeated compactions that refill the window, and end the turn when the summary request fails.

- **Interfaces:** C001-IF-014 §7; C001-IF-002 §5.
- **DoD:** C001-DOD-010.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/context/compact.rs` › failure paths | Prompt-too-long, refill breaker, summary failure |
| add | `crates/oxigent-core/tests/compaction_failures.rs` › tests | Every scenario |

## Preconditions

- C001-T-074 done.

## Step outline (no production code)

1. On a prompt-too-long response, compact once and retry (C001-REQ-1011); after `model_context_window_exceeded`, compact (C001-REQ-1012).
2. If the prompt is still too long, end with the result of C001-REQ-1013.
3. Count compactions that refill the window and stop at the breaker (C001-REQ-1014).
4. End the turn on a failed summary request (C001-REQ-1015).

## Verification

- `cargo test -p oxigent-core --test compaction_failures`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-010)
- [ ] Progress reported
