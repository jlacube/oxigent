---
id: "C001-T-009"
title: "Model-client seam and the mocked model client"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-007]
implements: [C001-REQ-0102, C001-NFR-001]
satisfies_ac: []
verified_by: [C001-TS-01003, C001-TS-01004]
components: [C001-COMP-002]
risk_refs: []
estimate: M
report: { commit: 5a72cc2, completed_at: 2026-11-29, notes: "seam trait + IF-014 §7 classification, mock client behind feature mock; scenarios run via query() in T-028" }
---

# C001-T-009 — Model-client seam and the mocked model client

## Intent

Define the internal model-client seam of C001-IF-014 §1 (send one request, return a stream of raw
events or a classified failure, honour cancellation) and the mocked model client that implements
it. Every agent-loop test and the C001-NFR-001 benchmark run on this seam, so the runtime never
needs a subprocess or a network to be tested (C001-REQ-0102).

- **Interfaces:** C001-IF-014 §1, §5.
- **Constraints:** C001-CON-12 (seam is internal, `#[doc(hidden)]`), C001-CON-14.
- **DoD:** C001-DOD-001, C001-DOD-014 (benchmark seam).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/seam.rs` › model-client trait, `ModelRequest`, `RawEvent`, `ModelFailure` | Internal seam |
| add | `crates/oxigent-model/src/mock.rs` › mocked model client | Scripted responses (events, delays on the tokio clock, failures), records every request; behind the non-default feature `mock` |
| add | `crates/oxigent-model/tests/mock.rs` › tests | Script, record, cancel |

## Preconditions

- C001-T-007 done.

## Step outline (no production code)

1. Define the seam trait with one async operation and a cancellation input, and the failure classification enum of C001-IF-014 §7 as data.
2. Implement the mocked client: a queue of scripted turns, each a list of raw events or a failure, optional per-event delays, a request log readable by tests.
3. Expose the mock through the `mock` feature used only as a dev-dependency by `oxigent-core`, `oxigent-tools`, `oxigent` and `oxigent-it`.
4. Tests show that a cancelled call drops its stream at once and that no process is spawned.

## Verification

- `cargo test -p oxigent-model --features mock`
- `cargo tree -p oxigent -e features` shows `mock` absent from normal builds

## Done when

- [ ] The seam-level tests show no process spawned on Linux, macOS and Windows; the scenarios in `verified_by` run end to end through `query()` in `crates/oxigent-it/tests/in_process.rs` (C001-TC-007), which C001-T-028 writes once `query()` and the tool-use cycle exist
- [ ] The seam and the mock carry no public semver promise and no type of them reaches `oxigent`'s public API
- [ ] Progress reported
