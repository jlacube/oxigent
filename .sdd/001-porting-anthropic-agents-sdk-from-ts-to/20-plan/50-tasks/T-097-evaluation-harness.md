---
id: "C001-T-097"
title: "NFR-016 evaluation harness and scenario format"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-096]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TC-100]
components: [C001-COMP-009, C001-COMP-008, C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: M
report: { commit: 0bb3c0a, completed_at: 2026-12-08, notes: "Eval run 48063277621: ev00-selftest 3/3 per side, majority both, spend 0.0057 USD; oracle compact-boundary form left to T-109/T-110 (self-test does not compact)" }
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
- **Spend ceiling (SW-C-02):** the runner uses the cost estimate, the ceiling check and the spend
  ledger of C001-T-096 (`oracle/budget`, `oracle/spend-ledger.md`). Before each dispatch it
  estimates the cost and stops at the shared $80 ceiling of all C001-M-07 real-API runs; a stopped
  run writes a partial report that marks the scenarios and runs not done.
- **Oracle side (SW-C-03):** the isolated Claude Code setup and the 2.1.332 version check of
  C001-T-096 apply to every oracle run, and the report records the printed version.
- **Scenario format (SW-C-12 to SW-C-14, SW-C-16, SW-C-17):**
  - the completion check receives the side (`runtime` or `oracle`) and the path of that run's
    transcript (SW-C-13);
  - the format names each side's compact-boundary record: the runtime's compact-boundary transcript
    record (C001-IF-009) and the oracle's compact-boundary entry in its session file. The oracle
    entry is identified on 2.1.332 once and recorded in the format document. A check that needs
    compaction looks for that record of its side (SW-C-13);
  - the report records per run whether a compact boundary occurred, apart from completion
    (SW-C-12);
  - normalisation helpers for model-written text (line endings, trailing white space, letter case
    where the scenario allows it, number formats). Each check that compares such text uses them.
    Each such check is proven on at least 3 solved variants, each in a different accepted form, and
    on 1 wrong answer, and the variants and the wrong answer are kept beside the check as its proof
    (SW-C-14; plan critic CR-79);
  - a repository that needs history is a git bundle (`*.bundle`, marked `binary` by the
    `.gitattributes` of C001-T-096), not an embedded `.git`; ev08 and ev19 are git bundles (CR-79).
    A bundle is made with a fixed author, committer and dates. Expected hashes are derived from the
    fresh copy of each run (SW-C-16, SW-C-17);
  - the expected token counts of one run per side, input and output, which the cost estimate of
    C001-T-096 uses (CR-81): seeded with the default of the driver format of C001-T-096 (100 000
    input and 8 000 output tokens per side) and replaced by the counts that the scenario's first run
    measured;
  - files under `eval/` are LF (`.gitattributes` of C001-T-096), and the report names the operator
    platform (SW-C-17).
- **DoD:** C001-DOD-031 (harness).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/` › runner, scenario format, majority rule, report writer | Outside the published crates; reuses the repository-copy, secret handling, isolated oracle setup, cost estimate, ceiling check and spend ledger of `oracle/` (C001-T-096); passes the side and the transcript path to each check; partial report when the ceiling stops a run |
| add | `eval/lib/` › normalisation helpers and repository setup | Text normalisation for checks (SW-C-14); git bundle repositories cloned into each fresh copy (SW-C-16, CR-79) |
| add | `eval/FORMAT.md` › scenario format | Fields of the scenario-format note above, the compact-boundary record of each side, the normalisation rules, the proof rule of 3 solved variants and 1 wrong answer kept beside each text-comparing check (CR-79), the expected-token field with its default and replacement rule (CR-81) |
| add | `eval/scenarios/ev00-selftest/` › one trivial scenario | Self-test of the runner; not counted in the 20 |
| add | `.github/workflows/eval.yml` › manual dispatch with secrets | Before each prompt-changing milestone and before the implementation gate |

## Preconditions

- C001-T-096 done.

## Step outline (no production code)

1. Define the scenario format: repository snapshot (directory, or git bundle when history matters), one-shot prompt, completion check script that receives the side and the transcript path and exits 0 on success, optional settings (auto-compaction threshold, allow rules), expected token counts per side; name each side's compact-boundary record; write the normalisation helpers and the proof rule for text-comparing checks (3 solved variants in different accepted forms, 1 wrong answer, kept beside the check).
2. Run a scenario 3 times per side with the bypass mode and its opt-in on the runtime side and the equivalent setting on the oracle side, each run on a fresh copy, after the cost estimate and the ceiling check; apply the 2-of-3 majority rule.
3. Write the report: per-run outcomes, compaction per run, majority per side, the share of the oracle's completed scenarios that the runtime also completes (C001-NFR-016 Metric), model ID, prompt and description versions, Claude Code version, operator platform and spend; a partial report when the ceiling stops the run.
4. Run the self-test scenario through the workflow.

## Verification

- Manual dispatch of the `eval` workflow with `ev00-selftest`, or `eval/run.sh ev00-selftest` on an operator machine
- A dry run with the ledger set just below $80 stops before the dispatch and writes the partial report

## Done when

- [ ] The self-test scenario runs 3 times per side and the report shows the majority per side, the versions and the spend
- [ ] The scenario format is documented in `eval/FORMAT.md` for C001-T-109 and C001-T-110, with both compact-boundary records, the normalisation rules, the proof rule (at least 3 solved variants in different accepted forms and 1 wrong answer, kept beside the check), git bundles for repositories with history, and the expected-token field (CR-79, CR-81)
- [ ] The ceiling check stops a dispatch that would pass $80 and writes the partial report
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
