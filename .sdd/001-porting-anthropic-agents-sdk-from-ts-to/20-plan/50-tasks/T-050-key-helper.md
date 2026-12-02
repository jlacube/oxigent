---
id: "C001-T-050"
title: "Key helper: run, refresh after authentication failure, slow warning and failure bound"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: blocked
depends_on: [C001-T-015, C001-T-017, C001-T-034, C001-T-049]
implements: [C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210]
satisfies_ac: []
verified_by: [C001-TS-02014, C001-TS-02015, C001-TS-02017, C001-TS-02018, C001-TS-02019, C001-TS-02020, C001-TS-02021, C001-TS-02022, C001-TS-02084, C001-TS-01054, C001-TS-02004, C001-TS-02005, C001-TS-02006, C001-TS-02011, C001-TS-02068, C001-TS-02069, C001-TS-0830, C001-TS-0832, C001-TS-0848]
components: [C001-COMP-010, C001-COMP-016]
risk_refs: []
estimate: L
report: { commit: 4f4cb87, completed_at: null, notes: "blocked: Spec defect D-009: the canary step of C001-TS-02020 conflicts with the ERR-DIAG-009 warning text that names the command; all other scenarios green in CI (ef24c6d)" }
---

# C001-T-050 — Key helper

## Intent

Obtain the API key from the key helper (option or `apiKeyHelper` settings key, trusted folders
only) through the process runner, treat its output as a secret, refresh it after an authentication
failure, warn about a slow helper, and end the turn after repeated helper failures.

- **Interfaces:** C001-IF-001 §5; C001-IF-012 §9; C001-IF-014 §7.
- **Oracle:** C001-TS-02016 runs in C001-T-096.
- **Credential scenarios (`60-test-plan.md` §8, critic CR-12):** the precedence and init scenarios whose rows include the key-helper option or the settings `apiKeyHelper` key (C001-TS-02004 to C001-TS-02006, C001-TS-02011, C001-TS-02068, C001-TS-02069) run here, as the extension of C001-TC-015; so does the key-helper row of C001-TS-01054 (C001-TC-049). With 19 scenarios (C001-TS-0830, C001-TS-0832 and C001-TS-0848 below included) the estimate is L (was M, critic CR-14).
- **Re-run of C001-TS-0830 (`60-test-plan.md` §8 "Known weak spots", §11 items 44 and 61):** in C001-T-036 the "no key helper runs" step of C001-TS-0830 (C001-TC-034) passes trivially, because no key helper exists before this task. This task re-runs the scenario with a real script helper configured through `apiKeyHelper` in the untrusted project file; the helper writes a marker file when it runs. It does the same for the key-helper step of the last row of C001-TS-0848 (the cloned local file); it also runs the `apiKeyHelper` row of C001-TS-0832 with a real helper in the trusted project file, which cannot pass before this task. C001-T-036 keeps the three scenarios without those parts; each counts when both tasks are done (`60-test-plan.md` §8 rule 4).
- **Spec revision of 2026-12-02 (defect D-009; Q-keyhelpertext-01, 10-spec questions-log Round 17):** the warning `auth.key_helper_slow` (ERR-DIAG-009) names the helper by its credential source, `option:key_helper` or `settings:apiKeyHelper` (C001-IF-003 `CredentialSource`), never by its command, which can carry secrets. C001-TS-02020 checks the exact text per source and that no record holds the command or its output. The task resumes with that code change (step 3) and the revised C001-TS-02020; the other scenarios are unchanged.
- **DoD:** C001-DOD-001, C001-DOD-002, C001-DOD-008, C001-DOD-016 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/credential/helper.rs` › helper runner and cache | Process runner, timeout, `Secret` output |
| modify | `crates/oxigent-core/src/credential.rs` › helper source in the precedence | Settings key from C001-T-034 |
| add | `crates/oxigent/tests/key_helper.rs` › tests with script helpers | Every scenario, through `query()` on the facade; the extension of C001-TC-015; the key-helper row of C001-TS-01054 (C001-TC-049); the `apiKeyHelper` row of C001-TS-0832 with a real helper in the trusted project file |
| modify | `crates/oxigent/tests/sensitive_keys.rs` › C001-TS-0830 test (created by C001-T-036; the query-level half of C001-TC-034) | The untrusted `.claude/settings.json` configures a real script key helper that writes the scenario's marker file "/tmp/helper-ran" (mapped to a per-test temporary directory) when run; the test asserts the marker is absent; the last row of C001-TS-0848 with a real helper in the untrusted local file. `crates/oxigent-core/tests/sensitive_keys.rs` holds the engine-level rows of C001-T-036 and is not changed |

## Preconditions

- C001-T-015, C001-T-017, C001-T-034 and C001-T-049 done; C001-T-036 done (C001-M-03 exit) with the C001-TS-0830 test in `crates/oxigent/tests/sensitive_keys.rs`.
- Resumed after the spec revision of 2026-12-02 (defect D-009): `crates/oxigent/tests/key_helper.rs` already holds the tests written before the block. Plan critic CR-24 corrected the file paths of this task to where the code has them.

## Step outline (no production code)

1. Run the helper through the process runner with the session environment; trim and wrap its output in `Secret` (C001-REQ-0207).
2. On an authentication failure, rerun the helper once and retry the request (C001-REQ-0208).
3. Warn when the helper exceeds the slow threshold (C001-REQ-0209) with the text `key helper <credential source> took longer than 10 s` (`errors.md` ERR-DIAG-009), naming the source the helper came from, never its command; kill its tree at the timeout.
4. After the repeated-failure bound end the turn with the result of C001-REQ-0210; error texts name the source, never the output.

## Verification

- `cargo test -p oxigent --test key_helper`
- `cargo test -p oxigent --test sensitive_keys`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, C001-TS-01054 with its key-helper row (C001-DOD-001, C001-DOD-002)
- [ ] C001-TS-0830 (C001-TC-034) still passes with a real key helper configured in the untrusted project file, and the helper did not run (its marker file is absent) (C001-DOD-008)
- [ ] The `apiKeyHelper` row of C001-TS-0832 passes with a real helper in the trusted project file (the first model request carries its key), and the last row of C001-TS-0848 passes with a real helper in the untrusted local file that did not run (C001-DOD-008)
- [ ] No helper output and no helper command appears in diagnostics or errors (C001-TS-02020)
- [ ] Progress reported
