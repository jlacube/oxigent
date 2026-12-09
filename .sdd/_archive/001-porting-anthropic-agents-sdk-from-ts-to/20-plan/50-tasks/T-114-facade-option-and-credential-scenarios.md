---
id: "C001-T-114"
title: "Facade option, start-error and credential scenarios"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-027]
implements: [C001-REQ-0201, C001-REQ-0203, C001-REQ-0206, C001-REQ-0235, C001-REQ-0236, C001-REQ-0237, C001-REQ-0238]
satisfies_ac: []
verified_by: [C001-TS-02002, C001-TS-02073, C001-TS-02074, C001-TS-02076, C001-TS-02077, C001-TS-02078, C001-TS-02081, C001-TS-02007, C001-TS-02012, C001-TS-02013]
components: [C001-COMP-014, C001-COMP-002, C001-COMP-010]
risk_refs: [C001-RISK-025]
estimate: M
report: { commit: c927bae, completed_at: 2026-11-30, notes: "CAP-02 option, start-error and credential scenarios in facade.rs; no production change" }
---

# C001-T-114 — Facade option, start-error and credential scenarios

## Intent

Run, as written, the CAP-02 scenarios that observe what only the facade does: the options builder
and its errors, the `Debug` output of the options, and the start errors of `query()` and
`Client::connect` (`60-test-plan.md` §8 rule 1). Their rules are built by C001-T-013 (base URL,
headers), C001-T-014 (thinking budget), C001-T-015 (retry policy) and C001-T-017 (credential
precedence); C001-T-027 maps them onto the builder. This task was split from C001-T-027 by the plan
re-review to keep the facade within the L cap (critic CR-14).

- **C001-TC-025 (`facade.rs`):** C001-TS-02002 (the key absent from the options' `Debug` output), C001-TS-02073 and C001-TS-02074 (retry policy rejected and accepted), C001-TS-02076 and C001-TS-02077 (base-URL option rejected and accepted), C001-TS-02078 (`ANTHROPIC_BASE_URL` failing the start of `query()` and `Client::connect`), C001-TS-02081 (thinking budget).
- **Extension of C001-TC-015 (`facade.rs`):** C001-TS-02007 (Claude Code credentials are not a source), C001-TS-02012 and C001-TS-02013 (no credential: `query()` and `Client`).
- **Interfaces:** C001-IF-001 §3, §4, §5, §13; C001-IF-014 §2, §7.
- **DoD:** C001-DOD-001, C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/tests/facade.rs` › integration tests (created by C001-T-027) | The CAP-02 option and start-error scenarios of C001-TC-025 and the C001-TC-015 extension, against the mock Messages API server through the base-URL option |

## Preconditions

- C001-T-027 done (through it C001-T-013 to C001-T-015, C001-T-017 and the options builder).

## Step outline (no production code)

1. Write one test per scenario or example row; for start errors assert the typed error and that the mock server's request log is empty.
2. Assert the `Debug` output of the options holds no part of the key (C001-TS-02002).
3. Run the credential rows with a scrubbed process environment per test so host variables cannot leak in.
4. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent --test facade`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-002)
- [ ] No start-error test records a request at the mock server
- [ ] Progress reported
