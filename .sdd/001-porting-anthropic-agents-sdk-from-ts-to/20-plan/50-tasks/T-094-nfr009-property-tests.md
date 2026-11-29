---
id: "C001-T-094"
title: "NFR-009 property tests on every malformed-input kind"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067, C001-T-073]
implements: [C001-NFR-009, C001-REQ-0146, C001-REQ-1112]
satisfies_ac: []
verified_by: [C001-TS-01090, C001-TS-1130]
components: [C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-007, C001-COMP-009]
risk_refs: [C001-RISK-021]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-094 — NFR-009 property tests on every malformed-input kind

## Intent

Consolidate the property tests of C001-NFR-009 to one generator per input kind, 10 000 cases each
on every CI run: settings files, project-context files, session transcripts, Messages API event
streams and model-produced tool inputs (including Bash command text and permission rule strings);
keep failing seeds as regression cases.

- **NFR:** C001-NFR-009 (0 panics).
- **DoD:** C001-DOD-024.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr009_props.rs` › generators and runners | One per input kind |
| add | `crates/oxigent-it/proptest-regressions/` › kept seeds | Committed |

## Preconditions

- C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067 and C001-T-073 done.

## Step outline (no production code)

1. Write generators for each input kind, structured and byte-level.
2. Drive each parser or entry point; assert typed error, skipped-entry warning or error tool result, never a panic.
3. Set 10 000 cases per kind in CI; keep regression seeds.

## Verification

- `PROPTEST_CASES=10000 cargo test -p oxigent-it --test nfr009_props --release`

## Done when

- [ ] 10 000 cases per input kind run with 0 panics and the kept seeds pass (C001-DOD-024)
- [ ] Progress reported
