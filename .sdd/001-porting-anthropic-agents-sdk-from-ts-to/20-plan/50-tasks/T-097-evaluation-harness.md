---
id: "C001-T-097"
title: "NFR-016 evaluation harness and scenario format"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-096]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TC-100]
components: [C001-COMP-009, C001-COMP-008, C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-097 — NFR-016 evaluation harness and scenario format

## Intent

Build the opt-in evaluation suite of C001-NFR-016 without its scenario content: the scenario
format, a runner that runs a scenario 3 times through the `oxigent` binary and 3 times through
Claude Code CLI 2.1.332 with the same pinned model and a fresh repository copy, the 2-of-3 majority
rule per side, the report writer and the manual workflow. The 20 scenario repositories are
C001-T-109 and C001-T-110, the evaluation run is C001-T-111 and the prompt rework buffer is
C001-T-112.

- **NFR:** C001-NFR-016; the sample rule (20 scenarios, 3 runs, 2-of-3 majority) is the NFR's own stated assumption Q-evalsample-01.
- **Scenario set:** `60-test-plan.md` §9 (ev01 to ev20).
- **DoD:** C001-DOD-031 (harness).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/` › runner, scenario format, majority rule, report writer | Outside the published crates; reuses the repository-copy and secret handling of `oracle/` (C001-T-096) |
| add | `eval/scenarios/ev00-selftest/` › one trivial scenario | Self-test of the runner; not counted in the 20 |
| add | `.github/workflows/eval.yml` › manual dispatch with secrets | Before each prompt-changing milestone and before the implementation gate |

## Preconditions

- C001-T-096 done.

## Step outline (no production code)

1. Define the scenario format: repository snapshot, one-shot prompt, completion check script that exits 0 on success, optional settings (auto-compaction threshold, allow rules).
2. Run a scenario 3 times per side with the bypass mode and its opt-in on the runtime side and the equivalent setting on the oracle side; apply the 2-of-3 majority rule.
3. Write the report: per-run outcomes, majority per side, ratio, model ID, prompt and description versions.
4. Run the self-test scenario through the workflow.

## Verification

- Manual dispatch of the `eval` workflow with `ev00-selftest`, or `eval/run.sh ev00-selftest` on an operator machine

## Done when

- [ ] The self-test scenario runs 3 times per side and the report shows the majority per side and the versions
- [ ] The scenario format is documented for C001-T-109 and C001-T-110
- [ ] Progress reported
