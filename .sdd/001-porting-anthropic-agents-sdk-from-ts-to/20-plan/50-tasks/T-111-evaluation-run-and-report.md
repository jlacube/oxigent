---
id: "C001-T-111"
title: "NFR-016 evaluation run and report"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-109, C001-T-110]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1009, C001-TS-1103]
components: [C001-COMP-009, C001-COMP-008, C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-111 — NFR-016 evaluation run and report

## Intent

Run the 20 scenarios 3 times per side with the pinned model, produce the report with the ratio of
runtime completions to oracle completions, and archive it. This task records the result; reaching
the 80 % threshold is not its done criterion, so it cannot stay open on an NFR miss. A ratio below
80 % starts the time-boxed rework of C001-T-112.

- **NFR:** C001-NFR-016 (ratio ≥ 80 % of the scenarios the oracle completes).
- **DoD:** C001-DOD-031 (first report).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `docs/evaluation/` › evaluation report | Per-run outcomes, majority per side, ratio, model ID, prompt and description versions |
| modify | `docs/parity-notes.md` › evaluation summary | Ratio and the scenarios that differ |

## Preconditions

- C001-T-109 and C001-T-110 done; operator with the API key and Claude Code CLI 2.1.332 named by P-01.

## Step outline (no production code)

1. Dispatch the `eval` workflow over ev01 to ev20.
2. Archive the report and the per-run transcripts as workflow artifacts and in `docs/evaluation/`.
3. Summarise the ratio and the failing scenarios with their likely cause (prompt, tool description, runtime defect) in the parity notes.
4. A failure caused by a runtime defect is raised with `sdd defect add`; a prompt or description cause goes to C001-T-112.

## Verification

- Manual dispatch of the `eval` workflow; the report lists 20 scenarios and 3 runs per side

## Done when

- [ ] The report covers at least 20 scenarios, 3 runs per side, and names the ratio and every prompt and description version
- [ ] Progress reported
