---
id: "C001-T-096"
title: "Opt-in Claude Code oracle harness, workflow and the Grep golden run"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-066, C001-T-076, C001-T-088]
implements: [C001-REQ-0107]
satisfies_ac: []
verified_by: [C001-TS-01015, C001-TC-099]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-096 — Opt-in Claude Code oracle harness, workflow and the Grep golden run

## Intent

Build the opt-in differential harness of C001-DEC-003: run an `@oracle` scenario through the SDK or
the `oxigent` binary and through Claude Code CLI 2.1.332 with the same model, a real API key and the
same fixture repository; record the outcome as a match or as a parity note. The harness never runs
in the default CI and no crate depends on the Claude Code CLI (C001-CON-01). This task builds the
harness, the workflow, the Grep golden comparison and the first driver (C001-TS-01015) as its
self-test; the other 16 drivers are C001-T-107 and C001-T-108.

- **Scenarios:** C001-TS-01015 here; C001-T-107 (CAP-01 to CAP-04) and C001-T-108 (CAP-05 to CAP-11) extend C001-TC-099.
- **DoD:** C001-DOD-013 (started), DOD-G-07.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `oracle/` › harness runner, fixture-repository copy, outcome comparison, report writer | Outside the published crates; reads `ANTHROPIC_API_KEY` and the Claude Code path |
| add | `oracle/drivers/` › driver format and the driver of C001-TS-01015 | One driver per scenario |
| add | `oracle/grep_golden/` › golden comparison of the three Grep modes against `rg` on `search-tree` | C001-ADR-006 tests |
| add | `.github/workflows/oracle.yml` › manual dispatch job with secrets | Never on pull requests |
| modify | `docs/parity-notes.md` › outcome per `@oracle` scenario | Match or parity note |

## Preconditions

- C001-T-066, C001-T-076 and C001-T-088 done; an API key and Claude Code CLI 2.1.332 available to the operator (P-01 or a delegate).

## Step outline (no production code)

1. Define the driver format: fixture repository, the two invocations, the observable outcome named by the scenario.
2. Build the runner: copy the fixture repository per side, run both sides with the pinned model, compare outcomes, write match or difference with evidence.
3. Write the driver of C001-TS-01015 and run it end to end.
4. Add the Grep golden comparison against `rg`.
5. Record the outcomes in the parity notes.

## Verification

- Manual dispatch of the `oracle` workflow, or `oracle/run.sh C001-TS-01015` and `oracle/run.sh --grep-golden` on an operator machine

## Done when

- [ ] C001-TS-01015 and the Grep golden run have recorded outcomes in `docs/parity-notes.md`
- [ ] The driver format is documented for C001-T-107 and C001-T-108
- [ ] No published crate depends on the Claude Code CLI
- [ ] Progress reported
