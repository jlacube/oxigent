---
id: "C001-T-112"
title: "Time-boxed prompt and description rework after the evaluation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-111]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1009, C001-TS-1103, C001-TC-100]
components: [C001-COMP-008, C001-COMP-009, C001-COMP-011, C001-COMP-012, C001-COMP-013]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: L
report: { commit: "6203123", completed_at: 2026-12-09, notes: "no rework needed: C001-T-111 ratio 100 % (eval 48241406090, docs/evaluation/README.md), at least 80 %" }
---

# C001-T-112 — Time-boxed prompt and description rework after the evaluation

## Intent

Reserve a bounded slot for reworking the system prompt, the tool descriptions and the compaction
prompt when the evaluation of C001-T-111 falls below 80 % (C001-RISK-008), then run the evaluation
again. The slot is at most 2 working days. When the first ratio already meets 80 %, the task closes
at once with the note "no rework needed".

- **NFR:** C001-NFR-016; prompts are versioned (C001-T-072, C001-T-074) and reviewed in C001-T-099 (C001-DOD-036).
- **Scenario sweep 2026-12-06:**
  - SW-C-21: each re-run covers all 20 scenarios, 3 runs per side, never only the failing ones,
    because a prompt change can break a scenario that passed. If P-01 accepts a ratio below 80 %
    at the end of the slot, the acceptance is a waiver of C001-DOD-031, recorded at the
    implementation gate (C001-T-101 preconditions).
  - SW-C-02: each re-run dispatches within the shared $80 ceiling. One full re-run costs about as
    much as the C001-T-111 run, so check the room left in the ledger before each re-run. A re-run
    that does not fit is not started; the defect of step 4 then names the ceiling as the reason.
- **DoD:** C001-DOD-031 (final report).
- **Outcome (closed 2026-12-09, 780a507; mailbox cnd-0064):** the C001-T-111 ratio is 100 %
  (eval 48241406090, `docs/evaluation/README.md`), so step 1 applied: the task is `done` with the
  note "no rework needed" and the C001-T-111 report as its evidence, not dropped. No prompt or
  description changed, no re-run was dispatched and no spend was added; its 2 days were not used
  (`10-strategy.md` §6). The C001-T-111 report is the final report of C001-DOD-031.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/prompt/` › system prompt and compaction prompt texts | New version identifiers; only when the report names a prompt cause |
| modify | `crates/oxigent-tools/src/` › tool description texts | New version identifiers; only when the report names a description cause |
| modify | `docs/evaluation/` › re-run report | Same format as C001-T-111 |

## Preconditions

- C001-T-111 done.

## Step outline (no production code)

1. If the C001-T-111 ratio is at least 80 %: close the task with the note "no rework needed".
2. Otherwise pick the failing scenarios with a prompt or description cause; change the texts, bump their versions, keep golden tests of C001-T-072 and C001-T-074 in step.
3. Re-run the evaluation over all 20 scenarios, 3 runs per side, after checking that it fits under the $80 ceiling; stop at the end of the 2-day slot.
4. If the ratio is still below 80 % at the end of the slot, or the ceiling leaves no room for a re-run, raise a defect against C001-NFR-016 with `sdd defect add` and the report attached; P-01 decides (accept, re-plan, or revise the NFR). An acceptance is recorded as a waiver of C001-DOD-031 at the implementation gate. Do not extend the slot on your own.

## Verification

- Manual dispatch of the `eval` workflow after each rework round; the report lists 20 scenarios and 3 runs per side

## Done when

- [ ] The latest report shows a ratio of at least 80 % (C001-DOD-031), or the slot is spent and a defect against C001-NFR-016 is open for P-01
- [ ] Every changed prompt or description has a new version identifier
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
