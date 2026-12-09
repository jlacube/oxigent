---
id: "C001-T-132"
title: "Scope of the one error enum over the facade and the conversion of protocol errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-018, C001-T-027, C001-T-030, C001-T-037]
implements: [C001-REQ-0144]
satisfies_ac: []
verified_by: [C001-TS-01087, C001-TS-01109]
components: [C001-COMP-014, C001-COMP-001]
risk_refs: []
estimate: S
report: { commit: 38cb0c0, completed_at: 2026-12-02, notes: "From<RuleParseError>; TS-01109 in error_scope.rs; TS-01087 error-surface check in signature-sheets (doc job)" }
---

# C001-T-132 — Scope of the one error enum over the facade and the conversion of protocol errors

## Intent

Defect D-003 (Q-errscope-01, 10-spec questions-log Round 17) scoped C001-TS-01087 to the public
functions, methods and streams defined in `oxigent`; the items `oxigent` re-exports from
`oxigent-protocol` keep their own error types, and `ProtocolError` and `RuleParseError` convert
into `oxigent::Error` with `From` (C001-IF-001 §13 "Scope of the one error enum"). C001-T-018 adds
`Error::Protocol` (ERR-INP-002) and `From<ProtocolError>`. This task adds `From<RuleParseError>`,
whose source type C001-T-037 builds, and runs both scenarios where their parts exist:
C001-TS-01087 lists `Client::connect`, `Client::send`, `OptionsBuilder::build` and the `query`
stream, which C001-T-027 builds (it depends on C001-T-018), and `Client::interrupt`, which
C001-T-030 builds (plan critic CR-25); C001-TS-01109
parses a rule with the grammar of C001-T-037 (C001-M-03). Neither can run in C001-T-018
(`10-strategy.md` §1, "A scenario runs where all its parts exist"; no task depends on a later
milestone).

- **Interfaces:** C001-IF-001 §13; C001-IF-002 §1 "Errors"; `errors.md` ERR-INP-002, ERR-CFG-011.
- **No `From<IdParseError>`:** C001-REQ-0144 names the conversions from `ProtocolError` and `RuleParseError` only (critic CR-44); a session ID that is not a UUID stays `Error::SessionNotFound` (C001-IF-001 §13).
- **Where the scenarios run (`60-test-plan.md` §4, C001-TC-016):** C001-TS-01109 in `crates/oxigent/tests/error_scope.rs` on Linux, macOS and Windows; C001-TS-01087 as an error-surface check of `scripts/ci/signature-sheets` in the `doc` job on Linux, because it reads the rustdoc JSON that only the pinned nightly of that job produces.
- **DoD:** C001-DOD-001, C001-DOD-033.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/error.rs` › `impl From<RuleParseError> for Error` | `Error::Config` with option "permission_rule" and `ConfigErrorKind::InvalidRule` holding the rule and the reason (ERR-CFG-011) |
| add | `crates/oxigent/tests/error_scope.rs` › tests | C001-TS-01109 with an application function written against the public API only, returning `Result<(), oxigent::Error>`, for both rows (C001-TC-016 extension) |
| modify | `scripts/ci/signature-sheets/src/main.rs` › error-surface check (created by C001-T-008) | C001-TS-01087: from the rustdoc JSON of `oxigent` that the `doc` job already builds with its pinned nightly, list every public function and method defined in `oxigent` that returns `Result` and the item type of every public stream, leave out the items re-exported from `oxigent-protocol`, compare each error type with `oxigent::Error`, and assert the five items the scenario names are in the list (C001-TC-016 extension; `60-test-plan.md` §4) |

## Preconditions

- C001-T-018 done with `Error::Protocol` and `From<ProtocolError>`; C001-T-027, C001-T-030 (resumed, `Client::interrupt`) and C001-T-037 done.

## Step outline (no production code)

1. Implement the conversion of `RuleParseError` as C001-IF-001 §13 states; the text is `invalid permission rule <rule>: <reason>`.
2. Write C001-TS-01109: both rows apply `?` in an application function; check the variant, `code()` and the text.
3. Write C001-TS-01087 as a check of the signature-sheet checker on the rustdoc JSON of `oxigent`: the rustdoc JSON format is pinned to the nightly of the `doc` job, so the check runs there, on Linux only; leave out the items re-exported from `oxigent-protocol`; assert every error type is `oxigent::Error` and the five named items are in the list.
4. Make the check fail the `doc` job, so a later public function of the facade that returns another error type fails CI.

## Verification

- `cargo test -p oxigent --test error_scope`
- `cargo test -p oxigent error`
- The `doc` job step "Signature sheets" (`cargo +stable run --locked --manifest-path scripts/ci/signature-sheets/Cargo.toml` after the rustdoc JSON step with `nightly-2026-11-28`), green on the pull request

## Done when

- [ ] C001-TS-01109 passes on Linux, macOS and Windows (C001-DOD-001)
- [ ] C001-TS-01087 passes on Linux in the `doc` job, and a deliberately wrong error type in a local trial run fails it
- [ ] Progress reported
