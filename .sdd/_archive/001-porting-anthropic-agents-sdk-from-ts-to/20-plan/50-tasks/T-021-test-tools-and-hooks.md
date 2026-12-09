---
id: "C001-T-021"
title: "Test tools and hooks: delayed, panicking and failing tools, recording handlers and sink"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-020]
implements: [C001-REQ-0311]
satisfies_ac: []
verified_by: [C001-TC-019]
components: [C001-COMP-004]
risk_refs: []
estimate: S
report: { commit: 114ee57, completed_at: 2026-11-30, notes: "DelayedTool, PanickingTool, FailingTool, CancellationProbe; stub permission/trust handler traits; recording handlers and sink, each self-tested" }
---

# C001-T-021 — Test tools and hooks

## Intent

Give the acceptance tests of CAP-01, CAP-03 and CAP-07 the controllable doubles they need: a
delayed-tool hook that blocks until released or cancelled (interrupt, concurrency and NFR-002
tests), tools that panic, return errors or report their cancellation, and recording permission
handler, trust handler and diagnostics sink. All live in `oxigent-it` and use only public traits.

- **Interfaces:** C001-IF-001 §7, §8, §9, §12.
- **Scenario (`60-test-plan.md` §8, critic CR-12):** C001-TS-03024 needs interrupt, cancel and drop, so it runs in the C001-T-030 extension of C001-TC-019 (`interrupt.rs`); this task owns the self-tests of C001-TC-019.
- **Stub handler traits (`60-test-plan.md` §8 "Known weak spots", §11 item 45):** the public permission handler trait is completed by C001-T-045 (C001-M-03) and the trust handler trait by C001-T-035. Until then the recording handlers implement the stub traits named in Targets, and their C001-TC-019 self-tests check them against those stubs only; no C001-M-02 scenario observes a permission callback. C001-T-045 adapts the recording permission handler and re-runs its self-test against the public trait, and C001-T-035 does the same for the recording trust handler, before any C001-M-03 scenario uses them.
- **DoD:** C001-DOD-001, C001-DOD-003, C001-DOD-015 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/src/tools.rs` › `DelayedTool`, `PanickingTool`, `FailingTool`, `CancellationProbe` | Built on the public `Tool` trait |
| add | `crates/oxigent/src/permission.rs` › stub `PermissionHandler` trait | Placeholder with the `decide` method of C001-IF-001 §8 over minimal request and decision types; no session calls it; C001-T-045 replaces it with the public trait |
| add | `crates/oxigent/src/trust.rs` › stub `TrustHandler` trait | Placeholder for C001-IF-001 §9; no session calls it; C001-T-035 replaces it with the public trait |
| add | `crates/oxigent-it/src/handlers.rs` › recording permission and trust handlers, scripted answers | Implement the two stub traits above; adapted to the public traits by C001-T-045 and C001-T-035 |
| add | `crates/oxigent-it/src/sink.rs` › recording `DiagnosticSink` | Captures all levels for assertions and the canary test |

## Preconditions

- C001-T-020 done; this task stubs the handler traits in `oxigent` (Targets) until C001-T-045 and C001-T-035 complete them.

## Step outline (no production code)

1. Implement the delayed tool with a release handle and an observable "started" and "cancelled" state.
2. Implement the panicking and failing tools and the cancellation probe (C001-REQ-0311).
3. Add the stub permission and trust handler traits in `oxigent`; implement the recording handlers on them with scripted answers and call logs.
4. Self-tests for each double.

## Verification

- `cargo test -p oxigent-it tools handlers sink`

## Done when

- [ ] Each double has a self-test
- [ ] The doubles use public API only (the recording handlers through the stub traits until C001-T-045 and C001-T-035)
- [ ] Progress reported
