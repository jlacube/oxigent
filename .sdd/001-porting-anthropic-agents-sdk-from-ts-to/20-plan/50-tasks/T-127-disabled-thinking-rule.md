---
id: "C001-T-127"
title: "Leave out disabled thinking by the model table's rule"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: blocked
depends_on: [C001-T-116, C001-T-126]
implements: [C001-REQ-0219]
satisfies_ac: []
verified_by: [C001-TS-02095, C001-TS-02096]
components: [C001-COMP-002]
risk_refs: [C001-RISK-009]
estimate: S
report: { commit: bfe2645, completed_at: null, notes: "rule implemented; TS-02095 module and query() rows pass; TS-02096 module level passes; blocked: D-015 on C001-TS-02096 (no release model can express it through query())" }
---

# C001-T-127 — Leave out disabled thinking by the model table's rule

## Intent

Apply the per-model `thinking.disabled` rule of C001-IF-015 when the request assembly of C001-T-014
builds a request with the thinking mode disabled: `accepted` or absent sends `{"type": "disabled"}`,
`rejected` leaves it out, `up_to_effort_high` leaves it out only when the request carries the
effort `xhigh` or `max`; every leave-out gives the warning `model.unsupported_parameter`
(ERR-DIAG-010) naming the thinking parameter (C001-REQ-0219; Q-modeltable-01, defect D-002). An
effort level that the table does not offer is left out first and does not count against disabled
thinking. C001-T-014 is done, so the change is a new task.

- **Interfaces:** C001-IF-014 §3; C001-IF-015 `thinking.disabled`; `errors.md` ERR-DIAG-010.
- **Scenarios:** C001-TS-02095 is a `@mock-http` query, so it runs with the request-shape scenarios of C001-T-116 (C001-TC-012, `request_shape.rs`); this task depends on it for that file and its harness. C001-TS-02096 is a module-level (`@unit`) scenario in `crates/oxigent-model/tests/request.rs`, because no release model has the table entry it needs and `query()` takes no other table (D-015, Q-ts02096level-01).
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-model/src/request.rs` › thinking and effort mapping (created by C001-T-014) | Decide effort first, then disabled thinking by the table rule and the effort actually sent |
| modify | `crates/oxigent-model/tests/request.rs` › golden bodies (created by C001-T-014) | One golden body per rule and effort of C001-TS-02095; C001-TS-02096 (`@unit`) as written, against a model table built by the test in the C001-IF-015 form, checking the assembled body and the left-out parameters that request assembly returns |
| modify | `crates/oxigent-it/tests/request_shape.rs` › tests (created by C001-T-116) | C001-TS-02095 only, against `mock-api` with the recording diagnostics sink. Each row runs on a model of the release table whose entry has the row's `thinking.disabled` rule and offers every effort level, the same way the existing unsupported-parameter tests (C001-TS-02036) use release models; these are not test entries (`query()` takes no other table, D-015). When such an entry changes, C001-RISK-009 applies |

## Preconditions

- C001-T-116 and C001-T-126 done.
- 10-spec G2 and G3 approved again after Rounds 25 and 26 (D-015).

## Step outline (no production code)

1. Order the mapping: resolve the effort level against the table (left out with its warning when unsupported, C001-REQ-0219), then decide disabled thinking with the effort that remains.
2. Leave out `{"type": "disabled"}` for `rejected`, and for `up_to_effort_high` with effort `xhigh` or `max`; emit one ERR-DIAG-010 warning naming the thinking parameter; keep the effort in the request.
3. Keep the behaviour for a model absent from the table unchanged (C001-TS-02037).
4. Write the golden bodies and C001-TS-02096 in `crates/oxigent-model/tests/request.rs`, and C001-TS-02095 in `request_shape.rs`.

## Verification

- `cargo test -p oxigent-model request`
- `cargo test -p oxigent-it --test request_shape`

## Done when

- [ ] C001-TS-02095 and C001-TS-02096 pass on Linux, macOS and Windows; the other scenarios of C001-TC-012 still pass (C001-DOD-002)
- [ ] Progress reported
