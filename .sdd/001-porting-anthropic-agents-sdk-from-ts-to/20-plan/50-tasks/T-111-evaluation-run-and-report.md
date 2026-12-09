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
- **Outcome (done 2026-12-09, 6203123; Q-evalrun-01, 20-plan questions-log Round 38, worst case
  $4.50; mailbox impl-0075, cnd-0063, cnd-0064):**
  - eval 48241406090 / 1 on b9bb7fa: the 20 counted scenarios, `--runs 3`, claude-haiku-5-5,
    Claude Code 2.1.332; `apiKeySource` was the API key in all 60 Claude Code runs.
  - C001-NFR-016 ratio **100 %**: the oracle completes 19 of 20 scenarios (2 of 3), and the
    runtime completes all 19. Runtime 60 of 60 runs; oracle 3 of 3 everywhere except
    ev13-compaction-notes (1 of 3), which the report lists apart as runtime-only. ev13 and ev14
    reached a compact boundary in all 12 runs.
  - Spend $1.8575 (runtime $0.5387, oracle $1.3190); ledger $2.60 of $80.
  - Report: `docs/evaluation/README.md` and `docs/evaluation/eval-20261209-064649.json`; summary
    in `docs/parity-notes.md`.
  - The ratio is at least 80 %, so C001-T-112 closed with "no rework needed" (its step 1).
- **Prompt version in the report (cnd-0068):** the workflow's shallow checkout saw only the head,
  so the JSON names b9bb7fa as the prompt and description version; the true version is af39e70
  (2026-12-04), recorded in the README. The fix, `fetch-depth: 0` in the checkout of
  `.github/workflows/eval.yml`, goes to `main` as a one-file pull request, as `eval.yml` did in
  PR #14; P-01 merges it, the implementer does not. On the milestone branch, a257815 puts
  `eval.yml` back to `main`'s bytes, so PR #12 has no merge conflict and its `ci` runs again.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `docs/evaluation/` › evaluation report | Per-run outcomes, compaction per run, majority per side, ratio as the share of the oracle's completed scenarios that the runtime also completes, model ID, prompt and description versions, Claude Code version, operator platform, spend |
| modify | `docs/parity-notes.md` › evaluation summary | Ratio and the scenarios that differ |
| modify | `.github/workflows/eval.yml` › checkout `fetch-depth: 0` (cnd-0068) | Full history, so a report names the true prompt and description version. A one-file pull request to `main`, merged by P-01; the milestone branch keeps `main`'s bytes (a257815) and gets the change through `main` |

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
