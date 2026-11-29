---
id: "C001-T-024"
title: "Partial messages and raw stream events"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-023]
implements: [C001-REQ-0123, C001-REQ-0124, C001-REQ-0125, C001-REQ-0126]
satisfies_ac: []
verified_by: [C001-TS-01031, C001-TS-01044, C001-TS-01045, C001-TS-01046, C001-TS-01047, C001-TS-01048]
components: [C001-COMP-003]
risk_refs: []
estimate: M
report: { commit: c4fd0df, completed_at: 2026-11-30, notes: "raw events forwarded as stream events when enabled, message before its stop event, synthetic message_stop on a cut stream" }
---

# C001-T-024 — Partial messages and raw stream events

## Intent

With the partial-messages option on, forward every raw stream event as a stream-event message,
unknown types included, while still emitting the complete assistant messages; close a cut response
stream with a synthetic `message_stop`; emit no stream events by default.

- **Interfaces:** C001-IF-002 §3 (stream-event variant); C001-IF-014 §5.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** this task also runs C001-TS-01031 (from C001-T-006, C001-TC-022) and C001-TS-01044 as its extension of C001-TC-010 (from C001-T-012). It runs the transport-failure row of C001-TS-01047; the interrupt and cancel rows of that scenario run in C001-TC-028 (C001-T-030, rule 4 of §8).
- **DoD:** C001-DOD-001.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/session/turn.rs` › event forwarding | Option-controlled forwarding |
| add | `crates/oxigent-core/tests/partial_messages.rs` › tests | Default off, on, unknown events, cut stream; C001-TS-01031; the transport-failure row of C001-TS-01047; C001-TS-01044 as the extension of C001-TC-010 |

## Preconditions

- C001-T-023 done.

## Step outline (no production code)

1. Add the option flag to the session configuration (builder setter lands with C001-T-027).
2. Forward raw events in arrival order before the corresponding complete message (C001-REQ-0123, C001-REQ-0124).
3. On a cut stream, emit a `message_stop` stream event before the failure handling (C001-REQ-0125).
4. Assert that no stream event appears when the option is off (C001-REQ-0126).

## Verification

- `cargo test -p oxigent-core --test partial_messages`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] Progress reported
