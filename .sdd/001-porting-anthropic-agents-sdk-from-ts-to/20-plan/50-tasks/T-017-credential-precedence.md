---
id: "C001-T-017"
title: "Credential precedence, credential source and the Secret type"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-007]
implements: [C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-NFR-003]
satisfies_ac: []
verified_by: [C001-TS-02004, C001-TS-02005, C001-TS-02006, C001-TS-02007, C001-TS-02011, C001-TS-02012, C001-TS-02013, C001-TS-02068, C001-TS-02069]
components: [C001-COMP-010]
risk_refs: [C001-RISK-025]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-017 — Credential precedence, credential source and the Secret type

## Intent

Select the session credential by the fixed precedence of C001-REQ-0203 (empty counts as unset),
report its source for the init message, fail the start without one, and carry every secret in a
`Secret` type whose `Debug` and `Display` are redacted. The key-helper source is wired in
C001-T-050; the `apiKeyHelper` settings key arrives with C001-T-034.

- **Interfaces:** C001-IF-001 §5; C001-IF-014 §2.
- **DoD:** C001-DOD-002, C001-DOD-016 (redaction feeds the canary test).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/credential.rs` › resolver, `CredentialSource` | Precedence over options, environment and settings inputs |
| add | `crates/oxigent-core/src/secret.rs` › `Secret` | Redacted formatting, zeroised on drop where cheap |
| add | `crates/oxigent-core/tests/credential.rs` › tests | Precedence table, empty values, missing credential |

## Preconditions

- C001-T-007 done.

## Step outline (no production code)

1. Model the sources in the order of C001-REQ-0203 and pick the first non-empty one.
2. Return the source for the init message (C001-REQ-0205) and a typed missing-credential error before any request (C001-REQ-0206).
3. Implement `Secret` with redacted `Debug` and `Display`; use it for API key, bearer token, helper output and `env` values.
4. Unit tests over the full precedence table; a test asserts redaction in `{:?}` and `{}`.

## Verification

- `cargo test -p oxigent-core credential secret`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] No public type prints a secret in `Debug` or `Display`
- [ ] Progress reported
