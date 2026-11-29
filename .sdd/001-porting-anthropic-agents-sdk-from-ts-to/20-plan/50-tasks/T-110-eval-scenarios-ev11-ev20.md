---
id: "C001-T-110"
title: "Evaluation scenario repositories and checks ev11 to ev20"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-097]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1009, C001-TS-1103, C001-TC-100]
components: [C001-COMP-015]
risk_refs: [C001-RISK-008]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-110 — Evaluation scenario repositories and checks ev11 to ev20

## Intent

Build scenarios ev11 to ev20 of `60-test-plan.md` §9 in the format of C001-T-097, including the
project-context scenarios (ev11, ev12) and the compaction scenarios (ev13, ev14), whose checks also
require a compact-boundary record in the transcript.

- **Scenarios:** ev11 to ev20.
- **DoD:** feeds C001-DOD-031.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/scenarios/ev11-*` to `eval/scenarios/ev20-*` › repository snapshot, prompt, check script | As specified in `60-test-plan.md` §9; ev13 and ev14 set a low auto-compaction threshold |

## Preconditions

- C001-T-097 done.

## Step outline (no production code)

1. Create each repository snapshot with the content §9 names (40-commit history for ev19, 3 000-row CSV for ev17, 30 large files for ev13).
2. Write each prompt and completion check; ev13 and ev14 also check the transcript for a compact boundary.
3. Prove each check against a solved copy and the unsolved snapshot.
4. Run each scenario once per side through the runner to catch format errors (not the evaluation run).

## Verification

- `eval/check-selftest.sh ev11 … ev20` (solved and unsolved copies)

## Done when

- [ ] Ten scenarios exist and every check passes its solved and unsolved self-test
- [ ] Progress reported
