---
id: "C001-T-017"
title: "Credential precedence, credential source and the Secret type"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-007]
implements: [C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-NFR-003]
satisfies_ac: []
verified_by: [C001-TC-015]
components: [C001-COMP-010]
risk_refs: [C001-RISK-025]
estimate: M
report: { commit: 20c4c30, completed_at: 2026-11-29, notes: "Secret (redacted, zeroed on drop), precedence resolver with CredentialSource, ERR-AUTH-001; key helper run in T-050" }
---

# C001-T-017 — Credential precedence, credential source and the Secret type

## Intent

Select the session credential by the fixed precedence of C001-REQ-0203 (empty counts as unset),
report its source for the init message, fail the start without one, and carry every secret in a
`Secret` type whose `Debug` and `Display` are redacted. The key-helper source is wired in
C001-T-050; the `apiKeyHelper` settings key arrives with C001-T-034.

- **Interfaces:** C001-IF-001 §5; C001-IF-014 §2.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the start-error scenarios of `query()` and `Client::connect` run in the C001-T-114 extension of C001-TC-015 (`facade.rs`); the rows with the key-helper option or the settings `apiKeyHelper` key run in its C001-T-050 extension (`key_helper.rs`, C001-M-04). This task owns the precedence function of C001-TC-015.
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

- [ ] The precedence function of C001-TC-015 passes on Linux, macOS and Windows for each row of the precedence table, empty values skipped, `CLAUDE_CODE_OAUTH_TOKEN` ignored and no source giving the missing-credential result; its scenarios count through the C001-T-114 and C001-T-050 extensions of C001-TC-015 (C001-DOD-002)
- [ ] No public type prints a secret in `Debug` or `Display`
- [ ] Progress reported
