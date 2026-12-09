---
id: "C001-T-111"
title: "NFR-016 evaluation run and report"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-109, C001-T-110]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1009, C001-TS-1103]
components: [C001-COMP-009, C001-COMP-008, C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: M
report: { commit: "6203123", completed_at: 2026-12-09, notes: "eval 48241406090: 20 scenarios x 3 runs per side, ratio 100 % (19/19; ev13 runtime 3/3, oracle 1/3); spend 1.8575 USD, ledger 2.6011; report docs/evaluation/" }
---

# C001-T-111 — NFR-016 evaluation run and report

## Intent

Run the 20 scenarios 3 times per side with the pinned model, produce the report with the ratio,
and archive it. This task records the result; reaching
the 80 % threshold is not its done criterion, so it cannot stay open on an NFR miss. A ratio below
80 % starts the time-boxed rework of C001-T-112.

- **NFR:** C001-NFR-016 (ratio ≥ 80 % of the scenarios the oracle completes).
- **Ratio (SW-C-01; Q-evalratio-01, 10-spec Round 45):** of the scenarios the oracle completes
  (2 of 3 runs), the share that the runtime also completes (C001-NFR-016 Metric). A scenario that
  only the runtime completes does not raise the ratio. The report lists it apart.
- **Spend ceiling (SW-C-02):** the run dispatches within the shared $80 ceiling of all C001-M-07
  real-API runs (C001-T-096). The spend of the earlier C001-M-07 tasks is in the ledger, so check
  the remaining room before dispatching. If the ceiling stops the run, the partial report is the
  outcome of this task, and the conductor takes it to P-01 before C001-T-112.
- **DoD:** C001-DOD-031 (first report).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `docs/evaluation/` › evaluation report | Per-run outcomes, compaction per run, majority per side, ratio as the share of the oracle's completed scenarios that the runtime also completes, model ID, prompt and description versions, Claude Code version, operator platform, spend |
| modify | `docs/parity-notes.md` › evaluation summary | Ratio and the scenarios that differ |

## Preconditions

- C001-T-109 and C001-T-110 done; operator with the API key and Claude Code CLI 2.1.332 named by P-01.

## Step outline (no production code)

1. Read the spend ledger and confirm that the estimated cost of 20 scenarios × 3 runs × 2 sides fits under the $80 ceiling; if not, report the shortfall to the conductor before dispatching. Then dispatch the `eval` workflow over ev01 to ev20.
2. Archive the report and the per-run transcripts as workflow artifacts and in `docs/evaluation/`.
3. Summarise the ratio and the failing scenarios with their likely cause (prompt, tool description, runtime defect) in the parity notes.
4. A failure caused by a runtime defect is raised with `sdd defect add`; a prompt or description cause goes to C001-T-112.

## Verification

- Manual dispatch of the `eval` workflow; the report lists 20 scenarios and 3 runs per side

## Done when

- [ ] The report covers at least 20 scenarios, 3 runs per side, and names the ratio (share of the oracle's completed scenarios that the runtime also completes) and every prompt and description version; or the ceiling stopped the run and the partial report names the scenarios and runs not done and the spend
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
