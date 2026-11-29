---
id: "C001-T-108"
title: "Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-096]
implements: [C001-REQ-0504, C001-REQ-0511, C001-REQ-0605, C001-REQ-0618, C001-REQ-0626, C001-REQ-0909, C001-REQ-1107, C001-REQ-1109]
satisfies_ac: []
verified_by: [C001-TS-0509, C001-TS-0520, C001-TS-0615, C001-TS-0637, C001-TS-0650, C001-TS-0939, C001-TS-1136, C001-TS-1137]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-108 — Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11

## Intent

Write one driver per `@oracle` scenario of CAP-05 to CAP-11 in the format of C001-T-096, run each
against both sides and record every outcome as a match or a parity note. C001-TS-0509 is also
`@slow`; its driver tolerates the length.

- **Scenarios:** the 8 scenarios in `verified_by`; they extend C001-TC-099.
- **DoD:** C001-DOD-013 (part).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `oracle/drivers/` › one driver per scenario in `verified_by` | Fixture repository, invocations, observable outcome |
| modify | `docs/parity-notes.md` › outcome per scenario | Match or parity note with evidence |

## Preconditions

- C001-T-096 done.

## Step outline (no production code)

1. Write each driver; reuse fixture repositories where scenarios share one.
2. Run each driver on both sides through the `oracle` workflow.
3. Record each outcome; a difference that a requirement does not allow is a defect (`sdd defect add`), not a parity note.

## Verification

- `oracle/run.sh` with each scenario ID of `verified_by` on an operator machine, or the `oracle` workflow

## Done when

- [ ] Every scenario in `verified_by` has a recorded outcome in `docs/parity-notes.md` (C001-DOD-013)
- [ ] With C001-T-096 and C001-T-107, all 17 `@oracle` scenarios have a recorded outcome
- [ ] Progress reported
