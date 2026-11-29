---
id: "C001-T-021"
title: "Test tools and hooks: delayed, panicking and failing tools, recording handlers and sink"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-020]
implements: [C001-REQ-0311]
satisfies_ac: []
verified_by: [C001-TS-03024]
components: [C001-COMP-004]
risk_refs: []
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-021 — Test tools and hooks

## Intent

Give the acceptance tests of CAP-01, CAP-03 and CAP-07 the controllable doubles they need: a
delayed-tool hook that blocks until released or cancelled (interrupt, concurrency and NFR-002
tests), tools that panic, return errors or report their cancellation, and recording permission
handler, trust handler and diagnostics sink. All live in `oxigent-it` and use only public traits.

- **Interfaces:** C001-IF-001 §7, §8, §9, §12.
- **DoD:** C001-DOD-001, C001-DOD-003, C001-DOD-015 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/src/tools.rs` › `DelayedTool`, `PanickingTool`, `FailingTool`, `CancellationProbe` | Built on the public `Tool` trait |
| add | `crates/oxigent-it/src/handlers.rs` › recording permission and trust handlers, scripted answers | Public handler traits |
| add | `crates/oxigent-it/src/sink.rs` › recording `DiagnosticSink` | Captures all levels for assertions and the canary test |

## Preconditions

- C001-T-020 done; handler traits are stubbed in `oxigent` until C001-T-045 and C001-T-035 complete them.

## Step outline (no production code)

1. Implement the delayed tool with a release handle and an observable "started" and "cancelled" state.
2. Implement the panicking and failing tools and the cancellation probe (C001-REQ-0311).
3. Implement recording handlers with scripted answers and call logs.
4. Self-tests for each double.

## Verification

- `cargo test -p oxigent-it tools handlers sink`

## Done when

- [ ] Each double has a self-test
- [ ] The doubles use public API only
- [ ] Progress reported
