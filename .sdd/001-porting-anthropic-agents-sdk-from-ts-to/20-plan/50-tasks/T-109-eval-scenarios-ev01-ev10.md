---
id: "C001-T-109"
title: "Evaluation scenario repositories and checks ev01 to ev10"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-097]
implements: [C001-NFR-016, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1103, C001-TC-100]
components: [C001-COMP-015]
risk_refs: [C001-RISK-008]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-109 — Evaluation scenario repositories and checks ev01 to ev10

## Intent

Build scenarios ev01 to ev10 of `60-test-plan.md` §9 in the format of C001-T-097: one repository
snapshot, one prompt and one completion check script per scenario, each check proven against a
hand-made solved and unsolved copy.

- **Scenarios:** ev01 to ev10 (Grep, Edit, Read, Bash, Write, Glob, WebFetch, WebSearch). ev10 relies on server-side WebSearch (C001-AS-04), checked by C001-T-065.
- **DoD:** feeds C001-DOD-031.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/scenarios/ev01-*` to `eval/scenarios/ev10-*` › repository snapshot, prompt, check script | As specified in `60-test-plan.md` §9 |

## Preconditions

- C001-T-097 done.

## Step outline (no production code)

1. Create each repository snapshot with the content §9 names.
2. Write each prompt and completion check.
3. Prove each check: it exits 0 on a solved copy and non-zero on the unsolved snapshot.
4. Run each scenario once per side through the runner to catch format errors (not the evaluation run).

## Verification

- `eval/check-selftest.sh ev01 … ev10` (solved and unsolved copies)

## Done when

- [ ] Ten scenarios exist and every check passes its solved and unsolved self-test
- [ ] Progress reported
