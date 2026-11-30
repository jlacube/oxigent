---
id: "C001-T-027"
title: "Facade: query(), Client, MessageStream and the options builder"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-014, C001-T-015, C001-T-017, C001-T-018, C001-T-019]
implements: [C001-REQ-0147, C001-REQ-0148, C001-REQ-0149, C001-REQ-0150]
satisfies_ac: []
verified_by: [C001-TS-01091, C001-TS-01092, C001-TS-01093, C001-TS-01094, C001-TS-01095, C001-TS-01096]
components: [C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: dfdd544, completed_at: 2026-11-30, notes: "query/Client/MessageStream/OptionsBuilder with validation, facade value types, session start wiring; TS-01091..01096; settings setters, interrupt, set_permission_mode left to their tasks" }
---

# C001-T-027 — Facade: query(), Client, MessageStream and the options builder

## Intent

Expose the public entry points of C001-IF-001: `query()`, `Client::connect`, `MessageStream`, the
typed options builder with its defaults (§15) and its validation in one place, re-exports of the
protocol types, and the wiring of core, model and tools. Polling outside a tokio runtime yields
`Error::RuntimeUnavailable` (C001-CON-15). Facade tests run against the mock Messages API server
through the base-URL option.

- **Interfaces:** C001-IF-001 §1 to §3, §15.
- **Constraints:** C001-CON-12, C001-CON-15.
- **CAP-02 scenarios of the builder (`60-test-plan.md` §8 rule 1, §11 item 30, critic CR-12 and CR-14):** the option and start-error scenarios that the builder makes runnable (C001-TS-02002, C001-TS-02073, C001-TS-02074, C001-TS-02076 to C001-TS-02078 and C001-TS-02081 of C001-TC-025, and C001-TS-02007, C001-TS-02012, C001-TS-02013 of the C001-TC-015 extension) are split into C001-T-114, which depends on this task, so that this task stays within the L cap; this task builds the validation they check.
- **DoD:** C001-DOD-001, C001-DOD-033 (feeds), DOD-G-03.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/query.rs` › `query()` | One-shot entry point |
| add | `crates/oxigent/src/client.rs` › `Client`, `MessageStream` | Multi-turn handle; stream implements `futures_core::Stream` |
| add | `crates/oxigent/src/options.rs` › `Options`, `OptionsBuilder`, validation | Directory checks, defaults, all option validation errors |
| add | `crates/oxigent/tests/facade.rs` › integration tests and the `trybuild` driver | Against the mock Messages API server; one test runs `trybuild` compile-fail over `tests/ui/*.rs` |
| add | `crates/oxigent/tests/ui/` › compile-fail case for C001-TS-01096 and its expected `.stderr` | The string "5" passed to the max-turns setter is rejected with a type mismatch |
| modify | `crates/oxigent/Cargo.toml` › `[dev-dependencies]` | Add `trybuild` |

## Preconditions

- C001-T-014, C001-T-015, C001-T-017, C001-T-018 and C001-T-019 done.

## Step outline (no production code)

1. Implement the builder with the setters of C001-IF-001 §3; validation collects option errors raised by other tasks (retry policy, thinking budget, fallback models, base URL, compaction threshold, env entries) and returns the first as a typed error.
2. Reject missing directories (C001-REQ-0147); default the working directory (C001-REQ-0148); resolve relative additional directories (C001-REQ-0149).
3. Implement `query()` and `Client` on the session task of C001-T-019; detect a missing runtime and return `RuntimeUnavailable`.
4. Re-export protocol types; assert in a test that no internal crate type appears in the public API (rustdoc JSON check of C001-T-008).
5. Doctests for every public item.
6. Add the compile-fail suite of C001-TC-025: a `trybuild` driver in `facade.rs` over `tests/ui/*.rs` (each case builds as its own crate outside the workspace) and the C001-TS-01096 case. Pin the expected compiler output on Linux only (`#[cfg(target_os = "linux")]` on the driver), as for C001-TC-001. C001-T-028 adds its case to the same folder.

## Verification

- `cargo test -p oxigent`
- `cargo test -p oxigent --test facade` (Linux runs the compile-fail cases)
- `cargo test -p oxigent --doc`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] Every public item has a doctest (DOD-G-03)
- [ ] The signature-sheet checker finds every C001-IF-001 §2 and §3 item
- [ ] Progress reported
