# Proposal — architect plugin: catch misplaced scenarios automatically

- **Date:** 2026-12-05 · **Asked by:** P-01 (CHG-001 20-plan questions-log Round 14, Q-pluginproposal-01)
- **Target:** the architect plugin (sdd CLI lint, critique-rubrics skill, sdd-implement skill). This note is outside every change folder, so it does not affect any phase hash.

## Problem

A task's `verified_by` can list a scenario whose steps need a part that a later task builds. The
implementer finds it only when starting the task, and each finding costs a plan revision and a
gate. In CHG-001 this happened five times: D-004 (T-028), D-016 (T-067), D-042 (T-079), D-043
(T-081) and D-046 (T-084).

Root cause: a scenario is placed by the requirement it is written under. Steps that use other
requirements (for example C001-TS-1314 rows that need the approval prompt of C001-REQ-1214) are
recorded nowhere. So lint cannot see them, and the critic's focused re-reviews only look at
changed IDs.

## Proposal

### 1. Data: a `Needs` field per test-plan row

Each TC row in `60-test-plan.md` (lite: the test section of `plan.md`) gains
`Needs: <REQ IDs>`. These are the requirements its steps use beyond the ones its scenarios are
written under. Write `none` when a row has no extra needs. The test designer fills it in (planning
and acceptance-scenarios skills; CHG-001 adopts it by hand in the D-046 revision).

### 2. CLI: lint rule (proposed `LINT-PLAN-0xx`, error)

For each task T that is not done, and each scenario S in `T.verified_by`:

- R(S) = the requirement S is written under (acceptance.md) ∪ `Needs` of S's TC row.
- For each r in R(S), some task U in {T} ∪ closure(T.depends_on) must have r in `U.implements`.
- Otherwise: error `S needs r, built by <task(s) implementing r>, not in the closure of T`.
  Suggest as the home the first task whose closure covers R(S), or report that no such task
  exists.

Companion warnings:

- A scenario that is listed in no task's `verified_by`.
- A scenario that is listed in two tasks, unless its TC row marks one listing as an extension.
- A requirement that is used in some `Needs` but implemented by no task.

`sdd gate approve … 20-plan` already blocks on lint errors, so the gate would enforce the rule.

### 3. Critic: always-on placement check

Add to the plan rubric of critique-rubrics: "Placement: run the lint placement rule (or, until it
exists, check R(S) against the closure by hand) over **every** task that is not done. Do this at
every plan review, including focused re-reviews of a revision." Today a focused re-review only
checks changed IDs.

### 4. Implementer: check at task pick

In sdd-implement, at "pick the next ready task": run `sdd lint <NNN> --phase 20-plan`. If the
placement rule fails for that task, raise a defect before writing tests. This is the same
behaviour as now, but mechanical rather than found while coding.

## Cost and effect

- Lint rule: one graph walk over the task files plus a parse of the TC rows. The CLI already
  parses `depends_on`, `implements` and `verified_by` for trace.
- Effect: the whole defect class becomes a gate-time error instead of an implementation stop.
- The `Needs` field is the only new authoring work; it is the information that is missing today.
