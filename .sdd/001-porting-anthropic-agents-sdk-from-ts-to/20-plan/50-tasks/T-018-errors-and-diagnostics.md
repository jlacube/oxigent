---
id: "C001-T-018"
title: "Error enum, no-panic policy and the diagnostics sink"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-007]
implements: [C001-REQ-0144, C001-REQ-0145, C001-REQ-0146, C001-REQ-0151, C001-REQ-0152, C001-NFR-009]
satisfies_ac: []
verified_by: [C001-TS-01086]
components: [C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: c3ebf74, completed_at: 2026-12-02, notes: "Error::Protocol (ERR-INP-002) and From<ProtocolError> per revised IF-001 §13; TS-01087/01109 move to T-132" }
---

# C001-T-018 — Error enum, no-panic policy and the diagnostics sink

## Intent

Define `oxigent::Error` (C001-IF-001 §13: `thiserror`, extensible, `Send + Sync + 'static`) with
the error codes of errors.md §1, the in-band reporting of other turn failures, and the single
diagnostics mechanism: a `DiagnosticSink` trait, nothing written anywhere without a sink, optional
`tracing` forwarding behind a cargo feature. Add the clippy lints that keep library code free of
`unwrap`, `expect` and `panic!` on recoverable paths.

- **Interfaces:** C001-IF-001 §12, §13; errors.md §1, §5.
- **Constraints:** C001-CON-15 (`Error::RuntimeUnavailable`), C001-CON-18.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** C001-TS-01097 to C001-TS-01100 and C001-TS-01103 need the unpriced-model warning of C001-T-016 and a retried request, so they run in the C001-T-117 extension of C001-TC-016 (`diagnostics.rs`); C001-TS-01088 and C001-TS-01089 need session persistence (C001-TC-068, C001-T-067); C001-TS-01090 runs in C001-TC-097 only (C001-T-094).
- **Spec revision of 2026-12-02 (defect D-003; Q-errscope-01, 10-spec questions-log Round 17):** C001-TS-01087 covers the public items defined in `oxigent` only; the items re-exported from `oxigent-protocol` keep `ProtocolError`, `RuleParseError` and `IdParseError` (C001-IF-001 §13 "Scope of the one error enum"). This task resumes against that text and adds `Error::Protocol` (ERR-INP-002) with `From<ProtocolError>` (step 7). C001-TS-01087 lists items of the facade (C001-T-027 depends on this task) and C001-TS-01109 parses a rule with the grammar of C001-T-037 (C001-M-03), so both run in C001-T-132, which also adds `From<RuleParseError>`; this task keeps C001-TS-01086.
- **DoD:** C001-DOD-001, C001-DOD-021 (diagnostics stay in process), C001-DOD-024, C001-DOD-033.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/error.rs` › `Error`, `ErrorCode` | `#[non_exhaustive]`, codes of errors.md §1 |
| modify | `crates/oxigent/src/error.rs` › `Error::Protocol`, `impl From<ProtocolError> for Error` | Variant and conversion of C001-IF-001 §13, code ERR-INP-002, text `invalid message JSON: <reason>`; module-level test of the conversion |
| add | `crates/oxigent-core/src/diagnostics.rs` › internal dispatcher | Level filter, sink fan-out, no global state |
| add | `crates/oxigent/src/diagnostics.rs` › `DiagnosticSink` trait, `tracing` feature | Public trait of C001-IF-001 §12 |
| modify | `Cargo.toml` › workspace lints | `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic` denied in library crates outside tests |
| modify | `crates/oxigent-it/tests/ui/` › downstream fixture cases of C001-TC-001 (created by C001-T-006) | Add wildcard-arm matches on the system-subtype enum of C001-T-007 and on `oxigent::Error` (C001-TS-01042) |
| modify | `crates/oxigent-protocol/src/system.rs` › system-subtype enum; `crates/oxigent/src/error.rs` › `Error` | One `#[doc(hidden)]` variant each under the `cfg(oxigent_semver_probe)` probe of C001-T-006 |

## Preconditions

- C001-T-007 done.

## Step outline (no production code)

1. Write the error enum and its codes; implement `std::error::Error`; assert `Send + Sync + 'static` in a compile-time test.
2. Implement the diagnostics dispatcher with levels and the public sink trait; route nothing to standard output, standard error or files without a sink (C001-REQ-0152).
3. Add the `tracing` forwarding sink behind a non-default feature.
4. Define how turn failures other than API errors become result messages (C001-REQ-0145) as a shared helper used by C001-T-019.
5. Add the panic-free lints and fix the skeleton accordingly.
6. Extend the downstream fixture of C001-T-006 to the system-subtype and error enums so that the compile part of C001-TS-01042 covers all three enums the scenario names.
7. Add `Error::Protocol` and the conversion from `ProtocolError` (C001-IF-001 §13, `errors.md` ERR-INP-002); no function of `oxigent` returns the variant itself. Leave `From<RuleParseError>` to C001-T-132.

## Verification

- `cargo test -p oxigent-it --test downstream_compat` (Linux)

- `cargo test -p oxigent error diagnostics`
- `cargo test -p oxigent-core diagnostics`
- `cargo clippy --workspace -- -D warnings`

## Done when

- [ ] C001-TS-01086 and the module-level diagnostics checks of C001-TC-016 (record fields, levels, routing, redaction of a given record) pass on Linux, macOS and Windows; C001-TS-01087 and C001-TS-01109 count through C001-T-132, C001-TS-01097 to C001-TS-01100 and C001-TS-01103 count through the C001-T-117 extension, C001-TS-01088 and C001-TS-01089 through C001-TC-068, C001-TS-01090 through C001-TC-097 (C001-DOD-001)
- [ ] The error enum is `#[non_exhaustive]`, `Send`, `Sync` and `'static`
- [ ] A `ProtocolError` converts into `Error::Protocol` with code ERR-INP-002 (module level)
- [ ] The downstream fixture compiles unchanged with one probe variant added to each of the message, system-subtype and error enums
- [ ] Progress reported
