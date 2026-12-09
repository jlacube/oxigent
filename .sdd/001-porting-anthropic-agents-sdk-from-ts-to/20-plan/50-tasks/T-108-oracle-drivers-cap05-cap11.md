---
id: "C001-T-108"
title: "Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-096]
implements: [C001-REQ-0504, C001-REQ-0511, C001-REQ-0605, C001-REQ-0618, C001-REQ-0626, C001-REQ-0909, C001-REQ-1107, C001-REQ-1109]
satisfies_ac: []
verified_by: [C001-TS-0509, C001-TS-0520, C001-TS-0615, C001-TS-0637, C001-TS-0650, C001-TS-0939, C001-TS-1136, C001-TS-1137]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: L
report: { commit: 3e3b34d, completed_at: 2026-12-08, notes: "Oracle run 48023554679 outcomes recorded in parity-notes (5 match, 3 parity notes), spend 0.0409 USD; ci 48032350356 green" }
---

# C001-T-108 — Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11

## Intent

Write one driver per `@oracle` scenario of CAP-05 to CAP-11 in the format of C001-T-096, run each
against both sides and record every outcome as a match or a parity note. C001-TS-0509 is also
`@slow`; its driver tolerates the length.

- **Scenarios:** the 8 scenarios in `verified_by`; they extend C001-TC-099.
- **Scenario sweep 2026-12-06:**
  - SW-C-02: every dispatch goes through the cost estimate and the shared $80 ceiling of
    C001-T-096; a run stopped by the ceiling leaves a partial report.
  - SW-C-04: each driver names the tool call its scenario needs. The runner checks both
    transcripts for it, with up to 2 retries per side, and records "precondition not reached" when
    it is still missing.
  - SW-C-08 (C001-TS-0637): both sides refuse a local page server, so the driver uses public HTTPS
    URLs for the pdf and the png. The URLs and their content hashes on the day of the run are
    recorded in the parity note.
- **DoD:** C001-DOD-013 (part).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `oracle/drivers/` › one driver per scenario in `verified_by` | Fixture repository, invocations, observable outcome, needed tool call; C001-TS-0637 with public HTTPS URLs |
| modify | `docs/parity-notes.md` › outcome per scenario | Match, parity note or "precondition not reached" with evidence; the C001-TS-0637 URLs |

## Preconditions

- C001-T-096 done.

## Step outline (no production code)

1. Write each driver; reuse fixture repositories where scenarios share one; name the needed tool call in each.
2. Run each driver on both sides through the `oracle` workflow, within the shared ceiling.
3. Record each outcome; a difference that a requirement does not allow is a defect (`sdd defect add`), not a parity note; "precondition not reached" is neither.

## Verification

- `oracle/run.sh` with each scenario ID of `verified_by` on an operator machine, or the `oracle` workflow

## Done when

- [ ] Every scenario in `verified_by` has a recorded outcome in `docs/parity-notes.md` (C001-DOD-013)
- [ ] With C001-T-096 and C001-T-107, all 17 `@oracle` scenarios have a recorded outcome
- [ ] The spend ledger holds every dispatch of this task
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
