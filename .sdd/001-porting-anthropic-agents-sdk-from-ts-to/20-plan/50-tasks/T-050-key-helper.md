---
id: "C001-T-050"
title: "Key helper: run, refresh after authentication failure, slow warning and failure bound"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-015, C001-T-017, C001-T-034, C001-T-049]
implements: [C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210]
satisfies_ac: []
verified_by: [C001-TS-02014, C001-TS-02015, C001-TS-02017, C001-TS-02018, C001-TS-02019, C001-TS-02020, C001-TS-02021, C001-TS-02022, C001-TS-02084]
components: [C001-COMP-010, C001-COMP-016]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-050 — Key helper

## Intent

Obtain the API key from the key helper (option or `apiKeyHelper` settings key, trusted folders
only) through the process runner, treat its output as a secret, refresh it after an authentication
failure, warn about a slow helper, and end the turn after repeated helper failures.

- **Interfaces:** C001-IF-001 §5; C001-IF-012 §9; C001-IF-014 §7.
- **Oracle:** C001-TS-02016 runs in C001-T-096.
- **DoD:** C001-DOD-002, C001-DOD-016 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/credential/helper.rs` › helper runner and cache | Process runner, timeout, `Secret` output |
| modify | `crates/oxigent-core/src/credential.rs` › helper source in the precedence | Settings key from C001-T-034 |
| add | `crates/oxigent-core/tests/key_helper.rs` › tests with script helpers | Every scenario |

## Preconditions

- C001-T-015, C001-T-017, C001-T-034 and C001-T-049 done.

## Step outline (no production code)

1. Run the helper through the process runner with the session environment; trim and wrap its output in `Secret` (C001-REQ-0207).
2. On an authentication failure, rerun the helper once and retry the request (C001-REQ-0208).
3. Warn when the helper exceeds the slow threshold (C001-REQ-0209); kill its tree at the timeout.
4. After the repeated-failure bound end the turn with the result of C001-REQ-0210; error texts name the source, never the output.

## Verification

- `cargo test -p oxigent-core --test key_helper`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] No helper output appears in diagnostics or errors
- [ ] Progress reported
