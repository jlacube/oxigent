---
id: "C001-PLAN-INDEX"
artifact: plan/index
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Plan index

## Reading order
1. This index.
2. [10-strategy.md](10-strategy.md): approach (one implementer, serial milestones), sequencing,
   milestones C001-M-01 to C001-M-07, the spec-revision items recorded by C001-T-100 with their spec
   references (recorded items, decided sub-cases, architect follow-ups), the outcome rules and
   outcomes for every "to verify" item, the dependency policy decided by P-01, effort and calendar.
3. The decisions in `20-decisions/`: C001-ADR-001 to C001-ADR-010 with their options analyses
   C001-OA-004 to C001-OA-013, and the follow-up ADRs of C001-T-100: C001-ADR-011 (pseudo-terminal
   backend and Windows console control events, from C001-T-103) and C001-ADR-012 (own HTML-to-Markdown
   converter on the `html5ever` tokenizer, from C001-T-005; supersedes C001-ADR-005). For D-057:
   C001-ADR-013 (`CREATE_NO_WINDOW` for every Windows start of the runner, C001-OA-014) and
   C001-ADR-014 (the console-check helper program, C001-OA-015). Crate facts:
   `docs/dependencies.md` (repository root).
4. [40-work-breakdown.md](40-work-breakdown.md): dependency graph, task table and critical path.
5. The task files in `50-tasks/`, C001-T-001 to C001-T-146, in the order of `handoff.md`
   (C001-T-100 is the spec revision after Foundation; C001-T-101 is the archive task; C001-T-113 to
   C001-T-124 are the scenario tasks and splits added by the plan re-review, critic CR-12 and CR-14).
   C001-T-125 to C001-T-132 carry the spec revision of 2026-12-02 (`10-strategy.md` §4.4).
   C001-T-133 fixes defects D-012, D-013 and D-020 at the end of C001-M-05, after their own spec
   revision (Q-redirfix-01); C001-T-134 (path resolution and matching, Q-t133split-01) and
   C001-T-135 (read paths, Q-readonlypaths-01) follow it and fix D-019 and D-021 to D-041
   (`10-strategy.md` §4.5). C001-T-136 (turn-start proxy merge on Windows) and C001-T-137 (CLI
   harness rules and the revised CAP-12 scenarios of done tasks) come from the scenario sweep of
   2026-12-06 and the plan critic's re-review of it (`handoff.md`, rule "Scenario sweep 2026-12-06").
   C001-T-138 (the `slow-tests` job skips the real-API tests and the NFR loops) fixes defect D-051
   (`handoff.md`, rules "Real-API test names (D-051)" and "NFR loop test names (Q-slownfr-01)").
   C001-T-139 investigates and fixes the Windows CLI test hangs of D-052; C001-T-140 and
   C001-T-141 build the SDK's `list_sessions` and `recent_exchanges`, and C001-T-142 to C001-T-144
   the CLI's `--list-sessions`, resume display and session line, all in C001-M-07
   (`10-strategy.md` §4.6; `handoff.md`, rules "CLI session additions" and "Defects D-052, D-053
   and D-054"). Since D-055, C001-T-140 to C001-T-144 come before the counted runs of C001-T-139
   (`10-strategy.md` §4.7; `handoff.md`, rule "D-055 order and evidence (20-plan questions-log
   Round 24)"). Since the D-052 recurrence, C001-T-139's Windows CLI job and its steps 2 and 3 come
   before C001-T-140 (`10-strategy.md` §4.8; `handoff.md`, rule "D-052 recurrence and the Windows
   CLI job (20-plan questions-log Rounds 26 to 29)"). C001-T-145 (a key-helper run ends on
   interrupt or cancel) and C001-T-146 (every Windows Git Bash start off the runtime's console) fix
   D-057, the cause of D-052, after C001-T-144 and before C001-T-139's closing count
   (`10-strategy.md` §4.9; `handoff.md`, rule "Defects D-052, D-053 and D-054", bullet D-057).
6. [questions-log.md](questions-log.md): questions and P-01 answers of the plan phase (Rounds 1–30; Round 30 answers the lock-watch placement of C001-T-141 and C001-T-142 (Q-t141deviation-01) and defect D-059 (Q-d059-01); Rounds 8 to 10 answer defect D-042
   and its critic findings, Round 11 answers defect D-043, Round 12 answers the planner and test-designer
   hand-backs of D-043 and D-044, Round 13 answers defect D-046, Round 14 the placement check of
   Q-needscolumn-01, Round 15 the findings of the D-046 placement sweep, Round 16 the C001-T-084 step 3 question and the minor findings,
   Round 17 the spend ceiling of the C001-M-07 real-API runs, Round 18 plan critic CR-74 and defect
   D-050 (`handoff.md`, rule "Handler tests of D-050"), Round 19 defect D-051 (Q-d051-01), Round 20 the NFR loops in `slow-tests` (Q-slownfr-01), Round 21 defects D-053 (Q-d053-01) and D-052 (Q-d052-01), Round 22 the clean CI runs of C001-T-139 (Q-cievidence-01), Round 23 its outcome when the hang does not reproduce (Q-d052repro-01, plan critic CR-89; superseded by Round 26), Round 24 defect D-055: the plan order, the evidence of four tasks and the oracle route (Q-d055-01, Q-d055evidence-01, Q-oracleroute-01; `10-strategy.md` §4.7), Round 25 the early commits of C001-T-139 and the closing of D-055 (Q-t139early-01, Q-d055close-01; plan critic CR-97 to CR-102), Round 26 the D-052 recurrence, which drops the not-reproduced outcome (Q-d052recur-01), Round 27 the Windows CLI job while D-052 is open (Q-d052windows-01; `10-strategy.md` §4.8), Round 28 the start of C001-T-140 without waiting for P-01's decision on a stopped C001-T-139 (Q-d052order-01), Round 29 the blocking Windows CLI runs outside the `cli_*` targets and the rerun of a hung blocking leg (Q-d052blocking-01; plan critic CR-103); D-054 and the CLI session additions from 10-spec questions-log Rounds 48 to 51, and the spec critic fixes CR-127 to CR-139 from Round 52 (Q-cliexitid-03, Q-d054-02; `10-strategy.md` §4.6); D-047 and D-048 from 10-spec
   questions-log Round 43; `handoff.md`, rule "Placement sweep"; `10-strategy.md`, "The plan update for D-046"). The D-044 follow-ups come from 10-spec questions-log Rounds 40 and 41
   (`handoff.md`, rule "Restore sequence on Windows"); the D-045 follow-ups from 10-spec questions-log
   Round 42 (`handoff.md`, rule "Escaping on Windows"; `10-strategy.md`, "The plan update for D-045").
7. `60-test-plan.md`, [70-risks.md](70-risks.md), [75-rollout.md](75-rollout.md),
   [78-observability.md](78-observability.md) and [handoff.md](handoff.md).
8. `90-critic-report.md`: plan review findings.
9. Generated: [80-traceability.md](80-traceability.md) and [85-open-items.md](85-open-items.md).

## Files
| File | Purpose |
|---|---|
| [10-strategy.md](10-strategy.md) | Approach, sequencing rationale, milestones, spec-revision items, outcome rules for "to verify" items, effort and calendar |
| `20-decisions/ADR-*.md`, `20-decisions/OA-*.md` | Architecture decisions and their options analyses (library and mechanism choices) |
| [40-work-breakdown.md](40-work-breakdown.md) | Mermaid dependency graph per milestone, task table, critical path |
| `50-tasks/T-*.md` | One file per task: intent, targets, preconditions, step outline, verification, done criteria |
| [questions-log.md](questions-log.md) | Plan-phase questions and answers |
| `60-test-plan.md` | Test plan mapping scenarios to test cases (test designer) |
| [70-risks.md](70-risks.md) | Risks C001-RISK-001 to C001-RISK-035 with likelihood, impact, mitigation, trigger and owner |
| [75-rollout.md](75-rollout.md) | Per-milestone pre-releases, no crates.io publish before the RK-1 review, rollback steps |
| [78-observability.md](78-observability.md) | Evidence signal and implementing task per NFR, diagnostics sink, CI dashboards |
| `90-critic-report.md` | Plan review findings |
| [handoff.md](handoff.md) | Implementer hand-off: reading order, rules, ordered task list, reporting protocol |
| [80-traceability.md](80-traceability.md) | Generated trace matrix (do not edit) |
| [85-open-items.md](85-open-items.md) | Generated list of markers (do not edit) |
