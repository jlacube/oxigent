---
id: "C001-PLAN-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 20-plan
status: draft
reviewed_ids: [C001-T-072, C001-T-018, C001-T-091, C001-T-099, C001-T-101, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-TC-125, C001-TC-025, C001-TC-100, C001-M-07, C001-RISK-002, C001-RISK-005, C001-RISK-008, C001-RISK-015, C001-RISK-025, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115, C001-TS-1138, C001-TS-1139, C001-TS-1140, C001-TS-1141, C001-TS-1142, C001-REQ-0236, C001-REQ-0237, C001-TS-02076, C001-TS-02078, C001-NFR-003, C001-NFR-016, C001-DOD-016, C001-DOD-031, C001-DOD-032, C001-CON-15, C001-IF-001, C001-IF-012]
---
# Critic report — CHG-001 20-plan

## Revision re-review — touch-up after G2 of 2026-12-09 (2026-12-09)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Findings are the critic's, condensed. Statuses are the conductor's.*

**Scope.** `git diff bf0e66d -- 20-plan/`:
- C001-T-072, T-018, T-091, T-099, T-101 and T-109 to T-112;
- handoff rule "Defects D-065 and D-066, observations O1 and O2, and the evaluation";
- strategy §3, §4.12 and §6; work breakdown; risks;
- test plan §1, §4.2, §4.10, §8, §9 and §11 item 93;
- Rounds 36 to 38.

**Checks (critic).**
- Lint 0/0/0. TR-06, TR-07 and TR-08 at 100 % (1103 TS); TR-11 acyclic.
- Totals: 146 tasks (18 S, 58 M, 70 L), 207 person-days, 208 calendar days; T-072 is L with 17 scenarios. Critical path 44.5 days.
- T-072 agrees with C001-REQ-1113 to -1115 and C001-IF-012 §9 item 7, and with TC-125 (one exception, CR-137).
- T-099 agrees with C001-DOD-032. Rounds 37 and 38 match cnd-0061 to cnd-0063. Ledger $2.60.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 4 |

| ID | Severity | Finding | Status |
|---|---|---|---|
| CR-133 | major | T-072 recorded query()'s first poll returning Pending as accepted by P-01; the conductor accepted it under the standing approval (cnd-0068) | resolved: T-072, §4.12 and the handoff say the conductor accepted it and P-01 confirms it at G3 |
| CR-134 | major | The plan added `base_url` to OptionsBuilder's Debug, beyond C001-IF-001 §3, with a rule-1 planner reading | resolved: only `Options` Debug masks `base_url` (rule 2). The builder stays as built (cwd, model). The conductor corrected its own cnd-0069 in cnd-0071. Q-builderdebug-01 was not needed: the fix follows the approved spec. |
| CR-135 | minor | §9 credited the passes to format runs 48199613104 and 48201872173, which failed | resolved: passes credited to 48207305689 and 48241406090; the earlier runs named as the D-065 and no-compaction failures |
| CR-136 | minor | T-091 asked for a base-URL option run through the CLI, which has none | resolved: the runs are split by surface (SDK 3 invalid-base-URL runs, CLI 2) |
| CR-137 | minor | TC-125 did not check the first session's block in TS-1141 | resolved: both sessions' blocks checked, the first before the second session starts |
| CR-138 | minor | cnd-0058 filed as a conductor instruction, cnd-0064 as a standing-approval decision; P-01's key messages not logged | resolved: handoff point 1 refiled; P-01's two messages logged verbatim under Round 36 |

**Post-fix check (conductor, 2026-12-09).** Lint 0/0/0 (planner, test designer). Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set (Round 35)

[C001-T-139, C001-T-146, C001-T-031, C001-RISK-021, C001-M-07, C001-NFR-015, C001-DOD-030, C001-TS-0572, C001-TC-124, C001-REQ-0518]

## Revision re-review — external cause in counted runs, Round 35 (2026-12-09)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Findings and wording are the critic's, condensed. Statuses are the conductor's.*

**Scope.** `git diff 75d6e18 -- 20-plan/`:
- handoff, rule "D-052 recurrence and the Windows CLI job", points 2 and 4;
- C001-T-139: "Count rule", "Commits during the count", "Counted runs", Outcome and the Cargo.lock row;
- C001-RISK-021;
- strategy §4.8, §4.11 and the M-07 exit; test plan §7 and §8;
- the Targets rows of C001-T-146 and C001-T-031;
- Round 35.

**Checks (critic).**
- Lint 0/0/0, and no defect open.
- Round 35 is verbatim.
- 55881ad, a65c371 and c32a32a match their Targets rows.
- The exception matches P-01's words and is testable: the implementer classifies with evidence from the job log, and an unclear case goes to P-01.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 1 | 3 |

| ID | Severity | Finding | Status |
|---|---|---|---|
| CR-129 | major | handoff:778-780, "such a job" points to the failing-test, timeout and hang sentence, so a hang would neither count nor reset in the closing count | resolved: replaced with the external-cause wording, other closing-count outcomes as in C001-T-139 "Count rule"; tagged planner reading (c) |
| CR-130 | minor | The planner's readings (a) "an external-cause attempt does not count", (b) "a fix beyond Cargo.lock or CI setup goes to P-01 first" and (c) "extends to the closing count" are attributed to P-01's instruction | resolved: a "Planner readings (Round 35)" row in §4.11 with reasons, confirmed by G3; "consistent reading" limited to the rule before Round 35 |
| CR-131 | minor | The counted-run commit definition and the M-07 exit rows leave out the external-cause fix commit | resolved: third case "or the fix commit of an external cause, the count spanning both commits" in T-139, the strategy and the test plan; an external-cause attempt does not break "in a row" |
| CR-132 | minor | Four restatements leave out the P-01 gate; the closing-count bullet does not say it applies | resolved: gate added with a link to handoff point 4 (§4.11, RISK-021, test plan §7 and §8); T-139 "classified, reported, recorded and fixed as in "Counted runs"" |

**Post-fix check (conductor, 2026-12-09).** Lint 0/0/0 (planner and test designer). Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set (touch-up after G2 of 2026-12-08)

[C001-ADR-015, C001-OA-016, C001-ADR-013, C001-ADR-010, C001-ADR-014, C001-T-139, C001-T-145, C001-T-143, C001-T-034, C001-T-107, C001-RISK-002, C001-RISK-016, C001-RISK-021, C001-IF-004, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-0819, C001-REQ-1215, C001-REQ-0243, C001-REQ-0234, C001-REQ-0232, C001-REQ-0453, C001-TS-0816, C001-TS-0823, C001-TS-1237, C001-TS-1234, C001-TS-02102, C001-TS-02103, C001-TC-124, C001-NFR-015, C001-DOD-030, C001-COMP-015, C001-CON-13, C001-CON-16, C001-M-07]

## Revision re-review — touch-up after G2 of 2026-12-08 (2026-12-08)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Scope, checks, findings and wording are the critic's, condensed. Statuses and the post-fix check are the conductor's.*

**Scope.** `git diff 3fe6dab -- 20-plan/` plus the new C001-ADR-015 and C001-OA-016. Also: the ADR-013 verification outcome, the ADR-010 banner, C001-T-139, T-145, T-143 and T-034, RISK-002, RISK-016 and RISK-021, `handoff.md`, strategy §4.10 and §6, the work breakdown, test plan §7, and questions log Rounds 32 to 34.

**Checks run (critic).**
- Lint 0/0/0. TR-06, TR-07 and TR-08 are at 100 %, and TR-11 confirms the task graph is acyclic.
- The OA-016 totals are correct (A 4.30, D 3.90, B 3.50, E 3.40, C 2.50).
- ADR-015 rules 1 to 10 match C001-IF-004 and the code (`input.rs`, `terminal/windows.rs`, `line_editor.rs`), except for the line limit (CR-120).
- The box times match the commits in UTC.
- The T-143 and T-034 rows match their commits.
- The calendar shows 207 days everywhere.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 7 |

| ID | Severity | Finding | Status |
|---|---|---|---|
| CR-120 | major | T-139 (:87, :415, :518) and handoff.md:671 ask for "line limits", which ADR-015 rule 5 and cnd-0046 exclude | resolved: removed; the line-editor row reads "no line-length limit (C001-ADR-015 rule 5)" |
| CR-121 | major | The standing-approval rule gives each fix a Targets row, but cnd-0036's fixes under C001-T-107 had none, and handoff.md:448 said "No plan task changes" | resolved: T-107 has three `modify` rows (bd23fde, 3d08775, e707eae), and the hand-off points to them |
| CR-122 | minor | T-145 and strategy :404 name `RetryState::step`, which does not exist | resolved: `Driver::step` |
| CR-123 | minor | RISK-002 claims every task fits the L cap | resolved: the T-139 exception is stated, and T-139 is in Refs |
| CR-124 | minor | Test plan §7 lags T-139 on the stop rule, the count commit and the new tests | resolved: step-3 stop condition, a count commit holding the step-3 end commit, and the new tests named (TC-085 and TC-122 extended, no new TC) |
| CR-125 | minor | ADR-015 cites C001-CON-13 for "no new crate" | resolved: CON-13 is cited as met for dependency direction; Principle 7, C001-NFR-005 and cnd-0040 are cited for "no new crate" |
| CR-126 | minor | OA-016 says D leads only at a 0 % "no new crate" weight; the threshold is below 2 % | resolved: wording corrected |
| CR-127 | minor | ADR-013 and ADR-014 still `proposed` after their G3 | resolved: both `accepted` (G3 3fe6dab); ADR-015 `accepted`, with a decider line |
| CR-128 | minor | Three T-139 lines contradict the reader path (blocked on T-144, Preconditions status, box labels) | resolved |

Known item: the DEL/C1 filter landed in 0dbfa81, which ADR-015 and T-139 now name.

**Post-fix check (conductor, 2026-12-08).** `sdd lint 001 --phase 20-plan` reports 0 errors. Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set (D-057 fix)

[C001-ADR-013, C001-OA-014, C001-ADR-014, C001-OA-015, C001-T-145, C001-T-146, C001-TC-123, C001-TC-124, C001-RISK-035, C001-RB-006, C001-T-139, C001-T-141, C001-T-142, C001-T-143, C001-REQ-0242, C001-REQ-0243, C001-REQ-0532, C001-REQ-0775, C001-AC-0242.1, C001-AC-0243.1, C001-AC-0532.1, C001-AC-0775.1, C001-TS-0570, C001-TS-0571, C001-TS-0572, C001-TS-0573, C001-TS-02100, C001-TS-02101, C001-TS-02102, C001-TS-02103, C001-TS-07546, C001-TS-0823, C001-TS-1237, C001-TS-1348, C001-TS-0977, C001-TS-1382, C001-TC-092, C001-TC-119, C001-TC-120, C001-TC-121, C001-IF-001, C001-IF-011, C001-IF-012, C001-COMP-003, C001-COMP-005, C001-COMP-010, C001-COMP-012, C001-COMP-014, C001-COMP-016, C001-CON-12, C001-CON-13, C001-CON-16, C001-NFR-002, C001-NFR-005, C001-NFR-015, C001-DOD-002, C001-DOD-005, C001-DOD-007, C001-DOD-030, C001-DOD-032, C001-RISK-005, C001-RISK-020, C001-RISK-021, C001-RB-001, C001-ADR-003, C001-T-030, C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-096, C001-T-134, C001-T-144, C001-M-07]

## Revision re-review — D-057 fix (2026-12-07)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Scope, checks, findings and wording are the critic's, condensed. Statuses are the conductor's.*

**Scope.** Focused re-review of the 20-plan revision for D-057 (G3 Revise row of 2026-12-07). Basis: `git diff 7433d6b -- 20-plan/`, plus C001-T-145, C001-T-146 and `60-test-plan.md` §4.9, which were drafted before 7433d6b.
- **New:** C001-ADR-013, OA-014, ADR-014, OA-015, T-145, T-146, TC-123, TC-124, RISK-035, RB-006.
- **Changed:** C001-T-139, T-141, T-142, T-143; `10-strategy.md`, `40-work-breakdown.md`, `60-test-plan.md`, `70-risks.md`, `75-rollout.md`, `78-observability.md`, `handoff.md`, `00-index.md`; questions-log Round 30.
- **P-01's inputs:** 10-spec Rounds 53–55, 20-plan Round 30, cnd-0018, cnd-0020.

**Checks run (critic).**
- Lint 0/0/0. TR-06 494/494, TR-07 146/146, TR-08 1098/1098, TR-11 acyclic.
- Totals: 146 tasks, 206 person-days, 204 calendar days. Critical path 44.5 days; the edge C001-T-146 → C001-T-139 has 6 days of slack. Hand-off items 131–134 are T-144, T-145, T-146, T-139.
- OA-014 and OA-015 arithmetic redone, and the sensitivity statements hold.
- `process-wrap` 11.0.0: `creation-flags` adds no crate, and the crate's own test covers CreationFlags with JobObject.
- Done-when row counts match the spec. The lock-watch rows match 442d0b9.
- ADR-013 and ADR-014 follow from their analyses and stay within C001-CON-16.
- The helper's hand-written `unsafe` declaration is within Q-consoletest-01: the option reads "C001-CON-16 is unchanged.", and the program sits outside the workspace crates.
- The T-139 closing procedure reads the same in every place it is stated. Its gaps are CR-113 to CR-116.

**Known items (wording only).** "Location per the D-057 ADR" in the test plan should name C001-ADR-014 rule 1, and §11 item 92 should be marked applied. ADR-013 rule 6 should say "appended by the architect from the C001-T-146 report". The append changes an approved 20-plan file, so it needs a re-approval route, as for the C001-ADR-009 note.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 7 |

### CR-113 — The closing count's definition counts the red jobs that its own sub-rule excludes
- **Severity:** minor · **Refs:** C001-T-139, C001-NFR-015, C001-DOD-030, C001-RISK-021
- **Evidence:** "the count is the number of finished jobs on the count commit in which no CLI test reached its harness timeout" (`T-139…:185-186`) against "A job that ends red for another reason … does not count and does not reset" (`:187-188`). Also `handoff.md:594` and `60-test-plan.md:561`.
- **Why it matters:** a red job without a timeout counts under the definition but not under the sub-rule. A dropped input record that ends in a wrong answer instead of a wait neither counts nor resets.
- **Suggested fix:** count green jobs with no harness timeout. A red job from a failing CLI test resets the count unless its report shows a cause other than unread input. Runner faults and cancelled jobs neither count nor reset. Align the hand-off and the test plan.
- **Status:** resolved. C001-T-139 "Closing count", the hand-off D-057 bullet and test plan §7 and §8 state the same rule. A failing C001-TC-124 console check also resets the count, as a defect against C001-T-146. A job red only from tests that are neither CLI tests nor C001-TC-124 checks neither counts nor resets.

### CR-114 — Commits during the closing count: the freeze is stated only in C001-T-139, and a new count commit has no way to start the count workflow
- **Severity:** minor · **Refs:** C001-T-139, C001-T-096, C001-M-07
- **Evidence:** the freeze is at `T-139…:196-199`. The hand-off's C001-T-096 freeze covers only the counted runs (`handoff.md:462-464`, `:758-760`). The workflow's trigger is a `paths`-limited push (`T-139…:178-179`).
- **Why it matters:** C001-T-096 commits can reset the count. A re-run repeats the old commit, and the `paths` filter starts nothing on a new head. Whether `d057-count.yml` stays during a return to step 2 is not stated.
- **Suggested fix:** extend the C001-T-096 freeze to the closing count. Define the count commit as the head started by a push that changes `d057-count.yml`. State whether a return to step 2 removes the count workflow.
- **Status:** resolved.
  - The hand-off freeze on C001-T-096 now runs from the count commit to the 10th counted run.
  - The count commit is the head that a push changing `d057-count.yml` starts, after the last commit that resets the count. After a reset, a push of a comment line starts a new count commit.
  - A return to step 2 removes the count workflow in its first commit.

### CR-115 — "What remains of its time box" cannot be computed after D-057
- **Severity:** minor · **Refs:** C001-T-139, C001-RISK-021
- **Evidence:** `T-139…:51`, `:193-194`, `:240`, `:153-154`.
- **Why it matters:** the plan records neither when the time box started nor how much of it steps 2 and 3 used.
- **Suggested fix:** record the first attempt's time and the time used or left (steps 2 and 3 ran from 11:11Z to 17:10Z on 2026-12-07, with an 8 h box per cnd-0008).
- **Status:** resolved. C001-T-139's Intent records the first attempt (11:11Z), the 8 h box (cnd-0008, ending 19:11Z), the end of steps 2 and 3 (17:10Z) and the remaining 2 h 01 min. Every return to step 2 uses that remainder, and the stop rule applies when it runs out. Test plan §7 says the same.

### CR-116 — The 100 count jobs run only the `cli_*` targets, but the hang rate behind Q-winconsole-02 was measured on the full Windows test step
- **Severity:** minor · **Refs:** C001-T-139, C001-NFR-015, C001-DOD-030, C001-RISK-021
- **Evidence:** 10-spec `questions-log.md:1478`; d052-repro ran the full step (`T-139…:275`); the count jobs run `cli_*` only (`:181-183`; `60-test-plan.md:559-560`).
- **Why it matters:** 100 clean jobs confirm the cause only if the jobs would hang at the measured rate without the fix.
- **Suggested fix:** run the d052-repro job content (the full Windows step) under the same load, or state why `cli_*`-only jobs reproduce the measured conditions.
- **Status:** resolved. P-01 chose Q-d057count-01 "Full step, like the repro (Recommended)" (Round 31): each count job runs `cargo test --workspace --all-targets --no-fail-fast` under the d052-repro load. C001-T-139, the `d057-count.yml` Targets row, C001-RISK-021, strategy §4.9 and test plan §7 and §8 follow it. The count is about one working day of CI time, and the totals are unchanged.

### CR-117 — ADR-014 rule 5's "same command" uses root-relative paths, but integration tests run from the package directory
- **Severity:** minor · **Refs:** C001-ADR-014, C001-T-146, C001-TC-124
- **Evidence:** `ADR-014…:107-113`, `:138-139`; `T-146…:97`.
- **Why it matters:** cargo runs `oxigent-it` tests from `crates/oxigent-it`, so the command finds no manifest there, or builds into a second target directory.
- **Suggested fix:** state that both paths resolve from the repository root, and from `CARGO_MANIFEST_DIR/../..` in the test support.
- **Status:** resolved. ADR-014 rules 5 and 6 and its Consequences, and the C001-T-146 console.rs row, CI build step row and Verification command, say that the paths resolve from the repository root. The test support derives the root as `CARGO_MANIFEST_DIR/../..` and runs the command from it.

### CR-118 — ADR-014 and the hand-off cite only C001-CON-16, but the helper's `unsafe` code is governed by constitution Principle 2
- **Severity:** minor · **Refs:** C001-ADR-014, C001-CON-16, C001-T-146
- **Evidence:** "No `unsafe` code without an ADR that justifies it." (`constitution.md:23`); `ADR-014…:154`; `handoff.md:53`, `:60`.
- **Why it matters:** C001-CON-16 does not reach a package outside the workspace crates, and Principle 2 is met only if ADR-014 says it is the justifying ADR.
- **Suggested fix:** ADR-014 "Constraints" cites Principle 2 as justified by rule 3, and the hand-off rule "No `unsafe` code" cites Principle 2.
- **Status:** resolved. ADR-014's Constraints and Context cite Principle 2. The hand-off rule cites "C001-CON-16; constitution Principle 2", and its T-146 sentence names C001-ADR-014 as the justifying ADR.

### CR-119 — The test plan's §7 rows for `fmt`, `clippy` and `deny` lack the helper commands of ADR-014 rule 6
- **Severity:** minor · **Refs:** C001-T-146, C001-ADR-014, C001-NFR-005, C001-RISK-035
- **Evidence:** `60-test-plan.md:443`, `:449`; item 92 at `:2383-2384`.
- **Why it matters:** §7 is the plan's CI job list. Read alone, it shows the helper with no format, lint or licence check.
- **Suggested fix:** add the ADR-014 rule 6 commands and close item 92.
- **Status:** resolved. The §7 `fmt`/`clippy`, `deny` and `test` rows carry the ADR-014 rule 5 and 6 commands for `tools/console-check/`, and §11 item 92 is marked settled.

### G3 readiness (critic)
No blocker and no major. CR-113 to CR-116 decide when D-052 and D-057 close, so fix them in this pass, together with CR-117 to CR-119.

**Post-fix check (conductor, 2026-12-07).**
- `sdd lint 001` reports 0 errors, 0 warnings and 0 info.
- Trace is 100 % (TR-06 494/494, TR-07 146/146, TR-08 1098/1098), and TR-11 is acyclic.
- "location per the D-057 ADR" and the `cli_*`-only count wording ("exactly as `test-windows-cli` runs them") are gone from 20-plan.
- Principle 2, `CARGO_MANIFEST_DIR/../..`, the 2 h 01 min remainder and `d057-count.yml` appear where the fixes put them.
- The known item "ADR-013 rule 6" is now worded "appended by the architect from the C001-T-146 report". That append changes an approved file, so it goes through the conductor as a later plan revision or re-approval, like the C001-ADR-009 note.
- Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set

**Reviewed set of the earlier re-review (CR-103 to CR-109).** The frontmatter now holds the D-057 set, so the earlier set is kept here: [C001-T-090, C001-TC-092, C001-NFR-002, C001-TC-087, C001-TC-088, C001-TC-096, C001-T-085, C001-T-086, C001-T-097, C001-T-107, C001-T-108, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-RISK-002, C001-T-094, C001-T-095, C001-TC-099, C001-NFR-008, C001-NFR-009, C001-DOD-023, C001-DOD-024, C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144, C001-T-093, C001-T-096, C001-T-098, C001-T-099, C001-T-101, C001-TC-095, C001-TC-099, C001-TC-117, C001-TC-118, C001-TC-119, C001-TC-120, C001-TC-121, C001-TC-122, C001-TS-01015, C001-TS-0823, C001-TS-1237, C001-TS-0837, C001-TS-0911, C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0976, C001-TS-0977, C001-TS-1336, C001-TS-1337, C001-TS-1338, C001-TS-1339, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355, C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1372, C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1378, C001-TS-1379, C001-TS-1380, C001-TS-1381, C001-TS-1382, C001-TS-1383, C001-REQ-0107, C001-REQ-0819, C001-REQ-0907, C001-REQ-1215, C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939, C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944, C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236, C001-REQ-1242, C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-REQ-1268, C001-REQ-1269, C001-REQ-1270, C001-NFR-007, C001-NFR-011, C001-NFR-015, C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-022, C001-DOD-026, C001-DOD-030, C001-DOD-038, C001-COMP-001, C001-COMP-007, C001-COMP-012, C001-COMP-014, C001-COMP-015, C001-RISK-011, C001-RISK-015, C001-RISK-016, C001-RISK-021, C001-RISK-027, C001-RISK-030, C001-RISK-033, C001-RISK-034, C001-M-07, C001-RB-001]

## Verification — CR-103 to CR-109 (2026-12-07)

*Written by the conductor from the critic's report (returned inline); verdicts, findings and wording are the critic's, condensed; statuses are the conductor's.*

**Scope.** Narrow re-review of the fixes for CR-103 to CR-109 and Round 29 (Q-d052blocking-01): `handoff.md:454-692`; task files C001-T-093, C001-T-139, C001-T-140, C001-T-142 to C001-T-144, C001-T-096 "Oracle route"; `10-strategy.md` §4.7, §4.8, §6; `40-work-breakdown.md` Totals; `60-test-plan.md` §7, §8, §11 items 88–90; C001-RISK-021; `00-index.md`. As built: `ci.yml:375-423`, `nfr002_latency.rs:50`, `:367`, `:390`, `d052-loop.yml` at f4e23e7.

**Checks.** Lint 0/0/0; trace TR-01 to TR-08 100 %, TR-11 acyclic; 203 person-days, critical path 44.5 days. Verdicts: CR-103, CR-104, CR-105, CR-106, CR-108, CR-109 resolved; CR-107 partly resolved (trigger carried as CR-110). `!cancelled()` ownership by C001-T-093 consistent; as built no `if:` is dropped, and a `nfr002` hang ends as a failed step, so `!cancelled()` works.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 1 | 2 |

### CR-110 — The temporary reproduction workflow is `workflow_dispatch` only, but a workflow that is not on the default branch cannot be dispatched
- **Severity:** major · **Refs:** C001-T-139, C001-T-096, C001-RISK-021
- **Evidence:** `T-139…:210`, `:266`, `:316`; `T-096…:85-86` ("can be dispatched only once its file is on the default branch"); `.github/workflows/d052-loop.yml:3-4` at f4e23e7 (push trigger for that reason).
- **Suggested fix:** trigger on `push` to the milestone branch with `paths` limited to the workflow file (route of f4e23e7), new attempts by rerun or a push that changes the file; or a file-only PR to `main` with its removal in the end rule.
- **Status:** resolved — f4e23e7 route (push to the milestone branch, `paths` limited to the workflow file) in C001-T-139 Targets, step 2, Done-when, `handoff.md` D-052 point 2, `10-strategy.md` §4.8 and §6; no `workflow_dispatch` left for this workflow (conductor check: the one remaining in `T-093…:110` dispatches `ci.yml`, which is on `main`).

### CR-111 — Which hangs reset C001-T-139's count is stated two ways since Round 29, and a "re-run failed jobs" attempt could count without running the Windows legs
- **Severity:** minor · **Refs:** C001-T-139, C001-NFR-015, C001-DOD-030, C001-RISK-021
- **Evidence:** `handoff.md:589-591`, `:594`, `:599-601`; `T-139…:151`, `:153-155`, `:159-160`; `70-risks.md:40`; `questions-log.md:562` ("10 clean runs").
- **Suggested fix:** any CLI test reaching its harness timeout in any job of a counted attempt resets the count and is D-052 evidence; say whether a hang outside the Windows legs sends the task back to step 2; a counted attempt is a new run or a re-run of all jobs, never failed jobs only. Apply in T-139, `handoff.md:599-601`, C001-RISK-021, `60-test-plan.md:527`, `:812`.
- **Status:** resolved — one counted-run rule, identical in `T-139…:152`, `handoff.md:616`, `70-risks.md:40`; test plan `:527-532`, `:816`, §11 item 91; every "both Windows legs" now reads "every job green, both Windows legs included" (`handoff.md:632`, `75-rollout.md:226`).

### CR-112 — The D-055 rule still says C001-T-093's code is committed and its other Done-when items are unchanged
- **Severity:** minor · **Refs:** C001-T-093, C001-DOD-023, C001-TC-096
- **Evidence:** `handoff.md:503-505`; `T-093…:96-97`, `:111-112`, `:114`; compare `handoff.md:439-440` (C001-T-096 "after its last commit").
- **Suggested fix:** name C001-T-093's remaining `!cancelled()` commit in D-055 point 2; place it before C001-T-140 in list order, or make its `done` run the first all-green run after both C001-T-142 lands and its own last commit; say its Done-when gained the condition and the rerun record.
- **Status:** resolved — `handoff.md` D-055 point 2 names C001-T-093 step 5 (`!cancelled()`, its last commit, before C001-T-140) and its `done` run after C001-T-142 lands and after that commit; C001-T-093 Intent, step 5 and Done-when aligned.

### G3 readiness
Post-fix (conductor): CR-110 to CR-112 resolved; lint and trace re-run below at the gate. No open blocker or major.

Critic's note: not ready until CR-110 is fixed; CR-111 and CR-112 in the same pass; then a narrow check of `T-139…:150-161`, `:210`, `:266-268`, `:316`, `handoff.md:502-505`, `:588-602`, C001-RISK-021, `60-test-plan.md:527`, `:812`.

## Revision re-review — D-055 fixes and D-052 recurrence (2026-12-07)

*Written by the conductor from the critic's report (the critic returned its section inline); scope, checks, findings and wording are the critic's, condensed; statuses are the conductor's.*

**Scope.** Re-review after the fixes for CR-97 to CR-102 and 20-plan questions-log Rounds 25 to 28 (Q-t139early-01, Q-d055close-01, Q-d052recur-01, Q-d052windows-01, Q-d052order-01). `handoff.md` rules "Schema copies", "CLI session additions", "Defects D-052, D-053 and D-054", "D-055 order and evidence", "D-052 recurrence and the Windows CLI job", "Windows Ctrl+C in CI", gate row, list preamble; task files C001-T-093 to C001-T-096, C001-T-098, C001-T-099, C001-T-101, C001-T-139 to C001-T-144; `10-strategy.md` §1–§3, §4.6–§4.8, §6; `40-work-breakdown.md`; `60-test-plan.md` §7, §8, §11 items 87–89; `70-risks.md`; `75-rollout.md`; `78-observability.md`; `00-index.md`. As built: `ci.yml` (HEAD 875fd5e), `crates/oxigent-it/tests/` (`nfr002_latency.rs`, `nfr003_canary.rs`, `nfr006_network.rs`, `cli_single_turn.rs:585`, `cli_trust.rs:655-692`).

**Checks run (critic).** Lint 0/0/0; trace TR-06 490/490, TR-07 144/144, TR-08 1089/1089, acyclic. 18 S, 58 M, 68 L = 203 person-days; C001-M-07 33.5. Chain C001-T-137 (38) → C001-T-142 (40) → C001-T-144 (41) → C001-T-139 L (43) → C001-T-099 (44) → C001-T-101 (44.5).

**Status of CR-97 to CR-102.** All resolved (evidence: `handoff.md:477-480`, `:484-486`, `:511-512`, `:517-518`, `:441-442`, `:544-547`, `:626`; `T-139…:60-61`, `:78-84`; `T-143…:128-129`; `60-test-plan.md:799`; `75-rollout.md:231-233`). Leftovers of CR-98 carried as CR-103 and CR-106.

**Decisions and planner additions.** Rounds 25 to 28 applied; Round 28 uncited (CR-104); "rejoin when D-052 closes" read without saying so (CR-105); "added" widened to "adds or changes" (CR-106). Planner additions pass: C001-T-139 M → L (arithmetic checked); `test-windows-no-gitbash` not split (its only `cli_*` test runs without a pseudo-terminal); step 4 after C001-T-144 even when fixed early (in the chosen option text of Q-t139early-01). "Not reproduced" survives only as dropped or superseded history.

**Green-CI reachability (mandatory check).** Sequence A (cause fixed): every open C001-M-07 task reaches `done`; the branch freezes only during the counted runs. Sequence B (C001-T-139 stops at its time box, Round 28): all tasks reach `done` except C001-T-139, C001-T-099, C001-T-101 and the alpha.7 tag, which hinge on P-01's ruling, as `60-test-plan.md:799`, `75-rollout.md:228` and `handoff.md:581-582` state. Gaps: the CLI runs of `nfr002_latency` and the Linux/macOS `cli_*` targets stay in blocking legs (CR-103); the every-target check needs a definition (CR-108).

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 1 | 6 |

### CR-103 — A D-052 hang can still turn a blocking leg red: the CLI runs of `nfr002_latency` are not `cli_*` targets, and no rule says whether a rerun counts
- **Severity:** major · **Refs:** C001-T-139, C001-T-090, C001-TC-092, C001-T-093, C001-RISK-021, C001-M-07
- **Evidence:** `handoff.md:538-539`, `:548-549`, `:563-564`, `:493-494`; `crates/oxigent-it/tests/nfr002_latency.rs:17-23`, `:390`; `T-139…:172`; `ci.yml:399-409`, `:103`, `:242`, `:299`; `T-093…:103`; `questions-log.md:683`; `70-risks.md:40`.
- **Why it matters:** the smoke run of C001-TC-092 drives two ConPTY CLI runs per Windows `test` attempt in the blocking leg, through the wait that hung in C001-TS-0823; the `nfr` job's Windows leg runs 100 such runs before `nfr008_kill`, so a hang there also skips the loop C001-T-093 needs. No rule says whether a rerun counts.
- **Suggested fix:** state where these runs lie and whether a rerun counts (Q-d052blocking-01); `nfr008_kill` and `ts_0906` run even when `nfr002_latency` fails; "keeps a hang out of the blocking legs" holds only for the Windows `cli_*` targets.
- **Status:** resolved — `handoff.md:594-596`; `T-093…:77` (`!cancelled()`); side effects carried as CR-111, CR-112.

### CR-104 — Round 28 is applied but cited nowhere; the plan credits it to the planner
- **Severity:** minor · **Refs:** C001-T-140, C001-T-139, C001-M-07
- **Evidence:** `10-strategy.md:353`; `00-index.md:43`; `handoff.md:519`; `questions-log.md:686`.
- **Suggested fix:** cite Q-d052order-01 in §4.8 (heading "Rounds 26 to 28"), the hand-off rule title and point 2, C001-T-139 "Order" and stop rule, C001-T-140 Preconditions; index "Rounds 1–29".
- **Status:** resolved — `10-strategy.md:355`; `T-140…:95`; `handoff.md:542-543`; `00-index.md:43`.

### CR-105 — "The CLI tests rejoin the leg when D-052 closes" became "rejoin before the counted runs", without being named a reading; a hang during the count has no split
- **Severity:** minor · **Refs:** C001-T-139, C001-NFR-015, C001-DOD-030
- **Evidence:** `questions-log.md:667`; `handoff.md:571-573`, `:584`; `T-139…:256`.
- **Suggested fix:** state the reading ("in the restoring commit whose counted runs close D-052"); a hang during the count restores the split until the task is back at step 4.
- **Status:** resolved — `handoff.md:613-620`; `T-139…:121-124`.

### CR-106 — The own-failure rule says "adds or changes" where P-01 said "added"
- **Severity:** minor · **Refs:** C001-T-139, C001-T-143, C001-T-144, C001-TS-0823, C001-TS-1237
- **Evidence:** `questions-log.md:627`; `handoff.md:484-486`, `:569-570`; `T-139…:113-114`; `T-143…:48-50`; `T-144…:123`; `crates/oxigent-it/tests/cli_trust.rs:655`, `:687-690`.
- **Suggested fix:** own failure when the test was added by the task, or when its hang report points to the task's own changes (harness modes, hold step); a done test changed in its assertions only stays D-052 evidence. Apply in hand-off, C001-T-139, C001-T-142 to C001-T-144, `60-test-plan.md:512-513`, C001-RISK-021.
- **Status:** resolved — `handoff.md:604-605`; `T-139…:137-138`; `T-142…:54-56`; `T-143…:48-52`; `T-144…:65-68`; `60-test-plan.md:512-515`; `70-risks.md:40`.

### CR-107 — The temporary reproduction workflow has no trigger and no end before step 4
- **Severity:** minor · **Refs:** C001-T-139, C001-RISK-021
- **Evidence:** `T-139…:178`, `:150-151`; `questions-log.md:655`.
- **Suggested fix:** `workflow_dispatch` only, dispatched on the milestone branch; or removed when step 3 ends; say what happens after a stop.
- **Status:** partly resolved — end rule fixed (`T-139…:210`); the `workflow_dispatch` trigger cannot be dispatched off the default branch, carried as CR-110.

### CR-108 — "Test target" in the every-target check is undefined
- **Severity:** minor · **Refs:** C001-T-139, C001-T-140, C001-NFR-015
- **Evidence:** `T-139…:176`; `60-test-plan.md:430`; `T-140…:120`; `nfr002_latency.rs:354`.
- **Suggested fix:** every target that `cargo test --workspace --all-targets` runs (lib, bins, integration tests, examples, benches), compared with the two steps' selection and printed.
- **Status:** resolved — `T-139…:208`; `60-test-plan.md:430`.

### CR-109 — Earlier history keeps "step 2 done" and the old counted-run commit without a superseded mark
- **Severity:** minor · **Refs:** C001-T-139, C001-T-144, C001-M-07
- **Evidence:** `10-strategy.md:318`, `:326`, `:330`, `:719`; `40-work-breakdown.md:742-743`; `handoff.md:469-471`.
- **Suggested fix:** mark in place "(superseded by §4.8: step 2 runs again since Round 26; the counted-run commit is the restoring commit since Round 27)".
- **Status:** resolved — `10-strategy.md:319-320`, `:327`, `:331`, `:725-726`; `40-work-breakdown.md:744-745`; `60-test-plan.md:2272`.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: TR-06 490/490 |
| plan | P2 | CR-103, CR-107, CR-108 |
| plan | P3 | CR-103; otherwise pass: acyclic, 203 person-days, 44.5 days |
| plan | P4 | pass: TR-08 1089/1089; §8 and §11 item 89 match |
| plan | P5 | CR-103 (C001-RISK-021 overclaims) |
| plan | P6 | pass; C001-RB-001 unchanged |
| plan | P7 | pass: CI configuration only |
| re-review | Rounds 25 to 28 applied exactly | CR-104, CR-105, CR-106 |
| re-review | History marked superseded | CR-109 |

### Why no further findings
No `implements`, `verified_by` or test case changed; every `depends_on` naming C001-T-139 to C001-T-144 checked; C001-RISK-021 and C001-RISK-034 carry the new triggers; blocking-leg definition, `test-windows-cli` evidence rule, restoring commit, stop rule and C001-T-139 states read the same across the hand-off, task files, §3, §4.8, §7, §8, risks, rollout and observability, except CR-104 and CR-109.

### G3 readiness
Not ready until CR-103 to CR-109 are fixed.

## Revision re-review — D-055 reorder (2026-12-07)

*Written by the conductor from the critic's report (the critic run could not write its draft file); scope, checks, findings and wording are the critic's, condensed; statuses and the post-fix check are the conductor's.*

**Scope.** Focused re-review of the 20-plan revision for D-055: 20-plan questions-log Round 24 (Q-d055-01 option A, Q-d055evidence-01 "First all-green run", Q-oracleroute-01 "CI route"). Tasks C001-T-093, C001-T-094, C001-T-096, C001-T-139 to C001-T-144 and, through their links, C001-T-095, C001-T-098, C001-T-099; `handoff.md` rules "Schema copies", "CLI session additions", "Defects D-052, D-053 and D-054", "D-055 order and evidence", the C001-M-07 gate row, ordered list items 125 to 134; `10-strategy.md` §2, §3, §4.6, §4.7, §6; `40-work-breakdown.md`; `70-risks.md` (C001-RISK-021, C001-RISK-034); `75-rollout.md`; `00-index.md`; `60-test-plan.md` §7, §8. Read as built: `git show` a48f47a, 8107426, a85f0ac, 5edbe6c, 875fd5e, 9da6ea8; `.github/workflows/ci.yml`, `oracle.yml`; `crates/oxigent-cli/tests/args.rs`, `src/help.rs`; `scripts/ci/signature-sheets/`.

**Checks run (critic).** Lint 0/0/0; trace TR-06 490/490, TR-07 144/144, TR-08 1089/1089, acyclic. Only `depends_on` of C001-T-139, C001-T-142, C001-T-143, C001-T-144 changed. Critical path recomputed 43.5 days (C001-T-137 → C001-T-142/T-143 → C001-T-144 → C001-T-098 → C001-T-099 → C001-T-101; C001-T-139 ends day 42). a85f0ac is the first task commit after G3 eb99d12; 5edbe6c holds the D-054 driver work; `oracle.yml` is `workflow_dispatch` only, pins Claude Code 2.1.332 and rg 14.1.1, reads the secret in its "Run" step only.

**Decisions applied.** Q-d055-01, Q-d055evidence-01 and Q-oracleroute-01 applied as worded. Planner additions: edge C001-T-144 → C001-T-139 — necessary consequence of option A, but task-level, so it also put steps 1 to 3 after C001-T-144 (root of CR-97, CR-98); start-before-done of C001-T-141 on C001-T-140 and of C001-T-142 on C001-T-140/T-141 — necessary; of C001-T-143 — overreach (CR-99).

**Green-CI reachability (mandatory check).** `args.rs` help test: the only difference is the `--list-sessions` line (`oxigent-cli.md:30` vs `help.rs:20-21`), covered by C001-T-142's `help.rs` Target; the same test runs in `test`, `msrv`, `coverage`. `doc`: the six items of 9da6ea8 are all C001-T-140 Targets; no allow-list entry to remove. `metadata`: green since a85f0ac. A rule-abiding sequence (C001-T-140 → C001-T-141 → C001-T-142 → run R → C001-T-143 → C001-T-144 → counted runs) reaches green for every open C001-M-07 task, unless a hidden Linux/macOS failure of C001-T-139 step 1 (CR-97) or a recurring hang (CR-98) occurs. No commit rule freezes the branch in a way that blocks the order.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 4 |

### CR-97 — C001-T-139 step 1 has no Linux or macOS evidence, and no rule lets it be fixed before C001-T-144
- **Severity:** major · **Refs:** C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-144, C001-M-07
- **Evidence:** `T-139…:184` (self-tests on Linux, macOS and Windows); a48f47a "green on Windows from PowerShell", self-tests without `cfg` gate (`crates/oxigent-it/tests/cli_harness.rs:448-449`, `:479-480`, `:502-503`); `handoff.md:468`, `:485`, `:420`; `T-139…:9`, `:121-122`; `T-144…:114`; `ci.yml:103` (no `--no-fail-fast` on Linux/macOS).
- **Why it matters:** run R after C001-T-142 is step 1's first Linux/macOS run; a failure there can be fixed only by C001-T-139, which may commit only after C001-T-144, which needs run R: the D-055 cycle again.
- **Status:** resolved — early-commit case (a), `handoff.md:477-479`, `T-139…:60-61`, `T-142…:52-54` (verified by the critic's next re-review, above).

### CR-98 — A hang that recurs during C001-T-140 to C001-T-144 re-creates the cycle, and the hang rule takes over hangs of the running task's own tests
- **Severity:** major · **Refs:** C001-T-139, C001-T-142, C001-T-143, C001-T-144, C001-RISK-021
- **Evidence:** `T-139…:49-54`, `:119-120`; `handoff.md:498`, `:681-682`; `T-143…:83-84`, `:107`, `:109`.
- **Why it matters:** a recurring hang leaves no all-green run, and steps 2 and 3 of C001-T-139 sit after C001-T-144; a timeout of the running task's own new test is filed under D-052 and voids "not reproduced".
- **Status:** resolved — early-commit case (b), own-failure rule and Windows CLI job, `handoff.md:479-486`, `:544-547`; leftovers carried as CR-103 and CR-106.

### CR-99 — "Start before done" reaches further than option A forces, and the task files credit it to P-01
- **Severity:** minor · **Refs:** C001-T-143, C001-T-142, C001-T-141, C001-T-140, C001-T-093, C001-T-094
- **Evidence:** `handoff.md:486-487`, `:490`, `:494-496`; `T-142…:131`, `:173`; `T-143…:116`.
- **Suggested fix:** limit point 3 to C001-T-141 (on C001-T-140) and C001-T-142 (on both); restore "C001-T-140 and C001-T-141 done" in C001-T-143's Preconditions; cite "consequence of Q-d055-01, option A"; state that C001-T-093 and C001-T-094's place before C001-T-140 is not a wait.
- **Status:** resolved — `handoff.md:504-505`, `:511-512`; `T-143…:128-129`; `T-141…:96-97`.

### CR-100 — Two records keep the old counted-run commit and the old not-reproduced condition
- **Severity:** minor · **Refs:** C001-M-07, C001-T-139
- **Evidence:** `60-test-plan.md:766`; `10-strategy.md:105`; `75-rollout.md:212-213` vs `handoff.md:425`.
- **Suggested fix:** §8 C001-M-07 row names the counted-run commit (with a §11 item); rollout adds "nor in any CI run of C001-T-140 to C001-T-144".
- **Status:** resolved — `60-test-plan.md:799` (§8 row) and §11 item 88; `75-rollout.md` aligned.

### CR-101 — C001-T-096 "may finish before" the session tasks, but no run before C001-T-142 lands can carry its done report
- **Severity:** minor · **Refs:** C001-T-096, C001-TS-01015, C001-M-07
- **Evidence:** `handoff.md:467`, `:497-498`, `:547`; `T-096…:65`, `:89`.
- **Suggested fix:** operator runs and their commits may come before or after the session tasks; the done report names the first all-green run after its last commit.
- **Status:** resolved — `handoff.md:441-442`; `T-096…:250`.

### CR-102 — D-055 has no closing rule, and C001-T-139 has no state while it waits for C001-T-144
- **Severity:** minor · **Refs:** C001-T-139, C001-M-07
- **Evidence:** `handoff.md:416`, `:464-499`, `:537`, `:718`; `75-rollout.md:216`; `T-139…:8`, `:16`, `:61`, `:120`.
- **Suggested fix:** closing rule per Q-d055close-01 (Round 25, "At this G3 approval"); name D-055 in the gate row and the rollout defect line; state C001-T-139's status until C001-T-144 is done and commit its move to `in-progress` before the first counted attempt.
- **Status:** resolved — closing rule `handoff.md:517-518`; gate row `:626`; `75-rollout.md:231-233`; C001-T-139 status `T-139…:78-84`.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: no `implements` changed; TR-06 490/490 |
| plan | P2 | CR-97, CR-101 |
| plan | P3 | CR-97, CR-98, CR-99; TR-11 acyclic; 43.5 days |
| plan | P4 | CR-100; TR-08 1089/1089 |
| plan | P5 | pass: C001-RISK-021, C001-RISK-034 |
| plan | P6 | CR-100, CR-102; C001-RB-001: pass |
| plan | P7 | pass: no crate or mechanism decision |

### Why no further findings
Order and evidence changed only; `implements`, `verified_by` and test cases unchanged; every `depends_on` naming C001-T-139 to C001-T-144 checked against the list and the work breakdown; the remaining cycles run through the CI state (CR-97, CR-98), not the graph; the oracle route adds no workflow step.

### G3 readiness
Not ready until CR-97 to CR-102 are fixed. (Post-fix: all resolved; see the section above.)

## Revision re-review — CLI session additions, D-052, D-053, D-054 (2026-12-07)

*Written by the conductor from the critic's report (the critic run had no Edit tool); scope, checks, findings and wording are the critic's, condensed; statuses and the post-fix check are the conductor's.*

**Scope.** Focused re-review of the 20-plan revision: new C001-T-139 to C001-T-144; changed C001-T-093 (D-053), C001-T-096 (D-054), C001-T-098, C001-T-099, C001-T-101; `60-test-plan.md` §1, §2, §4.7, §4.8 (C001-TC-117 to 122), §5, §7, §8, §11, §12; strategy, work breakdown, risks, rollout, observability, hand-off, index. Decisions: 10-spec Rounds 48–52; 20-plan Rounds 21–23. Code and workflows read as built, `git show edd6dfe`.

**Checks run (critic).** Lint 0/0/0; trace TR-06 490/490, TR-07 144/144, TR-08 1089/1089, acyclic. Counts 144 tasks (18 S, 59 M, 67 L), 202 person-days; critical path recomputed 44.5 days. Placement: every Needs entry of C001-TC-117 to 122 resolves in the owning task's closure. C001-T-142 route (`main.rs:61-69`, `:70-83`, `:114`) as built. CR-128 Windows split consistent. `nix` 0.32 pinned, `inotify` feature via the "to verify" rule, no new crate. D-053 Targets, test-first record (22a7c32, CI 47700308703) and closing rule agree.

**Post-fix check (conductor).** P-01 Q-d052repro-01 "Done, close as not reproduced" (Round 23) applied. `sdd lint 001 --phase 20-plan` 0/0/0; `sdd trace 001` TR-06 490/490, TR-07 144/144, TR-08 1089/1089, acyclic; no edge or estimate changed; critical path 44.5 days.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 3 | 4 |

### CR-89 — The 10-run Done-when of C001-T-139 could not be decided, and its no-reproduction path reached no done state
- **Severity:** major · **Refs:** C001-T-139, C001-M-07, C001-NFR-015, C001-DOD-030, C001-RISK-021
- **Evidence:** `T-139…:43-44`, `:93-95`, `:102-104`, `:122`; `10-strategy.md:112`; `75-rollout.md:201-203`; reruns keep their run ID (`change.md:67`); `ci.yml:26-28` cancels runs of the same ref.
- **Status:** resolved — "Counted runs" rule (one `ci` attempt on the last commit, both Windows legs green, "run ID / attempt"; a hang or any other red Windows leg resets; a cancelled attempt neither counts nor resets; later commits restart the count); "Hang not reproduced" rule per Q-d052repro-01; three-branch Done-when aligned in §3, §4.6, rollout, C001-RISK-021 and the D-052 closing rule; test plan §8 aligned (item 87).

### CR-90 — Order statements ignored that C001-T-096 is in progress; C001-T-142 step 1 ran before its preconditions
- **Severity:** major · **Refs:** C001-T-139, C001-T-096, C001-T-142, C001-T-093, C001-T-094, C001-M-07
- **Evidence:** `handoff.md:405-406`, `10-strategy.md:62`, `:93`; `T-096…:8`, `:128`; edd6dfe, be1f54f; `handoff.md:377-379`, `:461`; `T-142…:105-107`.
- **Status:** resolved — C001-T-096 named as started (edd6dfe), independent of C001-T-139, in `handoff.md`, strategy §1/§2 and C001-T-139; state note in C001-T-096 with built Targets as "modify"; schema copy: the one allowed exception to the list rule — step 1 of C001-T-142 is the first commit after G3, C001-T-142 stays `todo` until step 2, its done report names that commit.

### CR-91 — CLI Targets missed `main.rs` › `line_based` and `run.rs` › `single_turn`
- **Severity:** major · **Refs:** C001-T-144, C001-T-143, C001-T-142, C001-TS-1374, C001-TS-1383, C001-TS-1345, C001-REQ-1268, C001-DOD-038
- **Evidence:** `main.rs:217-218`, `:230`; `conversation.rs:208-209`, `:223-227`; `signals.rs:1-3`, `:25`; `run.rs:102-103`.
- **Status:** resolved — C001-T-144 targets `main.rs` › `line_based`, `conversation.rs` › `converse` and `terminate`, and one end routine (error line, read-back check, restore, session line last, exit status); C001-T-143 targets `run.rs` › `single_turn` and `main.rs` (`Options` is `Clone`); C001-T-142 listing signals through `SignalSource` in `sessions.rs` or `main.rs`.

### CR-92 — Terminal runs reading standard output did not name the capture mode
- **Severity:** minor · **Status:** resolved — C001-TC-120 to 122 and the C001-T-142/143/144 Targets name the `pty` capture mode of C001-T-083; both mixed modes capture standard output apart; capture-mode list in `handoff.md` extended.

### CR-93 — D-054 driver precondition and gateway-miss handling
- **Severity:** minor · **Status:** resolved — precondition bound to each side's prompt request; a request forwarded without the cap or with `thinking` is a harness failure (run stops, no outcome, does not count for D-054); driver drops `blocked_by` and `oracle_env.CLAUDE_CODE_MAX_OUTPUT_TOKENS`; mirrored in C001-TC-099, C001-RISK-015 and `handoff.md`.

### CR-94 — C001-T-139 Targets named a non-existent step and function, missed two waits
- **Severity:** minor · **Status:** resolved — `run_filtered_tests.py nogitbash_ --workspace --no-fail-fast` (extra args passed before `--`); hang report on every timeout path (`pty.rs` › `wait_for`, `wait_for_line`, `wait_timeout`; `harness.rs` › `wait_for_stdout`, `wait_for_line`, `wait_for_stderr`, `wait`); three self-tests.

### CR-95 — Test-plan rows lagged the task files
- **Severity:** minor · **Status:** resolved — §2 `session-files` (`File::set_modified`, file modes, writer in the test module only), C001-TC-119 (`inotify` feature of the pinned `nix`), §7 both Windows steps and non-blocking child state, §8 C001-M-07 exit (item 87).

### CR-96 — The alpha.7 rollout said the additions change no existing output
- **Severity:** minor · **Status:** resolved — `75-rollout.md`: standard output and json/jsonl unchanged, standard error gains the session line and the resume display; C001-T-099 requires a CHANGELOG "Changed" item.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: TR-06 490/490 |
| plan | P2 | CR-89, CR-91, CR-94 |
| plan | P3 | CR-90; otherwise pass: acyclic, 44.5 days |
| plan | P4 | CR-92, CR-93, CR-95; TR-08 1089/1089 |
| plan | P5 | pass: C001-RISK-034, 021, 027, 011, 015, 016, 030, 033 |
| plan | P6 | CR-96, CR-89; C001-RB-001: pass |
| plan | P7 | pass: no new crate |

### G3 readiness
CR-89 to CR-96 resolved; Q-d052repro-01 answered. No P-01 question open.

## Revision re-review — D-051 and Q-slownfr-01 (2026-12-06)

*Written by the conductor from the critic's report (the critic run had no Edit tool); scope, checks, findings and wording are the critic's, condensed; statuses and the post-fix check are the conductor's.*

**Scope.** Focused re-review of the 20-plan revision for D-051: Q-d051-01 "Skip real_api_" (Round 19), Q-slownfr-01 "Second rule nfr_loop" (Round 20) and the new task C001-T-138. Basis: `git diff HEAD -- .sdd`, the new task file, `.github/workflows/scheduled.yml` and `ci.yml`, `crates/oxigent-it/tests/resume.rs` and `real_api_smoke.rs`, `crates/oxigent-tools/tests/bash_run.rs` and `web_fetch_fetch.rs`.

**Checks run (critic).**
1. Lint 0/0/0; trace TR-06 459/459, TR-07 138/138, TR-08 1012/1012, acyclic.
2. Command consistency: differed in `handoff.md` and `75-rollout.md` (CR-83).
3. Substring matching: today the two skips remove exactly the three real-API tests and the one nfr loop; no `@slow` or smoke name contains either string; libtest applies `--skip` before `--list`: pass (rule gaps CR-84, CR-88).
4. Exact filter and `spawn_child` entry point after the rename (smoke name unchanged): pass.
5. Order and dependencies: hand-off item 120, C001-T-101 depends on C001-T-138: pass (CR-86, CR-87).
6. Todo tasks C001-T-090, T-093, T-096, T-097, T-107 to T-112 cite the right hand-off rule: pass.
7. Counts: 138 tasks (18 S, 56 M, 64 L), 193 person-days, critical path 41.5 days unchanged: pass.

**Post-fix check (conductor, after the planner and test-designer passes).** Slow-tests command everywhere: `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop` (CR-85 option 4 taken). `sdd lint 001 --phase 20-plan` 0/0/0; `sdd trace 001` TR-07 138/138, TR-08 1012/1012, acyclic; critical path 41.5 days. Left for later (done-task files, outside this revision): stale paths in the C001-TC-063 row, `T-063-webfetch-redirects-deadline-proxy.md` (lines 41, 56) and `T-069-resume.md` (lines 44, 72).

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 1 | 5 |

### CR-83 — The slow-tests command and the scope of C001-T-138 stated two ways
- **Severity:** minor · **Refs:** C001-T-138, C001-M-06, C001-T-090, C001-T-093
- **Evidence:** `handoff.md:324` and `75-rollout.md:116` lacked `--skip nfr_loop`; M-06 exit, gate row, strategy §6, work breakdown and index named D-051 only; `handoff.md:341` claimed the nfr steps pass `-- --ignored`, but `ci.yml:349`, `:356` do not.
- **Status:** resolved — full command in `handoff.md` and `75-rollout.md`; M-06 exit (`10-strategy.md` §3) and gate row cover the nfr_loop half; Round 20 named in strategy §6, work breakdown and index; `handoff.md` states what `ci.yml` does as built.

### CR-84 — The real-API name rule binds only the prefix
- **Severity:** minor · **Refs:** C001-T-138, C001-T-096, C001-T-097, C001-T-107, C001-TC-099, C001-TC-100
- **Evidence:** `handoff.md:321-329` has no converse; `--skip` matches anywhere in the path.
- **Status:** resolved — hand-off rule adds "no other test has `real_api_` anywhere in its name, module path included"; C001-T-138 Done-when and an `--include-ignored --list` check.

### CR-85 — C001-TS-0631 kept on Linux in the plan; no slow-tests run ever showed the @slow tests passing
- **Severity:** major · **Refs:** C001-T-138, C001-TC-064, C001-TS-0631, C001-REQ-0616, C001-DOD-006, C001-T-063, C001-TC-051
- **Evidence:** `60-test-plan.md:205`, `:392` and `scheduled.yml:37-38` say Linux; `10-spec/70-dod.md:54` (C001-DOD-006), `T-063…:60` and `web_fetch_fetch.rs:208-210` run it on three platforms; every slow-tests run since C001-T-105 failed and cargo stops at the first failing binary.
- **Status:** resolved — C001-TC-064, §5 and §7 at `OS3` (C001-DOD-006); C001-T-138 drops the Linux-only comment, first reads the per-leg results of run 47645197056 (a failure the skips do not remove becomes a defect naming the leg), names C001-TS-0506, 0508 and 0631 as expected to pass on three platforms; `--no-fail-fast` added everywhere.

### CR-86 — C001-T-138 renames a C001-T-069 test without depending on it
- **Severity:** minor · **Refs:** C001-T-138, C001-T-069, C001-TC-070, C001-TS-0906
- **Status:** resolved — C001-T-069 in depends_on, table row, graph edge and edge sentences; critical path unchanged.

### CR-87 — Order statements around C001-T-138 disagree with each other and the branch history
- **Severity:** minor · **Refs:** C001-T-138, C001-M-06, C001-RB-001
- **Evidence:** "before the C001-M-06 release steps" while steps 2 and 3 are in 0fcc8bc; rollout step 1 reads main; the weekly run on main stays red until #11 merges.
- **Status:** resolved — "after rollout steps 2 and 3 (0fcc8bc), before the step 1 check, the merge of #11 and the tag" in C001-T-138, work breakdown and hand-off; `75-rollout.md` M-06: step 1 reads the runs C001-T-138 dispatched on the milestone branch; weekly runs on main before the merge do not count.

### CR-88 — Test-case rows name files and ignore reasons that do not exist as built
- **Severity:** minor · **Refs:** C001-TC-051, C001-TC-064, C001-TC-070, C001-T-138
- **Status:** resolved — C001-TC-064 at `crates/oxigent-tools/tests/web_fetch_fetch.rs`, C001-TC-070 at `crates/oxigent-it/tests/resume.rs` (§4 and §12); ignore reason as built (`@slow: the scheduled job runs it`); C001-T-138 `--list` names the three `@slow` tests in and the three `real_api_` tests and the renamed loop out.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: TR-06 459/459 |
| plan | P2 | CR-84, CR-85, CR-88 |
| plan | P3 | CR-86; otherwise pass: acyclic, 41.5 days |
| plan | P4 | CR-85; TR-08 1012/1012 |
| plan | P5 | pass: C001-RISK-021; name-filter hazard handled by the two rules |
| plan | P6 | CR-83, CR-87; rollback C001-RB-001: pass |
| plan | P7 | pass: Q-d051-01 and Q-slownfr-01 non-material, logged |

### G3 readiness
CR-83 to CR-88 resolved. No P-01 question open.

**Reviewed set of the D-051 re-review (2026-12-06).** The frontmatter now holds the set of the CLI session additions, D-052, D-053 and D-054 re-review, so this set is reproduced here: [C001-T-138, C001-T-090, C001-T-093, C001-T-096, C001-T-097, C001-T-101, C001-T-107, C001-T-108, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-102, C001-T-105, C001-T-065, C001-T-069, C001-T-051, C001-T-063, C001-T-137, C001-TC-051, C001-TC-064, C001-TC-070, C001-TC-092, C001-TC-096, C001-TC-099, C001-TC-100, C001-TS-0506, C001-TS-0508, C001-TS-0631, C001-TS-0906, C001-TS-02001, C001-REQ-0503, C001-REQ-0504, C001-REQ-0616, C001-NFR-002, C001-NFR-008, C001-DOD-006, C001-DOD-014, C001-DOD-015, C001-DOD-023, C001-COMP-014, C001-RISK-021, C001-RB-001, C001-M-06, C001-M-07]

## Revision re-review — scenario sweep (2026-12-06)

*Written by the conductor from the critic's hand-back (the critic run had no Edit tool); scope, checks, findings and wording are the critic's, condensed; statuses and the post-fix check are the conductor's.*

**Scope.** Focused re-review of the 20-plan revision for the scenario sweep (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`: plan-owned rows and plan parts of spec-owned rows) and for the 20-plan follow-ups of spec G2 065fd8e. P-01's answers: 20-plan Rounds 17 (Q-oraclebudget-01, Q-oracleceiling-01) and 18 (Q-sweepcli-01, Q-d050-01); 10-spec Rounds 45 to 47. Basis: `git diff -- 20-plan` plus the new task files.

**Checks run (critic).**
1. `sdd lint 001 --phase 20-plan`: 0/0/0; `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 %, acyclic.
2. Every plan row of the sweep note traced to its fix; all applied except as CR-74 to CR-77, CR-79 and CR-80 said.
3. Budget (Round 17): both sides on the API key, estimate before each dispatch, one shared $80 ceiling and ledger, partial report on stop — in C001-T-096, T-097, T-107 to T-112, C001-RISK-015, the alpha.7 section of `75-rollout.md` and `handoff.md`: pass (estimate input: CR-81).
4. Brief pairs: C001-T-090/TC-092 (CR-75); T-109/T-110 normalisation and bundles (CR-77, CR-79); `coverage-doctests` (CR-80); TC-045 names C001-T-136: pass; TC-001 pinned toolchain (CR-76).
5. C001-T-136: code facts confirmed (`settings/env.rs:14-27`, `start.rs:1541-1599`, `settings/reload.rs`); closure C001-T-034 and C001-T-047 holds every part it needs; hand-off and records consistent; scope gap CR-78.
6. Critical path recomputed: 41.5 days (C001-T-088 → T-096 (L) → T-097 → T-109 → T-111 → T-112 → T-099 → T-101).

**Post-fix check (conductor, after the planner and test-designer passes).** `sdd lint 001 --phase 20-plan` 0/0/0; `sdd trace 001` TR-07 137/137, TR-08 1012/1012, acyclic. C001-T-137 (M, C001-M-06; depends on C001-T-085, T-086, T-087, T-106; C001-T-101 depends on it; hand-off item 119) has 3 days of slack; critical path stays 41.5 days. The C001-TS-01096 compile-fail case (C001-TC-012 facade row) follows the same `msrv`-only gate as CR-76.

### Summary
| blocker | major | minor |
|---|---|---|
| 1 | 4 | 4 |

### CR-74 — No task built the CLI harness rules or brought the done CLI tests to the scenarios revised at G2
- **Severity:** blocker
- **Refs:** C001-T-085, C001-T-086, C001-T-087, C001-T-106, C001-TC-079, C001-TC-087, C001-TC-088, C001-TC-089, C001-TS-1253, C001-M-06
- **Evidence:** item 79 and §2 of `60-test-plan.md` gave the rules to four tasks, only C001-T-086 changed; C001-T-085 and C001-T-087 are done; `cli_args.rs:394` still runs the `plan` row; `mock_api/mod.rs:419` answers HTTP 500 on an exhausted script; `cli/harness.rs:92` home not canonical.
- **Suggested fix:** P-01 (Q-sweepcli-01): a new C001-M-06 task, or reopen C001-T-085 and C001-T-087.
- **Status:** resolved — P-01 "One new M-06 task" (Round 18); planner added C001-T-137 (harness rules in `crates/oxigent-it/src/cli/`, the 14 revised scenarios' tests), sweep notes in C001-T-086 and C001-T-106, hand-off corrected; test designer updated §2, item 79, the TC-079 and TC-087 to TC-089 rows and the M-06 exit.

### CR-75 — C001-T-090 and C001-TC-092 prescribed opposite Windows tree-exit checks; the handle wait needs `unsafe`
- **Severity:** major
- **Refs:** C001-T-090, C001-TC-092, C001-NFR-002, C001-DOD-015, C001-RISK-020
- **Evidence:** `T-090…:36-39` (`tasklist`, no `unsafe`) against `60-test-plan.md:253` and `:330` (`OpenProcess`, `WaitForMultipleObjects`); `Cargo.toml:91` `unsafe_code = "forbid"`.
- **Suggested fix:** TC-092 and §6 use the `tasklist` check; one decision rule near 1 000 ms; smoke run without threshold.
- **Status:** resolved — both files now state the `tasklist` check and the pass / repeat-once / fail rule; the debug smoke run has no threshold; C001-T-090 also takes the Windows PIDs of the Git Bash children from `/proc/<pid>/winpid` (critic note 3).

### CR-76 — The pinned compile-fail step ran "in each `test` leg", while C001-TC-001 pins it to Linux
- **Severity:** major
- **Refs:** C001-T-095, C001-TC-001, C001-TS-01043, C001-NFR-010, C001-DOD-025
- **Evidence:** `T-095…:46-48`, `:72`, `:102`; `60-test-plan.md:124`; `downstream_compat.rs:21`; `ci.yml:72`, `:191-200`; `75-rollout.md:149-152`.
- **Suggested fix:** run it in the `msrv` job; regenerate `.stderr` on the preparation day.
- **Status:** resolved — C001-T-095 and TC-001 run the comparison only in the `msrv` job (gate `OXIGENT_PINNED_TOOLCHAIN=1`), also for the C001-TS-01096 facade case; `75-rollout.md` regenerates the `.stderr` files of both `tests/ui/` folders on preparation day.

### CR-77 — `.gitattributes` made every file under `eval/` text, including the git bundles
- **Severity:** major
- **Refs:** C001-T-096, C001-T-097, C001-T-109, C001-T-110, C001-DOD-031
- **Evidence:** `T-096…:68`, `:86` against `60-test-plan.md:688-691`, `T-109…:44`, `T-110…:37-38`.
- **Suggested fix:** `eval/**/*.bundle binary` and `binary` for other non-text fixtures; self-tests clone each bundle from a fresh checkout.
- **Status:** resolved — applied in C001-T-096, C001-T-109 and C001-T-110.

### CR-78 — C001-T-136 left the settings-layer `env` merge letter for letter
- **Severity:** major
- **Refs:** C001-T-136, C001-REQ-0815, C001-REQ-0836, C001-IF-014, C001-T-034
- **Evidence:** `T-136…:45-46`, `:85`; `crates/oxigent-core/src/settings/merge.rs:147-148`, `:59`; `settings/env.rs:23-27`; `messages-api-usage.md:35-36`.
- **Suggested fix:** add `merge.rs` with a unit test; cite Q-mixedcaseproxy-01; `Http_Proxy` row.
- **Status:** resolved — `merge.rs` in the C001-T-136 Targets with a unit test, Q-mixedcaseproxy-01 cited, `Http_Proxy` row added; alpha.6 CHANGELOG note updated.

### CR-79 — C001-T-109 and C001-T-110 kept a looser check rule than §9
- **Severity:** minor
- **Refs:** C001-T-109, C001-T-110, C001-T-097, C001-TC-100
- **Evidence:** `60-test-plan.md:685-689` against `T-109…:34`, `:54`, `T-110…:37`, `:57`, `T-097…:49-50`.
- **Suggested fix:** at least 3 solved variants and 1 wrong answer, proof kept; ev08 and ev19 as git bundles.
- **Status:** resolved — applied in C001-T-097, C001-T-109 and C001-T-110.

### CR-80 — The `coverage-doctests` Target and two C001-T-095 records lagged §7
- **Severity:** minor
- **Refs:** C001-T-095, C001-TC-098, C001-NFR-012, C001-DOD-027, C001-NFR-014
- **Evidence:** `T-095…:65`, `:44`; `60-test-plan.md:356`, `:259`; `ci.yml:249`.
- **Suggested fix:** coverage features and `llvm-tools-preview` on the pinned nightly; `docs/dependencies.md` Target; TC-098 Executor adds `coverage-doctests`.
- **Status:** resolved — planner and test designer applied all three.

### CR-81 — The pre-dispatch estimate rested on a token field neither format held
- **Severity:** minor
- **Refs:** C001-T-096, C001-T-097, C001-T-111, C001-RISK-015
- **Evidence:** `T-096…:32-33`, `:44-54`; `T-097…:38-55`; `T-111…:51`.
- **Suggested fix:** an expected-tokens field in both formats, seeded with a default and replaced by the first run's measured counts; in the T-096 Done-when.
- **Status:** resolved — field added to both formats (default 100 000 input and 8 000 output tokens per side, replaced by the first run's counts) and to the C001-T-096 Done-when.

### CR-82 — Records lagged the revision
- **Severity:** minor
- **Refs:** C001-T-093, C001-T-095, C001-TC-003, C001-TC-096, C001-T-136
- **Evidence:** `60-test-plan.md:62`, `:126`; `T-093…:35-36`; `T-095…:30-32`; `00-index.md:22`, `:30`.
- **Suggested fix:** `kill-child` as the re-run test binary; TC-003 helper list aligned; index ranges.
- **Status:** resolved — §2 `kill-child` and the TC-003 list updated; `00-index.md` names C001-T-001 to C001-T-137 and Rounds 1–18.

### Notes, not counted
1. The Gate log row of this revision reads "Q-oracleceiling-01 (0 total)": the shell expanded `$80` in the reason. P-01's answer is "$80 total" (Round 17). The row is CLI-owned; reported to P-01.
2. ev13 design rule (values not findable by a search pattern): added to C001-T-110.
3. Windows PIDs of Git Bash children: added to C001-T-090 (CR-75).
4. `SHELL` wording of C001-T-094 and TC-097 aligned ("`SHELL` removed").

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: TR-06 459/459; C001-T-136 implements C001-REQ-0815 and C001-REQ-0836 |
| plan | P2 | CR-74, CR-75, CR-76, CR-78, CR-80, CR-81 |
| plan | P3 | pass: acyclic; 41.5 days |
| plan | P4 | CR-74, CR-79; TR-08 1012/1012 |
| plan | P5 | pass: C001-RISK-015 ($80), C001-RISK-021, C001-RISK-024 |
| plan | P6 | CR-76; otherwise pass |
| plan | P7 | CR-75 |

### G3 readiness
CR-74 to CR-82 resolved; D-050 applied (Q-d050-01). No P-01 question open.

**Reviewed set of the scenario-sweep re-review (2026-12-06).** The frontmatter now holds the set of the D-051 re-review, so this set is reproduced here: [C001-T-086, C001-T-089, C001-T-090, C001-T-091, C001-T-092, C001-T-093, C001-T-094, C001-T-095, C001-T-096, C001-T-097, C001-T-098, C001-T-099, C001-T-101, C001-T-107, C001-T-108, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-136, C001-T-137, C001-T-085, C001-T-087, C001-T-106, C001-T-034, C001-T-047, C001-T-053, C001-TC-001, C001-TC-003, C001-TC-045, C001-TC-079, C001-TC-084, C001-TC-085, C001-TC-087, C001-TC-088, C001-TC-089, C001-TC-091, C001-TC-092, C001-TC-093, C001-TC-094, C001-TC-095, C001-TC-096, C001-TC-097, C001-TC-098, C001-TC-099, C001-TC-100, C001-TC-101, C001-TS-1246, C001-TS-1253, C001-TS-1302, C001-TS-1328, C001-TS-01042, C001-TS-01043, C001-TS-01055, C001-TS-01090, C001-TS-01096, C001-TS-0534, C001-TS-03046, C001-TS-04506, C001-REQ-0815, C001-REQ-0836, C001-IF-014, C001-NFR-001, C001-NFR-002, C001-NFR-003, C001-NFR-006, C001-NFR-009, C001-NFR-010, C001-NFR-012, C001-NFR-016, C001-DOD-001, C001-DOD-025, C001-DOD-027, C001-DOD-031, C001-DOD-034, C001-DOD-035, C001-RISK-002, C001-RISK-015, C001-RISK-021, C001-RISK-024, C001-M-06, C001-M-07]

## Revision re-review — D-046 to D-048 (2026-12-06)

### Scope and checks

**Scope.** Focused re-review of the plan revision for D-046 (sweep findings CR-59 to CR-67) with D-047 and D-048. Answers final: 20-plan Rounds 13–15, 10-spec Round 43. Basis: `git diff fcefbc1 -- 20-plan`. Tasks: C001-T-079, T-084, T-085, T-086, T-106 (frontmatter and body); T-087, T-088, T-092 (body). `60-test-plan.md`: §4.6/§4.7 rows with Needs, §8 Needs rule and check paragraph, the C001-T-084 row, edges paragraph, C001-M-06 exit, §11 item 78. Also `40-work-breakdown.md`, `10-strategy.md`, `handoff.md`, `00-index.md`, questions log.

**Checks run.**
1. `sdd lint 001 --phase 20-plan --json`: 0/0/0. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 %, acyclic, 4 open items.
2. Closure re-check of each changed task: C001-T-084 14 entries as found by the sweep; C001-T-085 with the approval rows of C001-TS-1314 needs the conversation and answer bypass (C001-T-084 step 3, CR-68), its prompt and the update save (C001-T-046); C001-T-106 with C001-TS-1310, 1324 and the 1294 re-run has every part in its closure (queue hook: CR-68); C001-T-086 now with C001-T-087 gets the warning sink, the trust row and revised C001-TS-0823 have their parts; C001-T-088 gets 130 from its own step 1 (approval route CR-71, spec CR-116); C001-T-079 `implements` adds C001-REQ-1230 (record correction); C001-T-092 CLI variant feasible under C001-ADR-009 point 6 (`ADR-009-webfetch-networking.md:118-122`).
3. Needs rule applied to every §4.6 entry: all pass as recorded. C001-T-085 complete; C001-T-086 misses C001-REQ-1218 for three scenarios; C001-T-106 misses C001-REQ-1202 for two (CR-71). Earlier-milestone exclusion: CR-69.
4. Order and schedule: hand-off items 112–117 respect every `depends_on` (`handoff.md:443-448`); edge in `40-work-breakdown.md:420` and `:634`; 26 critical-path items re-added: 40.5 days; C001-T-086 ends day 37, its only dependant C001-T-101 starts day 40; C001-T-088 still ends day 32.
5. Exit wording: "D-043 to D-048 closed" in `10-strategy.md:102` and `handoff.md:325`; gaps CR-73.
6. Code (read-only data): `crates/oxigent-cli/src/input.rs`, `conversation.rs` items, `terminal/mod.rs:95-119`, `git grep` for discard callers. No cargo command.

### Status of the earlier findings
- **CR-59:** resolved at the 2026-12-06 re-review — C001-TS-1310 in C001-T-106 (`verified_by`, note `T-106…:35`, Targets `:48`, step 7 `:64`), gone from C001-T-084 (`T-084…:12`); C001-TC-086 "extended by C001-T-106" (`60-test-plan.md:222`); §8 C001-T-084 row (`:509`). Parts from C001-T-084 subject to CR-68.
- **CR-60:** resolved at the 2026-12-06 re-review — approval rows in C001-T-085 (`T-085…:35`, `:47`, `:62`, `:72`), trust row in C001-T-086 (`T-086…:34`, step 8, Done when), each with a "rows only" note; rule 4 in the C001-M-06 exit (`60-test-plan.md:585`). Answer bypass subject to CR-68.
- **CR-61:** resolved at the 2026-12-06 re-review — C001-TS-1324 in C001-T-106, notice from the C001-T-085 step 1 preamble (`T-106…:35`). Queue hook subject to CR-68.
- **CR-62:** resolved at the 2026-12-06 re-review — edge C001-T-086 → C001-T-087 in frontmatter (`T-086…:9`), Preconditions (`:53`), note (`:32`), §8 edges (`60-test-plan.md:537-541`), `40-work-breakdown.md:420`, `:634`, `:794-800`, hand-off (C001-T-087 at 115, C001-T-086 at 116). Acyclic, off the critical path.
- **CR-63:** resolved at the 2026-12-06 re-review — C001-TS-1289 expects 130 (D-047), recorded in C001-T-088 (`:31`, step 1 `:53`), C001-TC-090 (`60-test-plan.md:226`), §8 (`:543-544`), `40-work-breakdown.md:798-799`. No edge. Table overlap: spec CR-115.
- **CR-64:** resolved at the 2026-12-06 re-review — C001-T-085 step 1 builds the preamble with the ERR-CLI-009 notice (`T-085…:34`, `:45`, `:57`), `implements` adds C001-REQ-1244; C001-T-086 step 1 reuses it (`T-086…:58`); C001-T-106 step 6 unchanged (`T-106…:63`); C001-TC-085 data aligned (`60-test-plan.md:221`). The D-046 summary in `change.md:61` still names C001-T-106 (CLI-owned; corrected in the closing resolution). Hook: CR-68.
- **CR-65:** resolved at the 2026-12-06 re-review — C001-TS-0823 revised (D-048); C001-T-086 (`:31`, Targets) and C001-TC-088 data (`60-test-plan.md:224`) aligned. Spec minors CR-113, CR-114.
- **CR-66:** resolved at the 2026-12-06 re-review — Q-connectorrecords-02 applied in C001-T-085 (`:36`, Targets, Done when), C001-T-086 ("No connection" note, Targets, Done when), C001-T-092 (`:31`, step 2), data of C001-TC-087, 088, 094. Feasible under C001-ADR-009 point 6.
- **CR-67:** resolved at the 2026-12-06 re-review — C001-TS-1294 in C001-T-106 for the re-run step (`:36`, `:48`, `:64`, Done when); the C001-M-06 exit counts it after the re-run. Control-run disagreement: CR-72.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 4 |

| Finding | Severity | Owner |
|---|---|---|
| CR-68 | major | planner (P-01: Q-t084step3-01) |
| CR-69 | major | test designer; planner |
| CR-70 | minor | test designer |
| CR-71 | minor | test designer (after spec CR-116) |
| CR-72 | minor | planner |
| CR-73 | minor | planner |

### CR-68 — C001-T-084 is to be reported done "as built", but b87b7a5 has neither the queue hook nor the prompt-answer bypass that its step 3 promises and later tasks take from it
- **Severity:** major
- **Refs:** C001-T-084, C001-T-085, C001-T-086, C001-T-106, C001-REQ-1245, C001-REQ-1244, C001-TS-1314, C001-TS-1310, C001-TS-1324
- **Evidence:** "This task provides the parts they exercise: the queue and re-queue (step 2), the prompt-answer bypass and the queue hook of the prompt preamble (step 3)." — `T-084-cli-line-conversation.md:34`; step 3 `:60`; "reported done as built after the G3 approval of the D-046 revision" — `:36`, `handoff.md:286-288`. C001-T-085 "discard the queued lines through the queue hook of C001-T-084" — `T-085…:57`; "the answer bypass of C001-T-084 step 3" — `:35`; C001-T-106 via the preamble — `T-106…:35`. Code: the reader's only method is `async fn next(&mut self) -> Input;` — `crates/oxigent-cli/src/input.rs:26-30`; type-ahead lines in `lines: mpsc::UnboundedReceiver<Input>` (`:34`), filled by a background thread on Linux and macOS (`:4-6`); the C001-T-083 discard takes `queue: &mut VecDeque<String>` and is `#[allow(dead_code, …)]` — `crates/oxigent-cli/src/terminal/mod.rs:110-114`, no caller outside tests. C001-T-085 Targets do not modify `input.rs` or `conversation.rs` — `T-085…:44-48`.
- **Why it matters:** on Linux and macOS a prompt's answer would land in the type-ahead queue and be sent as a message (C001-REQ-1245); the preamble cannot move the channel's lines into the discard; no open task's Targets name the work; the 14 entries of C001-T-084 do not exercise it.
- **Suggested fix (planner):** (a) keep C001-T-084 open until step 3 is built in `input.rs` and `conversation.rs` with module-level tests (queued lines discarded with their count through C001-T-083; an answer read that bypasses the queue on both platforms); or (b) move step 3 to C001-T-085. Update `handoff.md:286-288` and §11 item 78.
- **Status:** resolved at the 2026-12-06 revision — option (a) per P-01 Q-t084step3-01: `T-084-cli-line-conversation.md:36` records step 3 as remaining, Targets `:51-54` (queue hook and answer read in `input.rs`, handle in `conversation.rs`, `queue_hook_` and `answer_bypass_` module tests), step 3 `:65`, Verification `:78-79`; `handoff.md:289-296` keeps C001-T-084 open until step 3 is done; estimate L unchanged, critical path 40.5 days. Verified by the conductor.

### CR-69 — The Needs rule checks whole requirements, so after item 78 it no longer catches the fault class it was made for; read literally, its earlier-milestone exclusion drops C001-REQ-1244 and C001-REQ-1235
- **Severity:** major
- **Refs:** C001-M-06, C001-T-084, C001-T-086, C001-T-087, C001-T-079, C001-T-003, C001-REQ-1232, C001-REQ-1230, C001-REQ-1244, C001-REQ-1235, C001-TS-1247
- **Evidence:** Rule: "A requirement that a task of an earlier milestone implements is not listed, because the milestone entry puts that task in every closure (rule 2)" and "for each requirement in a scenario's own requirement plus its Needs, the home task or a task in the home's `depends_on` closure lists it in `implements`." — `60-test-plan.md:442-446`. Multi-task requirements: C001-REQ-1232 (C001-T-084 `:10`, "ERR-CLI-006 report part only" `:35`; C001-T-087 `:10`); C001-REQ-1230 (C001-T-079, C001-T-087); C001-REQ-1244 (C001-T-003, T-083, T-085, T-106); C001-REQ-1235 (C001-T-003, T-078). Entries listing them anyway: `60-test-plan.md:221`, `:215`, `:225`.
- **Why it matters:** without the edge C001-T-086 → C001-T-087, C001-TS-1247 would pass the rule through C001-T-084's listing of C001-REQ-1232 although the warning sink is C001-T-087's part — CR-62 would not have been found; likewise a step needing the ERR-CLI-009 notice would pass through C001-T-083. Read literally, C001-T-003 (C001-M-01) drops C001-REQ-1244 and C001-REQ-1235 from every entry. The exclusion is sound only when every implementing task is in an earlier milestone (`60-test-plan.md:580-586`).
- **Suggested fix (test designer, planner):** (1) exclude only requirements whose implementing tasks are all in earlier milestones; (2) when more than one task lists a requirement, the entry names the part and its building task, and the check looks for that task, e.g. "C001-REQ-1232, warning sink, C001-T-087"; "C001-REQ-1232, ERR-CLI-006 report, C001-T-084"; "C001-REQ-1244, notice, C001-T-085"; "C001-REQ-1230, status 0, C001-T-079". Rewrite the entries naming C001-REQ-1230, 1232, 1235, 1244.
- **Status:** resolved at the 2026-12-06 revision — `60-test-plan.md` §8 Needs rule rewritten in part-level form with the exclusion limited to requirements whose implementing tasks are all in earlier milestones and a parts table (`:442-474`); check paragraph in the past tense (`:476-483`); part-level re-check passes (`:485`); entries completed (C001-REQ-1218 `:224`, C001-REQ-1202 `:221`, C001-TC-090 route with C001-REQ-1222/1223 `:226`); item 78 updated. Verified by the conductor.

### CR-70 — `60-test-plan.md` still reports two Needs failures and an old entry count after the planner applied item 78, and item 78 leaves out two task-file changes
- **Severity:** minor
- **Refs:** C001-TS-1233, C001-TS-1330, C001-T-084, C001-T-085, C001-T-087, C001-T-088, C001-TC-085, C001-TC-086
- **Evidence:** "every Needs entry passes except two. (a) … (b) …" — `60-test-plan.md:451-457`; entries "fails the Needs rule, §8" — `:222`, `:221`; task files now list both (`T-084…:10`, `T-079…:10`); "so C001-T-085 stays at 16 entries" — `:509` vs "L at 17 entries after D-046" — `T-085…:37`; item 78 omits C001-T-085 `implements` + C001-REQ-1244 (`:1776-1779`) and the C001-T-087 warning-sink note (`:1788-1789`).
- **Why it matters:** §8 and two rows show closed faults as open.
- **Suggested fix (test designer):** past tense with the fix named; drop "fails the Needs rule" (or part-level wording of CR-69); `:509` "stays at 16 whole scenarios"; add the two changes to item 78.
- **Status:** resolved at the 2026-12-06 revision — `60-test-plan.md` §8 Needs rule rewritten in part-level form with the exclusion limited to requirements whose implementing tasks are all in earlier milestones and a parts table (`:442-474`); check paragraph in the past tense (`:476-483`); part-level re-check passes (`:485`); entries completed (C001-REQ-1218 `:224`, C001-REQ-1202 `:221`, C001-TC-090 route with C001-REQ-1222/1223 `:226`); item 78 updated. Verified by the conductor.

### CR-71 — Some Needs entries leave out requirements their steps use, and the C001-TC-090 entry names no approval route for the sleeper call
- **Severity:** minor
- **Refs:** C001-TC-088, C001-TC-085, C001-TC-090, C001-TS-1244, C001-TS-1246, C001-TS-1299, C001-TS-1327, C001-TS-1333, C001-TS-1289, C001-TS-1280, C001-TS-1291, C001-T-088
- **Evidence:** C001-TC-088 gives "C001-REQ-1218 (C001-TS-1248, C001-TS-0823)" (`60-test-plan.md:224`) but C001-TS-1244 (`acceptance.md:652`), C001-TS-1299 (`:661`, `:664`) and C001-TS-1246 (`:677`, `:679`) use the trust question. C001-TC-085 C001-T-106 extension gives "C001-REQ-1202 (C001-TS-1326)" (`:221`) but C001-TS-1327 and C001-TS-1333 start from a written result text (`:878`, `:994`). C001-TC-090 entry (`:226`) and the `cli_signals.rs` target of C001-T-088 (`T-088…:43`) name no approval route (spec CR-116).
- **Why it matters:** the first two gaps do not change the outcome; for C001-TC-090, answering "y" needs C001-REQ-1215 (C001-T-085, outside the closure), while an allow rule or the bypass mode needs C001-REQ-1224 or 1222 (C001-T-078, inside).
- **Suggested fix (test designer):** add the missing entries; for C001-TC-090 add the route spec CR-116 fixes; the planner names it in the C001-T-088 target.
- **Status:** resolved at the 2026-12-06 revision — `60-test-plan.md` §8 Needs rule rewritten in part-level form with the exclusion limited to requirements whose implementing tasks are all in earlier milestones and a parts table (`:442-474`); check paragraph in the past tense (`:476-483`); part-level re-check passes (`:485`); entries completed (C001-REQ-1218 `:224`, C001-REQ-1202 `:221`, C001-TC-090 route with C001-REQ-1222/1223 `:226`); item 78 updated. Verified by the conductor.

### CR-72 — The C001-TC-086 data asks for a control run of the C001-TS-1294 re-run that C001-T-106 does not plan
- **Severity:** minor
- **Refs:** C001-TS-1294, C001-T-106, C001-TC-086, C001-REQ-1243
- **Evidence:** "re-run in C001-T-106 with the allow rule removed from the run as a control that shows the prompt" — `60-test-plan.md:222`; C001-T-106 "re-run with the approval prompt in place, unchanged" — `T-106…:48`; step `:64`.
- **Why it matters:** without the control, a re-run whose prompt detection never matches passes as before; test plan and task disagree.
- **Suggested fix (planner):** add the control run to C001-T-106 Targets and step 7, or remove it from the C001-TC-086 data.
- **Status:** resolved at the 2026-12-06 revision — `T-106…:36`, `:48`, `:64`, `:76`: the C001-TS-1294 re-run with "Bash(sleep *)" (no prompt) and without it (the prompt appears); also in the hand-off rule "Placement sweep". Verified by the conductor from the planner's hand-back.

### CR-73 — The C001-M-06 exit in `10-strategy.md` §3 leaves out the C001-TC-086 extensions, and no rule says when D-047 and D-048 close
- **Severity:** minor
- **Refs:** C001-M-06, C001-TC-086, C001-T-085, C001-T-086, C001-T-106, C001-TS-1289, C001-TS-0823
- **Evidence:** §3 row names the extensions of C001-TC-079 to 085 but not C001-TC-086, ends "D-043 to D-048 closed", lists "C001-T-086, C001-T-087" in that order — `10-strategy.md:102`; other exits include C001-TC-086 (`60-test-plan.md:585`, `handoff.md:325`); "`10-strategy.md` §3 and the hand-off gates name the same set" — `60-test-plan.md:365`; closing rules exist for D-045 (`handoff.md:266-268`) and D-046 (`:286-288`), not D-047/D-048 (`:279-280`).
- **Why it matters:** the §3 exit no longer matches as §8 promises; no stated condition to close D-047 and D-048.
- **Suggested fix (planner):** add "C001-TC-086 extended by C001-T-085, C001-T-086 and C001-T-106 (rule "Placement sweep")" to §3, list C001-T-087 before C001-T-086; in "Placement sweep" add "The conductor closes D-047 when C001-TS-1289 passes in C001-T-088, and D-048 when C001-TS-0823 passes in C001-T-086."
- **Status:** resolved at the 2026-12-06 revision — `10-strategy.md:102` adds the C001-TC-086 extensions and orders C001-T-087 before C001-T-086; `handoff.md:294-296` states the closing rules for D-046, D-047 and D-048. Note 4 also applied (`T-086…:24`, `:59-60`, `Trust this folder? [y/N]:` with two outcomes). Verified by the conductor.

### Notes, not counted
1. The critical path does not count milestone-entry edges; with them the earliest C001-M-07 start would be day 37 instead of day 32. The plan defines the path as a dependency view (`40-work-breakdown.md:684-687`), so 40.5 days holds in that model.
2. Arrow direction: `60-test-plan.md:538` writes "C001-T-086 → C001-T-087" (dependent first), `10-strategy.md:517` and `40-work-breakdown.md:794` the reverse; each file is consistent and `40-work-breakdown.md:795` states the direction.
3. C001-TS-1278 pipes "y\ny\n"; C001-REQ-1237 (C001-T-080, done) handles it but no Then step observes it, so leaving it out of Needs is defensible.
4. C001-T-086 step 2 says "offer trust, trust and remember, do not trust", while C001-IF-004 has `Trust this folder? [y/N]:` with two outcomes (`oxigent-cli.md:178-181`; C001-REQ-1219); pre-existing text, the planner should align it.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 | pass: TR-06 459/459 |
| plan | P2 Targets, verification, done-checks | CR-68, CR-72 |
| plan | P3 | pass: acyclic; hand-off valid; 40.5 days |
| plan | P4 | CR-69, CR-70, CR-71; TR-08 1012/1012 |
| plan | P5, P6 | n/a: unchanged |
| plan | P7 | pass: Q-connectorrecords-02 fits C001-ADR-009 point 6 |

### G3 readiness
- **Blockers:** none; CR-59 to CR-67 resolved.
- **Majors:** CR-68 before C001-T-084 is reported done (P-01 Q-t084step3-01: finish in C001-T-084); CR-69 before C001-T-085 starts.
- **Minors:** CR-70 to CR-73 (P-01 Q-minorfixes-01: fix now).

**Reviewed set of the D-046 to D-048 re-review (2026-12-06).** The frontmatter now holds the set of the scenario-sweep re-review, so this set is reproduced here: [C001-T-079, C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-T-088, C001-T-092, C001-T-106, C001-T-003, C001-T-083, C001-TC-079, C001-TC-080, C001-TC-081, C001-TC-083, C001-TC-084, C001-TC-085, C001-TC-086, C001-TC-087, C001-TC-088, C001-TC-089, C001-TC-090, C001-TC-094, C001-TS-1310, C001-TS-1314, C001-TS-1324, C001-TS-1294, C001-TS-1289, C001-TS-0823, C001-TS-1236, C001-TS-1249, C001-TS-1247, C001-TS-1300, C001-TS-1319, C001-TS-1233, C001-TS-1330, C001-TS-1280, C001-TS-1291, C001-REQ-1230, C001-REQ-1232, C001-REQ-1235, C001-REQ-1244, C001-REQ-1245, C001-NFR-006, C001-M-06]

## Revision re-review — D-046 placement sweep (2026-12-05)

### Scope and checks

**Scope.** Placement sweep ordered by P-01 (Q-d046sweep-01, 20-plan `questions-log.md:357-365`) over the 24 open tasks: C001-T-084 (blocked), C001-T-085 to C001-T-088, C001-T-106, C001-T-089 to C001-T-099, C001-T-101, C001-T-107 to C001-T-112. For each task, every `verified_by` entry and every extension or Windows unit check that `60-test-plan.md` gives it was read step by step and row by row; for each part a step needs, the building task was named and checked against the task's `depends_on` closure. Done tasks were read only as part providers. Placement only; Q-errreport084-01 taken as final.

**Closures used (frontmatter).** C001-T-084 → T-028, T-079 (T-029, 036, 066, 072, 077, 078), T-081 (T-008), T-083 (T-003, 077, 082, 100). C001-T-085 → T-084, T-045, T-046, T-133 to T-135. C001-T-106 → T-085. C001-T-086 → T-085, T-035. C001-T-087 → T-085, T-069, T-073, T-079, T-081, T-082. C001-T-088 → T-084, T-030, T-049, T-081. None of T-086, T-087, T-088, T-106 has another of them in its closure. C001-M-07 tasks have every C001-M-06 task through the milestone entry (`60-test-plan.md:422-423`).

**Checks run.** `sdd lint 001 --phase 20-plan --json`: 0/0/0. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (1012/1012 TS), graph acyclic, 4 open items. `git status`: no task file or `60-test-plan.md` changed since fcefbc1. Read in full: the six open C001-M-06 task files and C001-T-083; CAP-12 `acceptance.md` and `requirements.md`; `oxigent-cli.md:100-319`; CAP-08 `acceptance.md:370-382`. Read in part: Intent of T-079, 081, 082, 091, 092; frontmatter of all C001-M-07 tasks; `60-test-plan.md:1-40, 211-303, 361-555`; `change.md:16-61`; `40-work-breakdown.md:682-791`; `handoff.md:40-47, 410-439`. Not done: no cargo command; test code of b87b7a5 not read.

### Status of the earlier findings

| Finding | Status |
|---|---|
| CR-1 to CR-58 | unchanged; outside this sweep (as recorded in the D-045 section) |

### Summary

| blocker | major | minor |
|---|---|---|
| 6 | 2 | 1 |

| Finding | Severity | Task | Owner |
|---|---|---|---|
| CR-59 | blocker | C001-T-084 (C001-TS-1310) | planner; test designer |
| CR-60 | blocker | C001-T-084 (C001-TS-1314, three rows) | planner; test designer |
| CR-61 | blocker | C001-T-084 (C001-TS-1324) | planner; test designer |
| CR-62 | blocker | C001-T-086 (C001-TS-1247, 1249, 1300; 1319) | planner; test designer |
| CR-63 | blocker | C001-T-088 (C001-TS-1289) | P-01 (Q-ts1289exit-01); spec author or planner |
| CR-64 | major | C001-T-086, C001-T-106 (ERR-CLI-009 notice) | planner |
| CR-65 | blocker | C001-T-086 (C001-TS-0823) | P-01 (Q-ts0823cli-01); spec author |
| CR-66 | major | C001-T-085 (C001-TS-1236), C001-T-086 (C001-TS-1249); C001-T-092 CLI variant | planner; test designer; conductor |
| CR-67 | minor | C001-T-084 (C001-TS-1294) | planner; test designer |

### Sweep table

| Task | Scenarios and checks | Findings |
|---|---|---|
| C001-T-084 | 17 entries: C001-TS-1226 to 1233 (rows of 1229, 1231), 1294, 1295, 1310, 1314 (3 rows), 1324, 1329, 1205, 1208, 1216; input-prompt part of check (5) | CR-59, CR-60, CR-61 (D-046); CR-67 |
| C001-T-085 | 16: C001-TS-1234 to 1240, 1276 to 1279, 1296, 1316, 1317 (4 rows), 1318, 1224 | CR-66 (C001-TS-1236) |
| C001-T-086 | 17: C001-TS-1241 (5 rows), 1242, 1243, 1244, 1246 to 1249, 1297, 1298, 1299 (3 rows), 1300, 1319, 1303, 1313, 1328, 0823; trust-prompt part of check (5), both forms; folder-path escaping input | CR-62, CR-64, CR-65, CR-66 (C001-TS-1249) |
| C001-T-087 | 28: C001-TS-1265 to 1275, 1308, 1325, 1320, 1321, 1334, 1253, 1257, 1335, 1252, 1258, 1260, 1263, 1292, 1211, warning step of 1306, stderr steps of 1215 and 1223, `<F>` step of 1215; `<F>` and exit-3 parts of check (5); two escaping inputs | none |
| C001-T-088 | 6: C001-TS-1280 (3 rows), 1281, 1289, 1290, 1291, 1330 (3 rows); interrupted JSON-lines run of C001-NFR-011; 130 and 143 parts of check (5) | CR-63 |
| C001-T-106 | 8: C001-TS-1301 (9 rows), 1302, 1304, 1311, 1312, 1326 (5 rows), 1327, 1333; approval-prompt part of check (5); 11 escaping inputs | none (receives C001-TS-1310 and C001-TS-1324; see CR-64) |
| C001-T-089 | C001-TS-1001, 03032 (C001-TC-091) | none |
| C001-T-090 | C001-TS-01071, 01077, 0534, 1280, 1289 (C001-TC-092) | none (C001-T-087 through the milestone entry) |
| C001-T-091 | C001-TS-02001, 02003, 02014 (C001-TC-093) | none |
| C001-T-092 | C001-TS-0603, 0661, 0664 (C001-TC-094); CLI variant of the C001-NFR-006 method | none counted; CLI variant under CR-66 |
| C001-T-093 | C001-TS-0837, 0911, 0922 | none |
| C001-T-094 | C001-TS-01090, 1130 | none |
| C001-T-095 | C001-TS-01042, 01043, 01055 | none |
| C001-T-096 | C001-TS-01015; C001-TC-099 | none |
| C001-T-097 | C001-TC-100 | none |
| C001-T-098 | C001-TS-01097, 0908, 0423, 0742 (C001-TC-101) | none |
| C001-T-099 | 8 cross-listed scenarios; their C001-M-07 runners (T-095, T-112) in `depends_on`, earlier runners through the milestone entry | none |
| C001-T-101 | C001-TS-01003 | none |
| C001-T-107, C001-T-108 | 8 `@oracle` scenarios each (C001-TC-099) | none |
| C001-T-109 to C001-T-112 | C001-TS-1103, 1009; C001-TC-100 | none |

**Reverse check (pass).** Every CAP-12 scenario C001-TS-1201 to 1335 is listed by a task (`TS-1245` and `TS-1315` are not defined), as is every scenario of C001-TC-091 to C001-TC-101. Only the three D-046 scenarios are listed by a task that lacks their parts among those whose home is open.

### CR-59 — C001-TS-1310 (C001-T-084) needs the approval prompt of C001-T-085 (D-046)
- **Severity:** blocker
- **Refs:** C001-T-084, C001-TS-1310, C001-REQ-1243, C001-REQ-1214, C001-REQ-1217, C001-T-085, C001-T-106, C001-TC-086
- **Evidence:** "whose first turn "Q1" runs a Bash call "touch x" that needs approval…" and "When the user answers "n" at the approval prompt…" — CAP-12 `acceptance.md:440-441`. "depends_on: [C001-T-028, C001-T-079, C001-T-081, C001-T-083]" — `T-084-cli-line-conversation.md:9`. "depends_on: [C001-T-045, C001-T-046, C001-T-084, …]" — `T-085-cli-permission-prompts.md:9` (cycle). C001-TC-086 gives the scenario to C001-T-084 only — `60-test-plan.md:222`.
- **Parts and builders:** conversation, queue, re-queue: C001-T-084; allowed-tools flag: C001-T-078/079; Bash tool: C001-M-04; approval prompt with deny: **C001-T-085, missing**.
- **Why it matters:** the scenario cannot run in C001-T-084, so C001-T-084 cannot be reported done.
- **Suggested fix (home C001-T-106, verified):** C001-T-106's closure has every part; C001-T-085 is the first such task, C001-T-106 is preferred as the split task beside C001-TS-1311/1312 (precedent `60-test-plan.md:416-418`, `:449`), keeping C001-T-085 at 16. Remove from C001-T-084 (`verified_by`, Targets `:43`); add to C001-T-106 (`verified_by`, Targets, a step; 10 scenarios, still M); C001-TC-086 "extended by C001-T-106"; §8 row for C001-T-084 like `:484-485`. No new edge.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-60 — C001-TS-1314 (C001-T-084): the two approval rows need C001-T-085, the trust row needs C001-T-086 (D-046)
- **Severity:** blocker
- **Refs:** C001-T-084, C001-TS-1314, C001-REQ-1245, C001-REQ-1214, C001-REQ-1218, C001-T-085, C001-T-086, C001-TC-086
- **Evidence:** "When the user answers the <prompt> with "<answer>"…" — `acceptance.md:1043`; approval rows `y` and `a` — `:1050-1051`; trust row `n` — `:1052`. "depends_on: [C001-T-035, C001-T-084, C001-T-085]" — `T-086-cli-trust-prompts.md:9`.
- **Parts and builders:** approval rows: conversation and answer bypass (C001-T-084 step 3, `T-084…:58`); **approval prompt (C001-T-085, missing)**; for `a`, saved update (C001-T-046, in C001-T-085's closure). Trust row: conversation (C001-T-084); **trust question (C001-T-086, missing)**; read-only command set (C001-T-040).
- **Why it matters:** no row can run in C001-T-084.
- **Suggested fix (verified):** approval rows to C001-T-085 (first task; C001-T-106 also qualifies); trust row to C001-T-086 (first and only). The scenario counts once both homes pass (§8 rule 4, `60-test-plan.md:434-436`). List it in both `verified_by` with a "rows only" note, as C001-TS-1306 in C001-T-087 (`T-087…:36`); C001-TC-086 "extended by" both; remove from C001-T-084. No new edge.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-61 — C001-TS-1324 (C001-T-084) needs the approval prompt and the ERR-CLI-009 notice (D-046)
- **Severity:** blocker
- **Refs:** C001-T-084, C001-TS-1324, C001-REQ-1243, C001-REQ-1244, C001-T-085, C001-T-106
- **Evidence:** "then a Bash call "touch x" that needs approval" — `acceptance.md:448`; "Then standard error holds "warning: discarded 1 line(s) typed during the turn" before the approval prompt" — `:450`; D-046 summary — `change.md:61`.
- **Parts and builders:** queue and re-queue: C001-T-084; allowed-tools flag: C001-T-078/079; **approval prompt and discard preamble: C001-T-085, missing**; **ERR-CLI-009 notice: no named builder (CR-64)**.
- **Why it matters:** the scenario cannot run in C001-T-084.
- **Suggested fix (home C001-T-106, verified):** C001-T-106's closure holds T-083, T-084, T-085 and the task itself, so it has the notice whichever builder CR-64 names. Move as for CR-59 (C001-T-106 then 10 scenarios).
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-62 — Three C001-T-086 scenarios need the warning sink of C001-T-087, outside its closure; a fourth passes its warning step only because no warning can be written
- **Severity:** blocker
- **Refs:** C001-T-086, C001-T-087, C001-TS-1247, C001-TS-1249, C001-TS-1300, C001-TS-1319, C001-REQ-1232, C001-REQ-1220
- **Evidence:** TS-1247 "standard error holds no trust question and a warning that names "permissions.allow"" — `acceptance.md:691`; TS-1249 "standard error holds a warning that names "env"…" — `:709`; TS-1300 — `:717`; TS-1319 "…no warning that names "permissions.allow"" — `:728`. `warning: <content>` — `oxigent-cli.md:305`. Sink: "3. Install a diagnostics sink that writes warnings and errors escaped to standard error … (C001-REQ-1232)" — `T-087-cli-sessions-exit-codes.md:71`; "This task builds no part of the stderr sink of C001-T-087." — `T-079-cli-single-turn.md:32`; same reading in D-042 — `change.md:57`. Closures as above; hand-off runs C001-T-086 before C001-T-087 — `handoff.md:426-427`.
- **Parts and builders:** trust handler: C001-T-086; no-terminal deny: C001-T-085; withheld-key notice: C001-T-036; **warning sink on standard error: C001-T-087, missing**.
- **Why it matters:** three warning steps fail in C001-T-086; the negative step of C001-TS-1319 passes vacuously (the plan treats that as a fault, `T-087…:33`).
- **Suggested fix (planner):** add the edge C001-T-086 → C001-T-087 (C001-T-086 depends on C001-T-087). Acyclic; off the critical path (C001-T-087 ends day 35, `40-work-breakdown.md:767-768`; C001-T-086 then ends day 37; C001-T-101 starts day 40, `:784`). The four scenarios stay in C001-T-086. Update hand-off order, C001-T-086 Preconditions, §8 edges paragraph and `40-work-breakdown.md:632`. Rejected: edge C001-T-087 → C001-T-086 with the four moved (C001-T-087 to 32 entries, against Q-t087size-02).
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-63 — C001-TS-1289 (C001-T-088) asserts the failed-run status, which C001-T-087 maps outside the closure and which contradicts C001-IF-004
- **Severity:** blocker
- **Refs:** C001-T-088, C001-TS-1289, C001-REQ-1239, C001-REQ-1231, C001-IF-004, C001-T-087
- **Evidence:** "When the user sends an interrupt to oxigent "Wait a minute" running with a terminal" — `acceptance.md:1643`; "And the process exits with status <F>" — `:1646`; `<F>` defined at `:26`. Interface: "| 1 | Failed run … (C001-REQ-1231) |", "| 130 | Single-turn run interrupted with Ctrl+C … (C001-REQ-1239) |" — `oxigent-cli.md:287`, `:290`; "a single-turn run then exits 130" — `:274`. Task: "once before exit with 130 (a single-turn run interrupted with Ctrl+C)" — `T-088-cli-signals.md:29`; "depends_on: [C001-T-030, C001-T-049, C001-T-081, C001-T-084]" — `T-088…:9`. Builder of `<F>`: `T-087…:70` (cf. Q-ts1215exit-01, `60-test-plan.md:219`).
- **Why it matters:** as written the step needs C001-T-087 (not in the closure) and contradicts the interface and C001-T-088's own 130 check. An edge C001-T-088 → C001-T-087 is acyclic but C001-T-088 is on the critical path (`40-work-breakdown.md:705`): 40.5 → 44.5 days.
- **Suggested fix:** P-01 decides (Q-ts1289exit-01). Recommended: C001-TS-1289 expects 130 through a spec defect; C001-T-088 keeps it, no edge. Otherwise keep `<F>`, revise C001-IF-004 and check (5), add the edge.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-64 — No task is named as the builder of the ERR-CLI-009 notice; D-046 puts it in C001-T-106, outside the closure of C001-T-086, whose check (5) needs it
- **Severity:** major
- **Refs:** C001-REQ-1244, C001-T-083, C001-T-084, C001-T-085, C001-T-086, C001-T-106, C001-DOD-037, C001-TC-085
- **Evidence:** "When at least one queued line was discarded, the app writes `warning: discarded <n> line(s) typed during the turn` (ERR-CLI-009) before the prompt." — `oxigent-cli.md:110-111`. Candidates: "count discarded lines for ERR-CLI-009" — `T-083-cli-terminal-module.md:25`; C001-T-084 step 3 — `T-084…:58`; C001-T-085 step 1 — `T-085…:52`; C001-T-106 step 6 "Fix any missing preamble call…" — `T-106…:60`, with "implements: [C001-REQ-1242, C001-REQ-1244, C001-REQ-1248]" — `T-106…:10`. Needed in C001-T-086: `T-086…:29`; C001-TC-085 "check (5) before a trust prompt, with and without the notice" — `60-test-plan.md:221`.
- **Why it matters:** if C001-T-106 writes the notice, the with-notice form of the trust-prompt check (5) cannot pass in C001-T-086, and C001-T-085 could not host C001-TS-1324.
- **Suggested fix (planner):** name a builder in the closures of both C001-T-086 and C001-T-106: C001-T-085 step 1 builds one prompt preamble (discard through C001-T-083 and C001-T-084's queue hook, restore sequence, notice with count; order of `oxigent-cli.md:231-232`) that C001-T-086 step 1 reuses; or C001-T-084 step 3 if its hook (b87b7a5) already writes the notice. C001-T-106 step 6 unchanged. Correct the D-046 attribution in the revision text.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-65 — C001-TS-0823 (C001-T-086) needs a CLI run that saves project and user permission updates, which no task can build
- **Severity:** blocker
- **Refs:** C001-T-086, C001-TS-0823, C001-REQ-1216, C001-REQ-0757, C001-TC-088
- **Evidence:** "And the CLI app runs with every source selected and a trust question answered "trust and remember"" and "When the session saves project, local and user permission updates and runs 3 turns" — CAP-08 `acceptance.md:372-373`. "… each with the `local` destination (C001-REQ-0757)." — CAP-12 `requirements.md:176`. "`a` … each destination set to `Local`" — `oxigent-cli.md:168-169`. Plan data "saved project, local and user updates" — `60-test-plan.md:224`; home `T-086…:31`.
- **Why it matters:** allow always is the only way a CLI run saves an update, and it saves local only; the test would pass with two destinations never exercised, or the implementer blocks.
- **Suggested fix:** P-01 decides (Q-ts0823cli-01), through a spec defect on C001-TS-0823. No plan edge fixes this.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-66 — Two CLI steps read the binary's connector records, which no task makes readable; Q-connectorrecords-01 covers only C001-TS-1322 and C001-TS-1323
- **Severity:** major
- **Refs:** C001-TS-1236, C001-TS-1249, C001-T-085, C001-T-086, C001-T-092, C001-NFR-006
- **Evidence:** TS-1236 "the connection-level test seam of C001-NFR-006 records no connection attempt for "example.com" before the user answers" — `acceptance.md:486`; TS-1249 "And no connection is made to "127.0.0.1:9"" — `:708`. "the CLI binary runs in its own process, so its connector records cannot be read from the test" — 20-plan `questions-log.md:268`; substitute recorded only for TS-1322/1323 — `T-079…:34`. C001-T-092 step 1 "set `OXIGENT_TEST_CONNECTOR` (CLI)", step 2 "collect connection attempts and proxy records." — `T-092-nfr006-network-isolation.md:47-48`.
- **Why it matters:** C001-T-079 stalled on the same kind of step until P-01 answered; C001-T-085, C001-T-086 and the CLI variant of C001-T-092 would stall the same way.
- **Suggested fix:** before C001-T-085 starts, record an observation method in C001-T-085, C001-T-086, C001-TC-087, C001-TC-088 and C001-T-092 (for example the test-connector table routes "example.com" or 127.0.0.1:9 to a local recording server whose accepted connections are counted). The conductor extends Q-connectorrecords-01 or asks P-01. No new edge.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### CR-67 — C001-TS-1294 passes its "no approval prompt" step in C001-T-084 only because no prompt exists yet
- **Severity:** minor
- **Refs:** C001-TS-1294, C001-T-084, C001-T-085, C001-T-106, C001-REQ-1243
- **Evidence:** "Then no approval prompt is shown and no request of the first turn holds "Q2" or "Q3"" — `acceptance.md:423`; "The allow rule keeps the Bash call from reaching an approval prompt…" — `:427-428`; "meaningful only once the prompt of C001-T-085 exists" — `T-087…:33`; "Known weak spots…" — `60-test-plan.md:530-531`.
- **Why it matters:** in C001-T-084 a failing allow rule would go unseen.
- **Suggested fix:** list C001-TS-1294 in C001-T-106 (or C001-T-085) for that step and re-run the C001-T-084 test once the prompt exists (rule 4), or add it to "Known weak spots" with that re-run. No new edge.
- **Status:** resolved at the 2026-12-06 re-review (see "Status of the earlier findings" in the D-046 to D-048 section)

### D-046 proposed homes, verified

| Item | Implementer's home | Verdict |
|---|---|---|
| C001-TS-1310 | C001-T-106 | correct; C001-T-085 is the first such task |
| C001-TS-1314, approval rows | C001-T-085 (or C001-T-106) | correct; C001-T-085 is the first |
| C001-TS-1314, trust row | C001-T-086 | correct; first and only |
| C001-TS-1324 | C001-T-106 | correct; C001-T-085 first only if CR-64 names C001-T-084 or C001-T-085 |

### Notes, not counted
1. Q-errreport084-01: the C001-T-087 steps that need the ERR-CLI-006 report (C001-TS-1292, 1215, 1252, 1268, 1274, 1308) reach C001-T-084 through C001-T-085.
2. C001-TS-1229 interrupt row belongs to C001-T-084 (C001-REQ-1211); C001-T-088 step 1 wording overlaps (`T-088…:52`), not a placement fault.
3. C001-TS-1277 row 2 (stdin a pipe, stderr a pty) is a harness variant given to C001-T-085 as test code by C001-TC-087 Data (`60-test-plan.md:223`).
4. C001-TS-1275 in C001-T-087 runs without the trust handler; with no handler the SDK withholds the keys of an untrusted folder, so the notice step is not vacuous.
5. C001-M-07: C001-TS-01055 (C001-T-095) collects results produced by earlier CI homes; every other C001-M-07 runner has its parts.

### Rubric

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | n/a: placement-only sweep (TR-06 459/459) |
| plan | P2 Targets, verification, done-checks | n/a |
| plan | P3 Graph acyclic, milestones coherent | CR-59 to CR-63; TR-11 acyclic; proposed edge C001-T-086 → C001-T-087 acyclic, off the critical path |
| plan | P4 Every scenario maps to a planned test | CR-59 to CR-67 (mapped but not runnable as placed); TR-08 1012/1012; reverse check passes |
| plan | P5–P7 | n/a: placement only |

### G3 readiness
- **Blockers:** CR-59 to CR-63, CR-65 (CR-63 and CR-65 need P-01's answers).
- **Majors:** CR-64, CR-66 — fix before C001-T-085 starts. **Minor:** CR-67.
- **Edges:** one new edge C001-T-086 → C001-T-087, critical path unchanged; with 130 for C001-TS-1289 the critical path stays at 40.5 days.
- **C001-T-084:** once its three scenarios move it keeps 14 entries, all reported passing (b87b7a5), and can be reported done.

**Reviewed set of the D-046 placement sweep (2026-12-05).** The frontmatter now holds the set of the D-046 to D-048 re-review, so this set is reproduced here: [C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-T-088, C001-T-089, C001-T-090, C001-T-091, C001-T-092, C001-T-093, C001-T-094, C001-T-095, C001-T-096, C001-T-097, C001-T-098, C001-T-099, C001-T-101, C001-T-106, C001-T-107, C001-T-108, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-TC-079 to C001-TC-101, C001-TS-1310, C001-TS-1314, C001-TS-1324, C001-TS-1247, C001-TS-1249, C001-TS-1300, C001-TS-1319, C001-TS-1289, C001-TS-0823, C001-TS-1236, C001-TS-1294, C001-REQ-1214, C001-REQ-1216, C001-REQ-1218, C001-REQ-1220, C001-REQ-1232, C001-REQ-1239, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-IF-004, C001-NFR-006, C001-M-06]

## Revision re-review — D-045 follow-ups (2026-12-05)

### Scope and checks

**Scope.** This is a focused re-review of the 20-plan revision that follows the spec approved again at G2 in cabdf92 (D-045; 10-spec questions-log Round 42: Q-ctrlwindows-01 and Q-continuet084-01). The basis is the "Downstream (20-plan)" list of `10-spec/90-critic-report.md:177-182`, plus the CR-111 additions and the status-3 observation (`:116`, `:129-133`). P-01's answers are taken as final.
- Changed, all in the working tree. `git diff --stat` gives 14 plan files, 201 insertions and 72 deletions; `80-traceability.md` and `trace.json` are generated.
- Tasks: C001-T-082 to C001-T-087 and C001-T-106, body only. No frontmatter line changed, so no `depends_on`, `verified_by` or estimate changed.
- `60-test-plan.md`: C001-TC-084 and C001-TC-085 rows, §5 `@unix` row and paragraphs, §8 placement and C001-M-06 exit, §11 item 77.
- Other plan files: C001-RISK-033; `10-strategy.md` (§3 C001-M-06 row and "The plan update for D-045"); `handoff.md`; `75-rollout.md`; `00-index.md`.
- Linked IDs and the IDs read to verify CR-53 to CR-55 are in the frontmatter set.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1012 of 1012 TS). The task graph is acyclic, with 4 open items.
- Git: `git diff` of every changed plan file.
- Read in full: C001-T-083, C001-T-086, C001-T-087 and C001-T-106. Read in part: C001-T-082 (diff and lines 16-38), C001-T-084 and C001-T-085 (Intent, Targets, Preconditions), C001-T-088 (`:30`, `:44`). Plan files at the lines cited below.
- Spec, read only: CAP-12 `acceptance.md:18-25`, `:565-580`, `:734-851`, `:940-988`; `70-dod.md:85`; `10-spec/90-critic-report.md:11-182`; 10-spec `questions-log.md:1181-1201`; `change.md:59-60`, `:106-108`; 20-plan `questions-log.md:343-351`.
- Code (data, read-only): `crates/oxigent-it/tests/cli_escape.rs` (whole file); `crates/oxigent-it/src/cli/harness.rs:14-29`, `:428-441` and the `pty_capture` lines.
- Not verifiable here: CI runs 47557241085 and 47507427879 (`gh` is not an allowed command). No cargo command was run.

### Status of the earlier findings

| Finding | Status |
|---|---|
| CR-1 to CR-52 | as recorded in the D-043 and D-044 section |
| CR-53 to CR-55 | verified 2026-12-05 by this re-review (status lines in their section) |

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 3 |

| Finding | Severity | Owner |
|---|---|---|
| CR-56 | minor | planner; test designer |
| CR-57 | minor | planner |
| CR-58 | minor | planner |

### CR-56 — C001-TS-1321 reads the `json` object on standard output with a terminal, but neither its home target nor the C001-TC-084 data names the `pty` capture mode
- **Severity:** minor
- **Refs:** C001-TS-1321, C001-T-087, C001-TC-084, C001-TC-083, C001-T-083
- **Evidence:**
  - The scenario: "When the user runs oxigent "Go" with the output-format flag "json" and a terminal" and "And the JSON object on standard output, parsed, holds the message with the raw U+001B and U+0007 characters" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:814`, `:816`.
  - The CAP-12 setup: "**With a terminal**: standard input and standard error are attached to a pseudo-terminal, and standard output is captured separately." — `acceptance.md:21-22`.
  - The home target names only the gate: "C001-TS-1320 and C001-TS-1321 under `#[cfg(unix)]` (D-045); the usage-error test of C001-T-082 stays on the three platforms" — `20-plan/50-tasks/T-087-cli-sessions-exit-codes.md:56`.
  - In the same task only C001-TS-1258 gets the mode (`:33`). The capture rule lists other runs only (`60-test-plan.md:219`; the list at `handoff.md:236-240` is the same).
  - The harness (data): "Standard output; in pseudo-terminal mode the whole terminal transcript; in the `pty` capture mode the captured standard output only." — `crates/oxigent-it/src/cli/harness.rs:434-435`.
- **Why it matters:** since D-045, Linux and macOS are the only platforms where the second Then step of C001-TS-1321 runs against the binary. In the plain `pty` mode, standard output is the terminal transcript, which also holds the error report and the input echo, so the record cannot be parsed as one object: the same stall CR-53 removed for the other runs. Probe part (a) measured this exact setup in the capture mode, but no plan text carries that choice into the test.
- **Suggested fix:**
  - **Planner:** at `T-087…:56`, add "C001-TS-1321 in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart), its `json` object read from the captured standard output". Add C001-TS-1321 (C001-T-087) to the run list at `handoff.md:239-240`.
  - **Test designer:** name C001-TS-1321 in the capture sentence of the C001-TC-083 row or in the C001-TC-084 Data.
  - No edge. C001-T-083, which is done, needs no change.
- **Status:** fixed 2026-12-05 by the planner (C001-T-087 `cli_escape.rs` Targets row: C001-TS-1321 in the `pty` capture mode, `json` read from the captured standard output; `handoff.md` capture-mode run list; C001-RISK-033 run list) and the test designer (capture sentence of the C001-TC-083 row, `60-test-plan.md:219`); not re-verified

### CR-57 — C001-T-086 gains a D-045 part, but the hand-off order, its preconditions, the D-045 closing rule and the C001-RISK-033 owner leave it out
- **Severity:** minor
- **Refs:** C001-T-086, C001-T-087, C001-T-106, C001-RISK-033, C001-TS-1303, C001-DOD-037
- **Evidence:**
  - C001-T-086 gains the part: "**Folder path escaped on Windows (D-045; …; critic CR-111; C001-DOD-037):**" — `T-086-cli-trust-prompts.md:30`, with a Targets row (`:41`), step 7 (`:58`) and a Done-when item (`:72`).
  - Its only start condition is "C001-T-035, C001-T-084 and C001-T-085 done." (`:48`).
  - The hand-off rule: "C001-T-087 and C001-T-106 start only after this plan revision is approved (G3). The conductor closes D-045 when C001-T-087 and C001-T-106 are done with these checks." — `handoff.md:263-266`; the same closing rule is in `T-087…:44`, `T-106…:34` and C001-RISK-033 (`70-risks.md:51`).
  - P-01 let only two tasks go ahead: "Yes, T-084 and T-085 (Recommended) — … C001-T-087 and C001-T-106 wait until the D-045 revision is approved (G2, G3)." — `10-spec/questions-log.md:1197`, `:1200`.
- **Why it matters:** once C001-T-084 and C001-T-085 are done, nothing stops C001-T-086 from starting before G3, from the approved text without its step 7; D-045 can also close while the folder-path part of its answer is not built. The C001-M-06 exit and C001-DOD-037 still catch it, so no evidence is lost.
- **Suggested fix (planner):** `handoff.md:264-266`: "C001-T-106, C001-T-086 and C001-T-087 start only after this plan revision is approved (G3). The conductor closes D-045 when C001-T-086, C001-T-087 and C001-T-106 are done with these checks." Add the same G3 sentence to the Preconditions of C001-T-086. Use the same closing rule in `T-087…:44`, `T-106…:34` and C001-RISK-033 (mitigation and owner).
- **Status:** fixed 2026-12-05 by the planner (`handoff.md` Order rule names C001-T-106, C001-T-086 and C001-T-087 after G3 and closes D-045 when all three are done; C001-T-086 Preconditions; the same closing rule in C001-T-087, C001-T-106 and C001-RISK-033 mitigation and owner); not re-verified

### CR-58 — C001-RISK-031 still describes C001-T-087 with one Windows unit check, the count P-01 approved in Q-t087size-02; the task now carries two
- **Severity:** minor
- **Refs:** C001-RISK-031, C001-T-087, C001-M-06
- **Evidence:**
  - "C001-T-087 now holds 28 entries (25 whole scenarios and three partial entries) and one Windows unit check. … P-01 kept it one L task at that count under the same rule (Q-t087size-02 …)." — `20-plan/70-risks.md:49`.
  - "Two Windows unit checks come on top: the restore check of check (5), with the exit-3 run beside the `<F>` run since D-045, and the escaping check with two inputs. … the planner keeps L under the overrun rule below." — `T-087-cli-sessions-exit-codes.md:45`.
  - "### Q-t087size-02 — Keep C001-T-087 as one task at 28 entries plus one Windows unit check?" — `20-plan/questions-log.md:343`.
- **Why it matters:** the planner's judgement is sound (the sizing rule counts scenarios, and the additions are test code), but C001-T-087 is the one task P-01 kept above the split threshold, and its risk record now gives a lower count than the plan does. An overrun of C001-T-087 delays C001-M-07.
- **Suggested fix (planner):** in the C001-RISK-031 description: "… and two Windows unit checks (the restore check of check (5) with its `<F>` and exit-3 runs, and the escaping check of D-045 with two inputs; test code only). P-01 kept it one L task at 28 entries plus one unit check (Q-t087size-02); the planner keeps L after D-045 under the same rule." The conductor lists the new count at the gate. No new question is needed.
- **Status:** fixed 2026-12-05 by the planner (C001-RISK-031 description: 28 entries plus two Windows unit checks, as worded in the fix); not re-verified

### Brief-specific checks

1. **`@unix` (pass).** The four scenarios are `@unix` in their home tasks, C001-T-106 and C001-T-087, and in the test plan (§5 row `60-test-plan.md:252`, C001-TC-084 Environment `:220`, §8 exit `:554`), matching the spec tags.
2. **Windows escaping check split and closures (pass; CR-57 for when C001-T-086 may start).** C001-T-106: the nine C001-TS-1301 rows, the tool name and the update line (permission handler; closure C001-T-085 → C001-T-084 → C001-T-083 → C001-T-082). C001-T-086: the folder path (trust handler; reaches C001-T-083 through C001-T-084). C001-T-087: the key name and the error message (diagnostics sink; reaches C001-T-083 through C001-T-085, direct edge to C001-T-082). Each part has a Targets row, a step, a `win_escape_` Verification line and a Done-when item.
3. **CR-108 means (pass, identical everywhere).** Output processing stays on, and every U+000D directly before a line feed is removed before the count: C001-T-106 (`:33`, `:42`, step 1 `:55`, Done-when `:72`), C001-TC-084 Data (`60-test-plan.md:220`), §8 exit (`:554`), §11 item 77 (`:1704-1706`), `handoff.md:262-263`.
4. **Exit status 3 (pass).** In C001-T-087 (Intent, step 2, step 9, Targets, Verification, Done-when), the C001-TC-085 row, §5, the §8 exit, `10-strategy.md:102`, `handoff.md:232-233` and C001-RISK-033.
5. **C001-T-087 size (planner's judgement accepted; CR-58 for the record).** 28 entries plus two Windows unit checks, no scenario and no production code added.
6. **Hand-off state (pass, except CR-57).**
7. **Records (pass, except CR-57).** C001-RISK-033 records the probe outcome and the remaining risk for C001-REQ-1242; §3, the §8 exit and the hand-off gate row name the same set; `75-rollout.md:125-137` and `00-index.md:30-34` are updated.
8. **`cli_escape.rs` ruling (no file must change).** The code holds one test, `cli_escape_a_usage_error_shows_the_escape_of_u_001b` (`crates/oxigent-it/tests/cli_escape.rs:11-24`, no pty); its header leaves the scenarios to their home tasks (`:2-3`). No test of the four exists, C001-T-082 stays done, and the planner's text is right. §11 item 77 claims no existing test, so it agrees with the code. The reading "tests written by C001-T-082" appears only in `10-spec/90-critic-report.md:181` and the CLI-written Gate log row `change.md:108`.
9. **Spec critic's Downstream list (pass).** Every item, the CR-111 additions and status 3 have their plan line.
10. **CR-53 to CR-55: all verified** (status lines in their section).
11. **Not raised:** the C001-T-083 Intent line on the four running on Windows (task done, outcome recorded at `:95` supersedes it); the §5 "of the same paragraph" pointer; the C001-TC-084 phrase "every other step reads the same bytes"; C001-T-106's reason "expect CR LF" for a file whose only test runs without a pty (reason, not means); "unit tests" versus "one table-driven test" in C001-T-106; the §5 qualifier "through C001-T-085" given at `:510`; C001-T-086 lacking C001-RISK-033 in `risk_refs` (back-references are not kept both ways elsewhere).

### Rubric

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; no `implements` changed |
| plan | P2 Each task has targets, verification and done-checks | CR-56; otherwise every new Windows part and the exit-3 run has a Targets row, a step, a Verification line and a Done-when item |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: no edge, no frontmatter change, TR-11 acyclic, critical path 40.5 days unchanged; CR-57 for when C001-T-086 may start relative to G3 |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 1012 / 1012 |
| plan | P5 Risks cover the hotspots touched | CR-57, CR-58; otherwise C001-RISK-033 records the probe outcome and the remaining risk for C001-REQ-1242 |
| plan | P6 Rollout and rollback stated | pass: `75-rollout.md:125-137`; C001-RB-001 applies |
| plan | P7 ADRs for every remaining technical decision | pass: no new crate or mechanism |
| brief | 1–10 | as in "Brief-specific checks" |

### Why no further findings

- **Plan rubric.** Every new Windows part was checked against the writer the note names and the `depends_on` closure of its task; each closure holds its writer, C001-T-082 and C001-T-083. No frontmatter changed, so counts, edges and estimates stand. C001-RISK-033 and the alpha.6 rollout section were read against Q-ctrlwindows-01 and the probe record. The only gaps found are CR-56 to CR-58.
- **Brief checks.** The four scenarios, the CR-108 means, status 3 and the hand-off state were followed through every file that names them; the `cli_escape.rs` ruling was checked against the code; each fix of CR-53 to CR-55 was re-read at the cited lines and in the harness code.

### G3 readiness

This supersedes the "G3 readiness" of the D-043 and D-044 section.
- **Blockers:** none. **Majors:** none.
- **Minors:** CR-56 to CR-58 are plan-text edits with no edge and no estimate change. CR-57 should be fixed before C001-T-085 is done.
- **At the approval, P-01 sees:**
  - C001-T-087 holds 28 entries plus two Windows unit checks; Q-t087size-02 named one. The planner keeps L under the overrun rule of C001-RISK-031; an overrun delays C001-M-07.
  - On Windows, C001-REQ-1242 now rests on unit-level evidence (the Windows escaping check, the escape-module tests and C001-TS-1304); a writer bypassed only in the Windows binary would go unseen (C001-RISK-033).
  - C001-T-084 and C001-T-085 proceed now (Q-continuet084-01). C001-T-087 and C001-T-106 start after this G3, and so does C001-T-086 once CR-57 is fixed. D-045 closes when they are done.
  - The critical path (40.5 days) and the calendar (190 person-days) do not change.

**Reviewed set of the D-045 follow-ups re-review (2026-12-05).** The frontmatter now holds the set of the D-046 placement sweep, so this set is reproduced here: [C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-T-106, C001-T-081, C001-T-088, C001-TC-079, C001-TC-080, C001-TC-083, C001-TC-084, C001-TC-085, C001-TC-087, C001-TS-1205, C001-TS-1208, C001-TS-1215, C001-TS-1216, C001-TS-1223, C001-TS-1224, C001-TS-1258, C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1318, C001-TS-1320, C001-TS-1321, C001-TS-1332, C001-AC-1242.1, C001-REQ-1242, C001-REQ-1248, C001-DOD-012, C001-DOD-037, C001-IF-004, C001-COMP-015, C001-M-06, C001-RISK-031, C001-RISK-033, C001-RB-001]

## Revision re-review — D-043 and D-044 follow-ups (2026-12-05)

### Scope and checks

**Scope.** This is a focused re-review of the 20-plan revision for defect D-043 (`change.md:58`). It also covers the D-044 follow-ups of the spec that G2 approved again in 6a38655 (`change.md:59`; Gate log row "Revise" of 2026-12-05, `change.md:103`). P-01's answers are taken as final:
- 20-plan questions-log Round 11: Q-t081placement-01.
- Round 12: Q-ctrlmeasureprobe-01, Q-ts1215exit-01 and Q-t087size-02 (`questions-log.md:305-351`).
- 10-spec questions-log Rounds 40 and 41.

Round 11 is already in HEAD; Round 12 is new. The changes are in the working tree (`git diff --stat`: 18 files, 406 insertions, 86 deletions; `80-traceability.md` and `trace.json` are generated). The changed tasks are C001-T-081, C001-T-083 to C001-T-088 and C001-T-106; the changed plan files are `60-test-plan.md` (§4.6 rows C001-TC-083 to C001-TC-085, §5, §6 C001-NFR-011, §8, §11 items 75 and 76), `handoff.md`, `10-strategy.md`, `40-work-breakdown.md`, `70-risks.md` (C001-RISK-016, C001-RISK-031, new C001-RISK-033), `75-rollout.md`, `78-observability.md` and `00-index.md`. The review also covers the IDs linked to these changes (moved scenarios and steps with their criteria and requirements; the seven `@unix` scenarios and C001-TS-1332; C001-TS-1301, 1302, 1320 and 1321 for the probe; C001-TS-1290; C001-TS-1219; C001-NFR-011, C001-DOD-012, C001-DOD-026 and C001-DOD-037; C001-T-077 and C001-T-082; and C001-T-079, C001-TC-080, C001-TC-081, C001-TS-1209, C001-TS-1210 and C001-TS-1306 to verify CR-49 to CR-52). The set is in the frontmatter. The set of the D-042 re-review is reproduced at the end of its section.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1012 of 1012 TS mapped); task graph acyclic; 4 open items.
- Git: `git diff` of every changed plan file and of `change.md`; `git log` with dates; `git show --stat e48a65e`.
- Read in full: the eight task files, plus C001-T-079, C001-T-082 and the head of C001-T-077; the plan files at the lines cited in the findings; CAP-12 `acceptance.md:11-27`, `:195-316`, `:735-956`, `:1595-1615`; `70-dod.md:60`, `:74`, `:85`; `30-nfr/nfr.md:134-142`; the D-044 section of `10-spec/90-critic-report.md`.
- Code (data, read-only): `crates/oxigent-it/tests/cli_json.rs`, `cli_terminal.rs`, `cli_single_turn.rs` (tests of C001-TS-1203, 1209, 1210, 1306), `crates/oxigent-it/src/cli/harness.rs:18-25`, `:505-549`.
- Not verifiable here: CI runs 47515371811, 47517512730 and 47513033946, and draft pull request #11 (`gh` is not among the allowed commands).

### Status of the earlier findings

| Finding | Status |
|---|---|
| CR-1 to CR-21 | resolved, as recorded in the review of 2026-12-02 (reviews at cd6d6a7) |
| CR-22 to CR-27 | resolved before the G3 approval of 2026-12-02, as recorded in the D-014 / D-015 re-review |
| CR-28 to CR-35 | open as recorded in their sections at 67d9bc7. The later re-reviews kept that status without re-checking, and so does this one (outside the set). |
| CR-36 to CR-43 | verified 2026-12-05 by the D-038 to D-041 re-review |
| CR-44 to CR-48 | verified 2026-12-05 by the D-042 re-review |
| CR-49 to CR-52 | verified 2026-12-05 by this re-review (status lines in their section) |

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 1 | 2 |

| Finding | Severity | Owner |
|---|---|---|
| CR-53 | major | planner; test designer |
| CR-54 | minor | planner |
| CR-55 | minor | planner; test designer (§8 exit) |

### CR-53 — Three D-043 moves read `json` records from standard output in a run with a terminal, but the harness as built gives the pseudo-terminal to all three streams; only the ConPTY probe asks about this, and its rule covers C001-T-087 and C001-T-106 only
- **Severity:** major
- **Refs:** C001-TS-1216, C001-TS-1224, C001-NFR-011, C001-DOD-026, C001-T-084, C001-T-085, C001-T-088, C001-T-083, C001-TC-083, C001-TC-084, C001-RISK-033
- **Evidence:**
  - The CAP-12 setup: "**With a terminal**: standard input and standard error are attached to a pseudo-terminal, and standard output is captured separately." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:21-22`. C001-TS-1216: "Then standard output holds exactly 2 lines, each one JSON object" (`:229`). C001-TS-1224: "Then the permission prompt text appears on standard error" / "And standard output holds exactly one line, the JSON result" (`:307-308`).
  - The plan runs them under that harness, and no Targets row of these tasks changes the harness: "C001-TS-1216 under the `pty` harness with the output-format flag `json`: exactly 2 lines on standard output" — `20-plan/50-tasks/T-084-cli-line-conversation.md:45`; "C001-TS-1224 under the `pty` harness with the output-format flag `json` and the answer deny: the prompt text on standard error, exactly one line on standard output holding the `json` result" — `T-085-cli-permission-prompts.md:42`; for the interrupted JSON-lines run: "On Windows it runs in ConPTY mode, with the Ctrl+C preflight of C001-T-077." — `T-088-cli-signals.md:30`. ConPTY is required: "Every Windows test that sends an interrupt or a termination runs in ConPTY mode (rule 3)." — `T-077-pty-cli-harness.md:30`.
  - The harness as built (data): "/// A pseudo terminal for all three streams: a Unix pty, ConPTY on Windows." — `crates/oxigent-it/src/cli/harness.rs:21`; at the end of a pty run: "Inner::Pty(pty) => (pty.output.text(), String::new())," (`:538`). Standard output is the whole terminal transcript, and standard error is empty. The record parser that C001-T-081 wrote, which the moved runs reuse, panics with "not one JSON object ({e}): {line}" on any other line (`crates/oxigent-it/tests/cli_json.rs:69`).
  - On Windows, D-044 measured that the terminal "is ConPTY, which re-renders output instead of passing bytes" — `change.md:59`.
  - The only plan text that asks whether standard output can be captured apart is probe part (a): "whether the harness captures standard output apart from the terminal while standard error is the terminal (critic CR-105)" — `T-083-cli-terminal-module.md:85`. Its outcome rule names other users of the probe only: "raise a defect (`sdd defect add --ref C001-TS-1321`) that names the four scenarios and the measured bytes, before C001-T-087 and C001-T-106 start" (`:89`). C001-RISK-033 does the same (`70-risks.md:51`).
- **Why it matters:**
  - With the harness as built, the standard-output steps of C001-TS-1216 and C001-TS-1224 cannot be checked on any platform. The transcript also holds the prompts on standard error, any echo of the entered lines and, on Windows, what ConPTY adds when it renders. The record parser fails on the first such line.
  - Probe part (a) asks the question on Windows. Against the harness as built, the answer is "no" before the probe runs, and step 9 does not ask for a capture mechanism to be tried. One example is the shell redirection that the C001-TS-1332 test uses for standard error (`cli_terminal.rs:77-101`).
  - The interrupted run must use ConPTY on Windows, so its JSON-lines records pass through the renderer that D-044 measured. C001-NFR-011 names Windows ("**Environment:** CI matrix: Linux, macOS, Windows.", `10-spec/30-nfr/nfr.md:140`), and "C001-DOD-026 is complete only when C001-T-081, C001-T-084 and C001-T-088 are done" (`T-081-cli-json-output.md:39`).
  - C001-T-084 is on the critical path and comes right after C001-T-083. It would stop mid-task, which is the case C001-RISK-033 was added to prevent.
  - The same need exists for the D-042 runs C001-TS-1205 and C001-TS-1208 (C001-T-084) and for C001-TS-1258 (C001-T-087), which also read standard output under the `pty` harness.
- **Suggested fix:**
  - **Planner:** name one way to capture standard output apart from the pseudo-terminal while standard input and standard error stay on it, on the three platforms (a harness mode in `crates/oxigent-it/src/cli/harness.rs`, or the shell-redirection wrapper of the C001-TS-1332 test). Preferably C001-T-083 builds it (Targets row and step 6 or 9), so probe part (a) measures the mechanism the later tasks will use; otherwise C001-T-084, the first task that needs it. C001-T-084, C001-T-085, C001-T-088 (and C001-T-087 for C001-TS-1258) name it in their Targets rows. Extend the outcome rule of C001-T-083 step 9 and the second consequence of C001-RISK-033 to the standard-output steps of C001-TS-1216 and C001-TS-1224 and to the records of the interrupted JSON-lines run; a failed part (a) is raised before C001-T-084 starts. No edge, no calendar change.
  - **Test designer:** name the capture in the C001-TC-083 row (Data column) for the C001-T-084, C001-T-085 and C001-T-088 extensions. Extend the C001-TC-084 note's defect rule to the same runs.
- **Status:** resolved at the 2026-12-05 D-045 plan re-review; C001-T-083 builds the `pty` capture mode (Targets `T-083-cli-terminal-module.md:63-64`, step 6 `:80`, step 9 (a) and outcome rule `:89`, `:93`, Verification `:101`, Done when `:106`). The code has it (`crates/oxigent-it/src/cli/harness.rs:23-26`, `:434-438`), its self-test passed on the three platforms (a2a3d48 report), and probe part (a) passed. C001-T-084, C001-T-085, C001-T-087 and C001-T-088 use the mode, as do C001-RISK-033, the C001-TC-079, C001-TC-080 and C001-TC-083 Data and the C001-TC-084 defect rule. C001-TS-1321, which was not in this finding's list, is raised as CR-56. Earlier record: fixed 2026-12-05 (conductor's choice: C001-T-083 builds the capture) by the planner (C001-T-083 `pty` capture mode in `crates/oxigent-it/src/cli/harness.rs`, Targets rows, step 6, step 9 (a) and outcome rule, Verification, "Done when", estimate M kept; C001-T-084, C001-T-085, C001-T-087, C001-T-088 Targets and Intent; C001-T-084 probe precondition; C001-RISK-033 consequence, mitigation, trigger and tasks) and the test designer (C001-TC-083 Data and Environment, C001-TC-080 and C001-TC-079 Data, C001-TC-084 note defect rule raised before C001-T-084); not re-verified

### CR-54 — The ConPTY probe parses the `json` record of C001-T-081, which is outside the `depends_on` closure of C001-T-083, and the task states no such precondition
- **Severity:** minor
- **Refs:** C001-T-083, C001-T-081, C001-TC-084, C001-TS-1321
- **Evidence:**
  - "(a) … and whether the captured `json` record parses with the raw U+001B and U+0007 in its message (the second Then step; the renderer of C001-T-081 exists)" — `T-083-cli-terminal-module.md:85`; "the output-format flag is `json`" (`:84`).
  - "depends_on: [C001-T-003, C001-T-077, C001-T-079, C001-T-082, C001-T-100]" (`:9`). The Preconditions name those five tasks only (`:66-67`).
  - The C001-TC-084 note calls the probe "Evidence before C001-T-083 is reported done" and records "(a) whether standard output is captured apart from the terminal and its `json` record parses" (`60-test-plan.md:220`).
  - In practice the renderer exists: C001-T-081 comes before C001-T-083 in the hand-off list (`handoff.md:403`, `:405`); "Once this revision is approved (G3), it is reported `done` as built" (`handoff.md:224-225`); e48a65e adds `crates/oxigent-cli/src/output/json.rs`.
- **Why it matters:** probe part (a) relies on a task that the dependency graph does not put before C001-T-083. It holds only because of the list order and the build state. Checked by closure ("the first task whose `depends_on` closure has every part its steps need", `60-test-plan.md:18-19`), the probe is missing a part.
- **Suggested fix (planner):** add to the Preconditions of C001-T-083: "C001-T-081 done (e48a65e; the parse check of step 9 (a) reads its `json` record). No edge: the probe is a record, not a scenario." An edge C001-T-081 → C001-T-083 is not needed and would add one day to the dependency view.
- **Status:** resolved at the 2026-12-05 D-045 plan re-review; `T-083-cli-terminal-module.md:71` reads "C001-T-081 done (e48a65e; the parse check of step 9 (a) reads its `json` record). No edge: the probe is a record, not a scenario.", as suggested.

### CR-55 — Records lag this revision: the index stops at Round 11, the hand-off keeps the D-042 resume state of C001-T-079, the hand-off gate and the §8 exit differ from §3 on the probe, and C001-T-083 leaves out checks (1) to (3) of C001-DOD-037
- **Severity:** minor
- **Refs:** C001-M-06, C001-T-079, C001-T-083, C001-DOD-037, C001-TC-084, C001-TC-085
- **Evidence:**
  - **Index.** "questions and P-01 answers of the plan phase (Rounds 1–11; …)" — `00-index.md:30-31`. Round 12 exists (`questions-log.md:319`).
  - **Hand-off D-042 state.** "It was reported `blocked` on D-042 (0f48f09). Once this revision is approved (G3), it resumes for one test-only code change (critic CR-50)" and "Then continue with C001-T-080 in the order of the list below." — `handoff.md:206-211`. C001-T-079 has "status: done" with report commit c02ac3d (`T-079-cli-single-turn.md:8`, `:16`); `git log`: d5fb173 "CHG-001: C001-T-079 done (c02ac3d); C001-T-080 in progress" and 2871c92 "CHG-001: C001-T-080 done (53096e2); …". D-042 is closed (`change.md:57`).
  - **The probe at the gate.** §3: "the ConPTY probe of C001-T-083 recorded with its outcomes (a) to (c), and any defect it raised answered" — `10-strategy.md:102`. §8: "the C001-T-083 report records the Windows probe of the C001-TC-084 note" — `60-test-plan.md:534` (no "answered"). The hand-off gate row names no probe (`handoff.md:288`). "`10-strategy.md` §3 and the hand-off gates name the same set (§11 item 42)" (`60-test-plan.md:348`).
  - **C001-T-083 and C001-DOD-037.** "**DoD:** C001-DOD-012 (feeds), C001-DOD-037 (check 4 and the exit-0 part of check 5)." — `T-083-cli-terminal-module.md:51`; likewise `handoff.md:236`. C001-DOD-037 also covers checks (1) to (3) (`10-spec/70-dod.md:85`), and only C001-T-083 runs them (`60-test-plan.md:221`).
- **Why it matters:** the index sends readers to a log without the Round 12 answers; the hand-off sends the implementer back to two done tasks; under "§8 wins" the C001-M-06 exit loses "any defect it raised answered", and a gate check against the hand-off row misses the probe; counting C001-DOD-037 evidence by DoD lines misses checks (1) to (3).
- **Suggested fix (planner; test designer for `60-test-plan.md:534`):** `00-index.md:30`: "Rounds 1–12; … Round 12 answers the planner and test-designer hand-backs of D-043 and D-044". `handoff.md:204-211`: "C001-T-079 is done (c02ac3d), C001-T-080 is done (53096e2), and D-042 is closed". `60-test-plan.md:534`: add "and any defect it raised answered"; `handoff.md:288`: add "the ConPTY probe of C001-T-083 recorded, and any defect it raised answered". `T-083…:51` and `handoff.md:236`: "checks (1) to (4) and the exit-0 part of check (5)".
- **Status:** resolved at the 2026-12-05 D-045 plan re-review; `00-index.md:30` "Rounds 1–12"; `handoff.md:204-205` "C001-T-079 is done (c02ac3d), C001-T-080 is done (53096e2), and D-042 is closed"; `handoff.md:228` and `T-083-cli-terminal-module.md:52` name checks (1) to (4) and the exit-0 part of check (5). The probe at the gate reads the same in §3 (`10-strategy.md:102`), the §8 exit (`60-test-plan.md:554`) and the hand-off gate row (`handoff.md:303`); each now names D-045 as the defect the probe raised and Q-ctrlwindows-01 as its answer. Earlier record: fixed 2026-12-05 by the planner (`00-index.md` Rounds 1–12; `handoff.md` D-042 state, C001-M-06 gate row with the probe and "any defect it raised answered", D-044 list; C001-T-083 DoD line) and the test designer (`60-test-plan.md` C001-M-06 exit "and any defect it raised answered"); not re-verified

### Brief-specific checks

1. **Placement rule (pass; CR-54 for the probe; CR-53 for capturing standard output).** C001-TS-1216 in C001-T-084 (closure `[C001-T-028, C001-T-079, C001-T-081, C001-T-083]`, new edge); C001-TS-1224 in C001-T-085 (through C001-T-084 → C001-T-081); the standard-error and `<F>` steps of C001-TS-1215 and the standard-error step of C001-TS-1223 in C001-T-087 (`[C001-T-069, C001-T-073, C001-T-079, C001-T-081, C001-T-082, C001-T-085]`); the interrupted JSON-lines run in C001-T-088 (`[C001-T-030, C001-T-049, C001-T-081, C001-T-084]`); check (4) and check (5) exit 0 in C001-T-083; the input-prompt part in C001-T-084; both approval-prompt forms in C001-T-106; both trust-prompt forms in C001-T-086; exit `<F>` in C001-T-087; exits 130 and 143 in C001-T-088 — each in a closure that holds its parts. The seven `@unix` scenarios are gated in each Targets row and "Done when". The probe needs C001-T-081 outside the closure (CR-54).
2. **No scenario lost or doubled (pass).** C001-T-081 17 → 15, C001-T-084 16 → 17, C001-T-085 15 → 16, C001-T-087 26 → 28 (74 → 76 entries); the two extra entries are C001-TS-1215 and C001-TS-1223, split by step and counted once both parts pass (`60-test-plan.md:219`). TR-08 1012 of 1012. No estimate changes.
3. **The files agree (pass, except CR-55).**
4. **The probe is feasible in C001-T-083 (partly).** Feasible on the binary as built; part (a) relies on C001-T-081 outside the closure (CR-54), and against the harness as built its answer is foregone and does not reach C001-T-084, C001-T-085 or C001-T-088 (CR-53).
5. **C001-TS-1331 gated `#[cfg(unix)]` (pass, as planned).** The code still carries `#[cfg_attr(windows, ignore = "D-044: …")]` (`crates/oxigent-it/tests/cli_terminal.rs:44-47`) until C001-T-083 resumes.
6. **C001-T-081 accepted as built (pass).** e48a65e holds the 15 entries; the C001-TS-1215 test asserts `F = 1` (`cli_json.rs:25`, `:127`), which C001-T-087 sets to its mapping (Q-ts1215exit-01); the compaction order fix touches `crates/oxigent-core/src/session/mod.rs` and `crates/oxigent-core/tests/compaction.rs`.
7. **The spec critic's Downstream list (pass).**
8. **Critical path of 40.5 days (pass, recomputed).** The calendar and the 190 person-days do not change. TR-11 acyclic.
9. **CR-49 to CR-52 (all verified; status lines in their section).**
10. **Not raised.** Edge notation (both directions used before, meaning stated in words); C001-DOD-026 task set in the hand-off (a superset, both necessary); no separate tag for the compaction order fix (Q-compactorder-01 governs); "test-only" for the C001-T-083 seams; older 39.5-day numbers in earlier work-breakdown paragraphs (superseded by `:783-787`); C001-RISK-033 back-references (the plan does not keep both directions elsewhere either).

### Rubric

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; `implements` unchanged in every task of the set |
| plan | P2 Each task has targets, verification and done-checks | CR-53, CR-54; otherwise each moved entry and each check (5) part has a Targets row, a step, a Verification line and a "Done when" item |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: one edge C001-T-081 → C001-T-084 inside C001-M-06; TR-11 acyclic; 40.5 days recomputed |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 1012 / 1012 |
| plan | P5 Risks cover the hotspots touched | CR-53; otherwise C001-RISK-031 and C001-RISK-033 hold |
| plan | P6 Rollout and rollback stated | pass: `75-rollout.md:111-128` |
| plan | P7 ADRs for every remaining technical decision | pass: no new crate or mechanism; the ConPTY fact may go under C001-ADR-011 "Consequences" |
| brief | 1–9 | as in "Brief-specific checks" |

### Why no further findings

- **Plan rubric.** Every moved scenario, step and check (5) part was checked against the closure of its new task; only the probe falls outside (CR-54). The four `verified_by` lists were counted against the sizes, the C001-TC-083 row, §11 item 75 and §6; the critical path was recomputed. The C001-NFR-011 method's runs are each assigned. C001-RISK-031 and C001-RISK-033 were read against the tasks that cite them, and the alpha.6 rollout section against Q-compactorder-01 and D-044. The only gap in the test design is CR-53.
- **Brief checks.** The D-043 moves and the D-044 parts were followed through every file that names them; the T-081 build was checked in e48a65e; each Downstream item maps to a plan line; each fix of CR-49 to CR-52 was re-read at the cited lines and in the code.

### G3 readiness

This supersedes the "G3 readiness" of the D-042 section.
- **Blockers:** none.
- **Major:** CR-53. Fix it before G3. It names one way to capture standard output for runs with a terminal, which C001-T-083 or C001-T-084 builds as test code, and widens the probe's outcome rule and C001-RISK-033. No edge; the planner confirms the estimates hold.
- **Minors:** CR-54 and CR-55 are plan-text edits with no edge and no estimate change.
- **At the approval, P-01 sees:**
  - The critical path grows from 39.5 to 40.5 days in the dependency view: C001-T-081 now precedes C001-T-084. The calendar, the sum of 190 person-days, does not change.
  - C001-T-087 holds 28 entries and one Windows unit check, above the split threshold of 24, and stays one L task under C001-RISK-031 (Q-t087size-02). An overrun there delays C001-M-07.
  - On Windows, C001-REQ-1248 has unit-level evidence only (C001-DOD-037, spread over six tasks); as C001-RISK-033 states, a call site missing in the binary would go unseen there.
  - `v0.1.0-alpha.6` reverses the compaction order shipped in `v0.1.0-alpha.5`, named in its CHANGELOG (Q-compactorder-01).
  - C001-T-081 is reported `done` as built at G3, and D-043 closes then. D-044 closes when C001-T-083 is done. The ConPTY probe can raise a defect that P-01 decides before C001-T-087 and C001-T-106 start, and also before C001-T-084 once CR-53 is fixed.

**Reviewed set of the D-043 and D-044 follow-ups re-review (2026-12-05).** The frontmatter now holds the set of the D-045 follow-ups re-review, so this set is reproduced here: [C001-T-081, C001-T-083, C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-T-088, C001-T-106, C001-T-077, C001-T-079, C001-T-082, C001-TC-080, C001-TC-081, C001-TC-083, C001-TC-084, C001-TC-085, C001-TS-1205, C001-TS-1208, C001-TS-1209, C001-TS-1210, C001-TS-1215, C001-TS-1216, C001-TS-1219, C001-TS-1223, C001-TS-1224, C001-TS-1258, C001-TS-1290, C001-TS-1301, C001-TS-1302, C001-TS-1306, C001-TS-1320, C001-TS-1321, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1331, C001-TS-1332, C001-TS-1333, C001-AC-1206.1, C001-AC-1208.1, C001-AC-1239.1, C001-AC-1242.1, C001-AC-1248.1, C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-REQ-1209, C001-REQ-1231, C001-REQ-1232, C001-REQ-1239, C001-REQ-1242, C001-REQ-1244, C001-REQ-1248, C001-NFR-011, C001-DOD-012, C001-DOD-026, C001-DOD-037, C001-IF-004, C001-IF-005, C001-IF-006, C001-ADR-011, C001-COMP-015, C001-M-06, C001-RISK-016, C001-RISK-031, C001-RISK-033, C001-RB-001]

## Revision re-review — D-042 (2026-12-05)

### Scope and checks

**Scope.** Focused re-review of the 20-plan revision for defect D-042 (`change.md:57`; Gate log row "Revise" of 2026-12-05, `change.md:97`). P-01's answers in 20-plan questions-log Round 8 (Q-t079placement-01: move all six; Q-connectorrecords-01: the proxy request count) and Round 9 (Q-t087size-01: keep one L task) are taken as final. The changes are in the working tree (`git diff --stat`: 11 files, 310 insertions, 45 deletions; `80-traceability.md` and `trace.json` are generated):
- C001-T-079: `verified_by` (24 to 19 entries); the bullets "Scenarios moved out", "Connector fact" and "Size"; the `cli_single_turn.rs` Targets row; "Done when". Its status `blocked` and its report note came with 0f48f09.
- C001-T-081 and C001-T-084: `verified_by`, a "Moved from C001-T-079" bullet, "Size", a Targets row, a step and a Verification line; C001-T-084 also its `cli_conversation.rs` row.
- C001-T-087: `verified_by` (23 to 26 entries), `risk_refs` (C001-RISK-031), the bullets "Moved from C001-T-079" and "Size", Targets, step 7, Verification, "Done when".
- `60-test-plan.md`: §4.6 rows C001-TC-080 and C001-TC-081, the §8 row of C001-T-079, two §8 sentences (`:463-465`, `:476-478`), the C001-M-06 exit and §11 item 74.
- `handoff.md` (the D-042 rule with its state, the C001-M-06 gate), `10-strategy.md` §6 (the D-042 paragraph), `70-risks.md` (C001-RISK-031) and `questions-log.md` (Rounds 8 and 9).

The review also covers the IDs linked to these changes: every scenario that D-042 moves or keeps in C001-T-079, with its requirement and criterion; C001-TC-079 and C001-TS-1259 (the plan's precedent for the denial list); C001-T-082 (named in the resume record); C001-T-134 and C001-T-135 (named in C001-RISK-031). The set is in the frontmatter. The set of the D-038 to D-041 re-review is reproduced at the end of its section. To keep this file short, the sections before that one stay unchanged in git at 67d9bc7 (last section, "Earlier reviews"); their statuses are in the table below. CR-44 to CR-48 are re-verified (status lines in their section).

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info (before this report was written).
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1012 of 1012 TS mapped); 4 open items.
- `git diff` of the changed plan files; `git log` with dates; `git show --stat` of 9c15103, 3cad978, 6a9379a and 0f48f09; `git show 0f48f09` of C001-T-079 and `change.md`.
- Read in full: C001-T-079, C001-T-081, C001-T-084, C001-T-087, C001-T-134; in `60-test-plan.md` the head (`:10-23`), the rows C001-TC-079 to C001-TC-081 (`:215-217`), the §5 tag row (`:254`), §8 (`:325-478`, `:503-504`) and §11 item 74 (`:1559-1577`); `handoff.md:126-250`; `10-strategy.md:86-103` and `:336-463`; `70-risks.md:49-50`; `questions-log.md:252-290`; `00-index.md`.
- Spec text (data): CAP-12 `acceptance.md:11-205`, `:988-1128` and `:1152-1226`; `oxigent-cli.md:293-319` ("Output"); CAP-12 `requirements.md:360-380`; CAP-07 `requirements.md:46`; C001-ADR-009 point 6 (`20-decisions/ADR-009-webfetch-networking.md:112-122`); the defects in `change.md`.
- Code (data, read-only): `crates/oxigent-it/tests/cli_single_turn.rs` at HEAD (the tests of C001-TS-1209, C001-TS-1210, C001-TS-1306, C001-TS-1322 and C001-TS-1323); `.github/workflows/ci.yml:61-160`; `scripts/ci/run_filtered_tests.py`.
- **Not verifiable here:** draft pull request #11 and CI run 47507427879 (no `gh` among the allowed commands). `git log` shows `origin/c001-m-06-cli` at 0f48f09.

### Status of the earlier findings

| Finding | Status |
|---|---|
| CR-1 to CR-21 | resolved, as recorded in the review of 2026-12-02 (reviews at cd6d6a7) |
| CR-22 to CR-27 | resolved before the G3 approval of 2026-12-02, as recorded in the D-014 / D-015 re-review |
| CR-28 to CR-35 | open as recorded in their sections at 67d9bc7; the later re-reviews kept that status without re-checking, and so does this one (outside the D-042 set) |
| CR-36 to CR-43 | verified 2026-12-05 by the D-038 to D-041 re-review |
| CR-44 to CR-48 | verified 2026-12-05 by this re-review (status lines in their section) |

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 1 | 3 |

| Finding | Severity | Owner |
|---|---|---|
| CR-49 | major | planner; test designer (P-01 if the tool-result reading is preferred, Q-clidenials-01) |
| CR-50 | minor | planner; test designer |
| CR-51 | minor | planner |
| CR-52 | minor | planner |

### CR-49 — C001-TS-1209 and C001-TS-1210 stay in C001-T-079, but their Then steps read the result's denial list, which only the `json` formats of C001-T-081 show; the tests as built read error tool results instead
- **Severity:** major
- **Refs:** C001-T-079, C001-T-081, C001-TC-080, C001-TS-1209, C001-TS-1210, C001-REQ-1204, C001-AC-1204.1
- **Evidence:**
  - The steps: "And the result lists no permission denial" (C001-TS-1209) — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:142`; "And the result lists one permission denial for "Bash"" (C001-TS-1210) — `:161`. Both runs are "without a terminal" and have no output-format flag (`:140`, `:159`).
  - The text format shows no denial: "`text` (default): for each turn whose result has `is_error` false, the `result` text followed by a newline (C001-REQ-1202)." — `10-spec/50-interfaces/oxigent-cli.md:295-296`.
  - The plan moved C001-TS-1259 out of C001-T-078 for this very step: it "reads the denial list of the result, which only the `json` format shows (C001-IF-004 "Output")", and "this task is the first whose closure has the user settings file (C001-T-079) and the `json` result" — `20-plan/50-tasks/T-081-cli-json-output.md:29`. Its Then is "the Bash call is denied and the result lists one permission denial for "Bash"" (`acceptance.md:1079`), the same as that of C001-TS-1210. C001-TC-079 uses "`--output-format json` to read the denial list (C001-TS-1258, C001-TS-1259)" — `60-test-plan.md:215`.
  - C001-T-079 keeps both: "verified_by: [C001-TS-1201, C001-TS-1202, C001-TS-1204, C001-TS-1206, C001-TS-1207, C001-TS-1209, C001-TS-1210, …]" — `T-079-cli-single-turn.md:12`. Its D-042 bullet names only the six (`:32`), and the C001-TC-080 row records no reading other than the connector fact (`60-test-plan.md:216`).
  - The tests as built (data): the C001-TS-1209 test fails a row when "if !made || results.iter().any(is_error) || r.out.exit.code != Some(0) {" (`crates/oxigent-it/tests/cli_single_turn.rs:297`); the C001-TS-1210 test asserts "is_error(&results[0])," with the message "the Bash call is denied: {results:?}" on the tool results of the mock's requests (`:325-330`). Neither reads `permission_denials`.
  - The hand-off: "It was reported `blocked` on D-042 (0f48f09) and is reported `done` as built once this revision is approved (G3), with no code change." — `handoff.md:211-212`.
- **Why it matters:** Under the placement rule ("A scenario runs in a test case, or an extension, of the first task whose `depends_on` closure has every part its steps need", `60-test-plan.md:18-19`) and the C001-TS-1259 precedent, both scenarios need C001-T-081, which is outside the closure of C001-T-079. So D-042 is incomplete. If C001-T-079 is reported done as built, TR-08 counts two scenarios whose denial-list step no test asserts at the CLI level. An error tool result does not show that the result lists a denial (a failed `touch` would also give one), and no later task plans that check. Q-connectorrecords-01 shows that P-01 decides when a test asserts a substitute for a Then step; this substitute has no such decision.
- **Suggested fix:** Recommended, following the placement rule: move C001-TS-1209 and C001-TS-1210 to C001-T-081 as its extension of C001-TC-080. The tests already written stay and add `--output-format json`, an empty `permission_denials` in each row of C001-TS-1209, one entry naming `Bash` in C001-TS-1210, and the record validated against C001-IF-005. Edit C001-T-079 (`verified_by`, the D-042 bullet, "Size" at 17), C001-T-081 (`verified_by`, its `cli_single_turn.rs` row, step 5, "Size" at 17, still L), the C001-TC-080 Task column, the §8 row of C001-T-079, §11 item 74 and the hand-off state. Otherwise, P-01 accepts the tool-result reading as for Q-connectorrecords-01, and the C001-TC-080 row and the C001-T-079 report record it (question Q-clidenials-01 in the hand-back).
- **Status:** resolved at the 2026-12-05 D-043 re-review; fixed 2026-12-05 (Q-clidenials-01, Round 10: "Move both to T-081 (Recommended)") by the planner and the test designer; verified: C001-T-079 lists 17 entries without C001-TS-1209 and C001-TS-1210 (`T-079-cli-single-turn.md:12`, `:32`); C001-T-081 lists both (`T-081-cli-json-output.md:12`) with its bullet (`:31`), `cli_single_turn.rs` Targets row (`:52`), step 5 (`:64`) and "Done when" (`:74`); the C001-TC-080 Task and Data columns, the §8 row of C001-T-079, the C001-M-06 exit and §11 item 74 name the move (`60-test-plan.md:216`, `:467`, `:534`, `:1599-1604`), as do the hand-off D-042 rule (`handoff.md:197-199`) and `10-strategy.md:462-464`; e48a65e reads `permission_denials` in both tests (`crates/oxigent-it/tests/cli_single_turn.rs:298`, `:350`). C001-T-081 holds 15 entries since D-043

### CR-50 — The C001-TS-1306 test that C001-T-079 built is not in the `nogitbash_` group, so it runs in the `test` job with Git for Windows instead of `win-nogb`, as C001-TC-081 and §5 require; C001-T-087 names a `nogitbash_` test that does not exist
- **Severity:** minor
- **Refs:** C001-TC-081, C001-TS-1306, C001-T-079, C001-T-087, C001-M-06
- **Evidence:**
  - §5: "| `@windows-no-gitbash` | C001-TS-0538, C001-TS-0541, C001-TS-0543, C001-TS-0545, C001-TS-1306, one block of C001-TS-0546 | `#[cfg(windows)]`, test names prefixed `nogitbash_`; run only in `win-nogb` (`cargo test -- nogitbash_`)." — `60-test-plan.md:254`. C001-TC-081 names "`crates/oxigent-it/tests/cli_single_turn.rs` (`nogitbash_` group)" and "`win-nogb`, `mock-api`" (`:217`); C001-T-079 targets "`windows-no-gitbash` cases in that job" (`T-079-cli-single-turn.md:44`).
  - C001-T-087: "the warning step of C001-TS-1306 added to its `nogitbash_` test (`win-nogb`)" — `T-087-cli-sessions-exit-codes.md:48`; "Done when": "for C001-TS-1306 the start-up warning step, on `win-nogb`" (`:73`); §11 item 74: "the C001-TS-1306 step in the `nogitbash_` group (`#[cfg(windows)]`, run in `win-nogb`, §5)" (`60-test-plan.md:1573-1574`).
  - As built (data): the test is "async fn cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result() {" inside "mod windows {" (`crates/oxigent-it/tests/cli_single_turn.rs:527`, `:420`). In `crates/oxigent-it/tests/`, only `system_prompt.rs` contains "nogitbash". The `win-nogb` job runs "python scripts/ci/run_filtered_tests.py nogitbash_ --workspace" (`.github/workflows/ci.yml:160`), and that script passes the name filter to `cargo test` (`cmd = ["cargo", "test", *extra, "--", name_filter]`, `scripts/ci/run_filtered_tests.py:27`). The Windows leg of `test` runs every test on an image that "ships Git for Windows" (`ci.yml:67`, `:112`).
  - The resume record: "its 19 scenarios pass on the three platforms (C001-TS-1306 by its tool-result step)" and "reported `done` as built …, with no code change" — `handoff.md:210-212`. The C001-M-06 exit: "C001-TC-081 in `win-nogb` with its C001-T-087 extension" — `60-test-plan.md:504`.
- **Why it matters:** The test as named cannot meet the C001-M-06 exit, because `win-nogb` never runs it. C001-T-087 sends its implementer to a test that does not exist. If the warning step is added to the `mod windows` test, C001-TC-081 stays outside `win-nogb` for good. The rename is a code change, which contradicts "with no code change".
- **Suggested fix:** Name the rename of the test to the `nogitbash_` prefix (`#[cfg(windows)]` kept). Put it either in the C001-T-079 resume record (hand-off state: "reported `done` once the C001-TS-1306 test carries the `nogitbash_` prefix"), or as the first part of C001-T-087 step 7 and its `cli_single_turn.rs` Targets row. The C001-TC-081 row and §5 stay as they are.
- **Status:** resolved at the 2026-12-05 D-043 re-review; fixed 2026-12-05 by the planner and the test designer; verified: C001-T-079 Intent, step 5, Verification and "Done when" name the rename (`T-079-cli-single-turn.md:33`, `:58`, `:64`, `:69`); the test as built is `nogitbash_cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result` (`crates/oxigent-it/tests/cli_single_turn.rs:585`, c02ac3d), and C001-T-079 is `done` with the report "TS-1306 test renamed nogitbash_ (CR-50) and passes in win-nogb" (`T-079…:8`, `:16`); C001-T-087 points to the renamed test (`T-087-cli-sessions-exit-codes.md:36`, `:57`, `:72`); the C001-TC-081 row and the §5 `@windows-no-gitbash` row agree (`60-test-plan.md:217`, `:254`); the hand-off resume record no longer says "with no code change" (`handoff.md:206-210`). The `win-nogb` run is not verifiable here (no `gh`)

### CR-51 — The extension of C001-RISK-031 to C001-T-087 is appended to a description, trigger and status that describe the Bash-defect tasks of C001-M-05, and that status is out of date
- **Severity:** minor
- **Refs:** C001-RISK-031, C001-T-087, C001-T-134, C001-T-135, C001-M-06
- **Evidence:**
  - The description begins "The Bash defect work before C001-M-06 outgrows its estimate:" and states "An overrun delays C001-M-06 day for day under serial milestones." Its new last sentence is "In C001-M-06, P-01 kept C001-T-087 as one L task at 26 scenario entries under the same rule (Q-t087size-01, 20-plan questions-log Round 9; D-042)" — `70-risks.md:49`. An overrun of C001-T-087 delays C001-M-07.
  - The trigger: "C001-T-134, C001-T-135 or C001-T-087 in progress for more than 2 working days; a confirmation run shows …; or a new Bash-analysis defect is raised during either task". The owner: "implementer of C001-T-134" (`:49`).
  - The status in the same cell: "C001-T-134 has been in progress since 2026-12-04 at 17:37, its last commit (124258d) is from 2026-12-05 at 00:17, and it has used less than one of its 2 days. … what remains is the Windows session query with the D-038 parsing" (`:49`). But C001-T-134 has "status: done" with report commit 1e3b0b2 (`T-134-bash-path-resolution-and-matching.md:8`, `:16`), and `git log` shows 246c109 "CHG-001: C001-T-134 done (1e3b0b2)", caffffa "CHG-001: C001-T-135 done (377c966)" and 2a54fed "CHG-001: close D-021, D-022, D-026, D-029, D-033 to D-035, D-038 to D-041". The only open defect in `change.md` is D-042.
  - §6 still names two tasks: "an overrun of C001-T-134 or C001-T-135 adds too (C001-RISK-031)" — `10-strategy.md:344`.
- **Why it matters:** The overrun rule itself fits C001-T-087: the mitigation names "C001-M-06 for C001-T-087", and the task restates the rule (`T-087…:37`). But the row's status says the Bash work is still running, and its consequence names the wrong milestone. At G3, P-01 judges the risk of C001-T-087 from this row. The calendar note of §6 leaves out the only task that still runs under the rule.
- **Suggested fix:** In C001-RISK-031: replace the status with the outcome (C001-T-134 done in 1e3b0b2 and C001-T-135 in 377c966, each within its 2 days, the split rule not used, D-012 to D-041 closed); add "an overrun of C001-T-087 delays C001-M-07"; write "during C001-T-134 or C001-T-135" in the trigger and "implementer of the task" as owner. In `10-strategy.md:344`, add C001-T-087.
- **Status:** resolved at the 2026-12-05 D-043 re-review; fixed 2026-12-05 by the planner; verified: C001-RISK-031 gives the outcome of C001-T-134 (1e3b0b2) and C001-T-135 (377c966), the unused split rule, D-012 to D-041 closed in 2a54fed, "an overrun of C001-T-087 delays C001-M-07", the trigger "during C001-T-134 or C001-T-135" and the owner "implementer of the task" (`70-risks.md:49`); `10-strategy.md:344` names C001-T-087; the D-043 revision extends the same cell to 28 entries and Q-t087size-02

### CR-52 — Records lag D-042: the C001-M-06 exit of `10-strategy.md` §3 names no extension of C001-TC-080 or C001-TC-081, the index stops at Round 7, and the hand-off keeps a second, older state that says C001-T-134 is in progress
- **Severity:** minor
- **Refs:** C001-M-06, C001-TC-080, C001-TC-081, C001-T-079, C001-T-134
- **Evidence:**
  - §3: "C001-TC-079, C001-TC-084 and C001-TC-085 with every extending task done, C001-TC-079 extended by C001-T-079, C001-T-081 and C001-T-087), …, C001-TC-081 in the job without Git Bash" — `10-strategy.md:102`. The other two exits name the D-042 extensions: "C001-TC-080 (C001-T-081, C001-T-084, C001-T-087) … C001-TC-081 in `win-nogb` with its C001-T-087 extension (the start-up warning step of C001-TS-1306), so it counts only with C001-T-087 done" (`60-test-plan.md:504`); "C001-TC-080 with its C001-T-081, C001-T-084 and C001-T-087 extensions and C001-TC-081 with its C001-T-087 extension, rule D-042" (`handoff.md:250`). The test plan holds that "`10-strategy.md` §3 and the hand-off gates name the same set (§11 item 42)" (`60-test-plan.md:329`).
  - The index: "[questions-log.md](questions-log.md): questions and P-01 answers of the plan phase (Rounds 1–7)." — `00-index.md:30`. Rounds 8 and 9 are new (`questions-log.md:252`, `:277`).
  - The hand-off has two states for 2026-12-05. The older one: "C001-T-134 is in progress." … "Once the Round 39 revision and this plan update are approved (G2 and G3), it resumes in this order" … "The task resumes from 124258d on branch `c001-m-05-sessions`." (`handoff.md:141-153`). The new one: "C001-T-079 is built (9c15103, 3cad978) on branch `c001-m-06-cli`" (`:209-210`). C001-T-134 is done (`T-134…:8`), and bb4325e merged `c001-m-05-sessions` into `main` with the tag `v0.1.0-alpha.5`.
- **Why it matters:** Hand-off rule 7 and the milestone gates send the reader to §3. Its general rule ("A test case meets the exit only when its extending tasks of that milestone are done", `10-strategy.md:89-90`) keeps the row from being wrong. But the row lists extending tasks for C001-TC-079 only, so a gate check against §3 can count C001-TC-080 and C001-TC-081 with C001-T-079 alone. The index sends readers to a questions log without the D-042 answers. The hand-off gives the implementer two states of the same day that contradict each other.
- **Suggested fix:**
  - `10-strategy.md:102`: add "C001-TC-080 extended by C001-T-081, C001-T-084 and C001-T-087, C001-TC-081 by C001-T-087".
  - `00-index.md:30`: "Rounds 1–9".
  - `handoff.md:139-153`: state that C001-T-133 to C001-T-135 are done, that D-012 to D-041 are closed and that `v0.1.0-alpha.5` is tagged; drop the sentences on resuming.
- **Status:** resolved at the 2026-12-05 D-043 re-review; fixed 2026-12-05 by the planner; verified: the C001-M-06 exit of `10-strategy.md` §3 names the C001-TC-080 and C001-TC-081 extensions (`10-strategy.md:102`); the hand-off C001-M-05 state names C001-T-133 to C001-T-135 done, the defects closed in 2a54fed, bb4325e merged and `v0.1.0-alpha.5` tagged, with the resume sentences removed (`handoff.md:139-145`); the index named Rounds 1–10 at the fix and names Rounds 1–11 now. It lags Round 12 of the D-043 revision, which is CR-55

### Brief-specific checks

1. **Each moved scenario runs in a task whose closure has its parts (pass; CR-49 for two scenarios that stayed).**

   | Scenario | Runs in | Parts its steps need | In the closure | Result |
   |---|---|---|---|---|
   | C001-TS-1203 | C001-T-081, extension of C001-TC-080 | two `json` results with session IDs (C001-REQ-1206, this task); single-turn run (C001-T-079); two processes at once (harness of C001-T-077) | this task; `depends_on: [C001-T-008, C001-T-079]` (`T-081…:9`), C001-T-077 through C001-T-079 | pass |
   | C001-TS-1205 | C001-T-084, extension of C001-TC-080, `pty` | line-based conversation with a terminal (C001-REQ-1209, this task); text renderer (C001-T-079) | this task; `depends_on: [C001-T-028, C001-T-079, C001-T-083]` (`T-084…:9`) | pass |
   | C001-TS-1208 | C001-T-084, same | conversation (this task); preset prompt (C001-REQ-1203, C001-T-079) | as above | pass |
   | C001-TS-1292 | C001-T-087, extension of C001-TC-080 | the report of an `is_error` result on standard error and `<F>` (C001-REQ-1231, C001-REQ-1232; steps 2 and 3); text format (C001-T-079); escaping (C001-T-082) | this task; `depends_on: [C001-T-069, C001-T-073, C001-T-079, C001-T-081, C001-T-082, C001-T-085]` (`T-087…:9`) | pass |
   | C001-TS-1211 | C001-T-087, extension of C001-TC-080 | warning sink (step 3); the skipped-file warning of the settings validation (C001-M-03, milestone entry) | as above | pass |
   | C001-TS-1306, tool-result step | C001-T-079, C001-TC-081 | the variable (C001-REQ-1241, this task); the shell-not-found result (C001-M-04, milestone entry) | yes | pass; test location in CR-50 |
   | C001-TS-1306, warning step | C001-T-087, extension of C001-TC-081 | warning sink (step 3); the start-up warning (C001-M-04) | yes | pass; test location in CR-50 |

   - No edge is needed: C001-T-081, C001-T-084 and C001-T-087 already depend on C001-T-079, as `60-test-plan.md:463-465` states. TR-11: acyclic.
   - The other 18 entries of C001-T-079, step by step: C001-TS-1212 and C001-TS-1213 write the missing-credential message that C001-T-079 step 3 builds (C001-REQ-1205) and 6a9379a routes through the writer of C001-T-082. C001-TS-1207 reads the request; C001-TS-1202, C001-TS-0811, C001-TS-1305 and C001-TS-1307 read tool results or files; C001-TS-1322 and C001-TS-1323 use the proxy reading; the four flag scenarios use exit 0 and the request. Only the denial-list steps of C001-TS-1209 and C001-TS-1210 fall outside the closure (CR-49).
2. **The lists agree; no scenario is lost or doubled (pass).**
   - C001-T-079 goes from 24 to 19 entries: C001-TS-1203, C001-TS-1205, C001-TS-1208, C001-TS-1211 and C001-TS-1292 leave, and C001-TS-1306 stays for its tool-result step (`T-079…:12`). C001-T-081 goes from 14 to 15 (`T-081…:12`), C001-T-084 from 14 to 16 (`T-084…:12`), C001-T-087 from 23 to 26 (`T-087…:12`). That is 75 entries before and 76 after.
   - C001-TS-1306 is listed by C001-T-079 and C001-T-087 by design. The plan does the same for C001-TS-0856 (C001-T-047, C001-T-053) and C001-TS-0908 (C001-T-067, C001-T-074).
   - The C001-TC-080 row keeps its 18 further scenarios, and its Task column names the three extensions (`60-test-plan.md:216`). The §8 row (`:448`), §11 item 74 (`:1559-1577`), the hand-off rule (`handoff.md:201-209`) and `10-strategy.md:455-460` name the same six moves, tasks and file. TR-08: 1012 / 1012.
   - The sizes match the lists: 19, 15, 16 and 26 entries (`T-079…:34`, `T-081…:31`, `T-084…:32`, `T-087…:37`, `10-strategy.md:457-458`). No estimate changes: 190 person-days.
3. **The C001-TS-1306 split (pass on owners and steps; CR-50 for the test location).** The tool-result step is in C001-T-079 and C001-TC-081, and the warning step is in the C001-T-087 extension of C001-TC-081, in all these places: `T-079…:32`, `:65`; `T-087…:36`, `:48`, `:62`, `:73`; `60-test-plan.md:217`, `:448`, `:504`, `:1571-1574`; `handoff.md:204-205`, `:208-209`, `:250`. Not raised: option 1 of Q-t079placement-01 reads "as extensions of C001-TC-080" for all six (`questions-log.md:260`). The plan puts the C001-TS-1306 step in C001-TC-081, the test case that holds C001-TS-1306 in §4.6, in the same file. Nothing else in the answer changes.
4. **The C001-M-06 exit and gate rows (CR-52).** `60-test-plan.md:504` and `handoff.md:250` agree; `10-strategy.md:102` lags.
5. **C001-RISK-031 for C001-T-087 (CR-51).** The rule fits the task. C001-T-087 lists the risk (`T-087…:14`) and restates the rule (`:37`); the mitigation names its milestone and the trigger names it (`70-risks.md:49`). Q-t087size-01 is recorded in the task, in `10-strategy.md:458-460` and in the risk. The description, trigger wording and status are CR-51.
6. **The resume record of C001-T-079 (pass on the commits; CR-49 and CR-50 contradict "with no code change").**
   - `git log`: 9c15103 (2026-12-05 10:51) "C001-T-079: CLI single-turn run, text output, settings layers and environment variables" and 3cad978 (11:03) "C001-T-079: TS-1207 compares the stated working directory in canonical form" are on `c001-m-06-cli`, whose head and `origin/c001-m-06-cli` are 0f48f09 "CHG-001: C001-T-082 done (6a9379a); C001-T-079 blocked on D-042". 0f48f09 sets C001-T-079 to `blocked` with the D-042 note and the plan phase to `in-revision`.
   - The report of C001-T-082 names 6a9379a (`T-082-cli-stderr-escaping.md:16`).
   - The message of 9c15103 lists the scenarios built ("1306 (tool result part)") and says "TS-1203, 1205, 1208, 1211, 1292 and the warning of TS-1306 wait for D-042". The report note's "the other 18 scenarios" (`T-079…:16`) and the C001-TS-1306 step make the 19 of the hand-off (`handoff.md:210-211`).
   - The hand-off continues with C001-T-080, the next task in its list (`handoff.md:363-364`). Pull request #11 is not verifiable here.
7. **The connector reading (pass).** The C001-TC-080 note (no route for `docs.example.test` on the proxy rows, a route on the direct rows and in C001-TS-1323, proxy count 1 or 0, `page-1` in the secondary request) matches the tests as built (`cli_single_turn.rs:669-689`, `:694-708`). The tests also check that the page server saw one request. C001-ADR-009 point 6 is unchanged: "reads `OXIGENT_TEST_CONNECTOR` once, naming a JSON table" (`ADR-009-webfetch-networking.md:118`).
8. **Not raised.**
   - "Six scenarios left C001-T-079" (`handoff.md:202`) and "moves six C001-T-079 scenarios" (`10-strategy.md:456`) count five whole scenarios and one step. The same sentences name the step that stays, the counts give 19, and the wording is that of Q-t079placement-01.
   - C001-RISK-032 still quotes the estimate of 0.05 s, while the C001-T-134 report holds the measured times; C001-RISK-029 still says the defects "stay open into the CLI milestone". Both are outside the D-042 set.

### Rubric

The rows apply to the set in the frontmatter.

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; `implements` is unchanged, and the requirements of the moved scenarios (C001-REQ-1201 to C001-REQ-1204) stay with C001-T-079, which builds them |
| plan | P2 Each task has targets, verification and done-checks | CR-50; otherwise each moved scenario has a Targets row, a step and a Verification line in its new task (`T-081…:42`, `:54`, `:60`; `T-084…:42`, `:55`, `:61`; `T-087…:48`, `:62`, `:69`) |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: no edge changed; TR-11 acyclic; each moved scenario has its parts in its closure (check 1); C001-T-081 stays off the critical path |
| plan | P4 Every scenario maps to a planned test | CR-49; TR-08 1012 / 1012; the §3 exit record is CR-52 |
| plan | P5 Risks cover the hotspots touched | CR-51; otherwise C001-T-087 carries C001-RISK-031 for its size |
| plan | P6 Rollout and rollback stated | n/a: D-042 changes no behaviour of the binary and no tag; `75-rollout.md` is unchanged |
| plan | P7 ADRs for every remaining technical decision | pass: Q-connectorrecords-01 leaves C001-ADR-009 point 6 unchanged, and the harness matches it (check 7); no new crate |
| brief | 1 Moved scenarios in a closure with their parts | pass; CR-49 for two scenarios that stayed |
| brief | 2 Lists agree, none lost or doubled | pass |
| brief | 3 C001-TS-1306 split | pass on owners and steps; CR-50 for the test location |
| brief | 4 C001-M-06 exit and gate rows | CR-52 |
| brief | 5 C001-RISK-031 for C001-T-087 | CR-51 |
| brief | 6 Resume record of C001-T-079 | pass on the commits; CR-49 and CR-50 against "with no code change"; pull request #11 not verifiable |
| brief | 7 CR-44 to CR-48 | all verified (status lines) |

The ideation, stories, requirements, NFR, acceptance, domain, DoD and index rubrics apply to the earlier phases, not to this plan re-review.

### Why no further findings

**Plan rubric.** I checked every scenario that D-042 moves against the closure of its new task (check 1), and every remaining entry of C001-T-079 step by step against its own closure. Only the denial-list steps of CR-49 fall outside. The counts of all four lists, the C001-TC-080 and C001-TC-081 rows, the §8 row, §11 item 74 and the sizes agree (check 2). No edge or estimate changes, and TR-11 stays acyclic. The exception to the split threshold for C001-T-087 is P-01's answer (Q-t087size-01). The hand-off order stays valid. The Q-connectorrecords-01 reading matches the code and C001-ADR-009. P6 does not apply: the revision changes no behaviour and no tag.

**Brief checks.** I followed the C001-TS-1306 split through every file that names it (check 3), compared the three C001-M-06 exits (CR-52), and read C001-RISK-031 against C001-T-087 and its sizing answer (CR-51). I verified the resume record against `git log`, the commit messages and the report of C001-T-082 (check 6). I re-read each fix of CR-44 to CR-48 at the cited lines (status lines in their section). Apart from the four findings, the remaining differences are wording I would phrase differently or records outside the D-042 set (check 8).

### G3 readiness

- **Blockers:** none.
- **Major:** CR-49. Fix it before G3: it decides whether C001-T-079 can be reported `done` as built. The recommended move changes two lists and one test case extension, with no estimate or edge change.
- **Minors:** fix CR-50 before C001-T-079 is reported `done`, or name the rename in C001-T-087 step 7. CR-51 and CR-52 are plan-text edits. None of them changes an estimate or an edge.
- **At the approval, P-01 sees:**
  - C001-T-087 holds 26 entries, above the split threshold of 24, and stays one L task under the overrun rule of C001-RISK-031 (Q-t087size-01). An overrun there delays C001-M-07 (CR-51).
  - No estimate changes: 190 person-days, about 188 working days.
  - C001-T-079 has been built and `blocked` since 0f48f09. Every later C001-M-06 task except C001-T-082, which is done, depends on it, so each day until G3 adds to the calendar.
  - C001-TS-1322 and C001-TS-1323 check the connector fact through the proxy count (Q-connectorrecords-01). CR-49 asks for the same kind of decision for two denial-list steps, unless they move to C001-T-081.

**Reviewed set of the D-042 re-review (2026-12-05).** The frontmatter now holds the set of the D-043 and D-044 follow-ups re-review, so this set is reproduced here: [C001-T-079, C001-T-081, C001-T-084, C001-T-087, C001-T-082, C001-T-134, C001-T-135, C001-TC-079, C001-TC-080, C001-TC-081, C001-TS-1203, C001-TS-1205, C001-TS-1208, C001-TS-1211, C001-TS-1292, C001-TS-1306, C001-TS-1201, C001-TS-1202, C001-TS-1204, C001-TS-1206, C001-TS-1207, C001-TS-1209, C001-TS-1210, C001-TS-1212, C001-TS-1213, C001-TS-0811, C001-TS-1305, C001-TS-1307, C001-TS-1322, C001-TS-1323, C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261, C001-TS-1259, C001-AC-1201.1, C001-AC-1202.1, C001-AC-1203.1, C001-AC-1204.1, C001-AC-1241.1, C001-AC-1247.1, C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1206, C001-REQ-1209, C001-REQ-1230, C001-REQ-1231, C001-REQ-1232, C001-REQ-1241, C001-REQ-1247, C001-IF-004, C001-ADR-009, C001-COMP-015, C001-M-06, C001-RISK-031]

## Revision re-review — plan update for D-038 to D-041 (2026-12-05)

### Scope and checks

**Scope.** Focused re-review of the 20-plan changes made after G2 was approved again on 2026-12-05 (commit 2ba3b31, which closed 10-spec questions-log Round 39: Q-mountparse-01, Q-casenesting-01 and Q-ts07518rows-01, with D-039 a wording change only). The changes were committed with 2ba3b31 or sit in the working tree:
- C001-T-134: its status; the "Status" and "Size after Round 39" bullets; Targets; preconditions; the remaining steps 10, 3, 2, 12 and 13; "Done when". `verified_by` adds C001-TS-07545 and `risk_refs` adds C001-RISK-032.
- `70-risks.md`: C001-RISK-032 is new; C001-RISK-029 and C001-RISK-031 are updated.
- `handoff.md`: "Schema copies", the Bash-defects rule (state on 2026-12-05, rules 1, 2 and 7) and the C001-M-05 gate.
- `60-test-plan.md`: the §1 counts, C001-TC-109, C001-TC-110 and C001-TC-113, the CAP-07 platform-tag row, the C001-M-07 exit, §11 item 73, and the §12 prose and row.
- `10-strategy.md`: the §4.5 prose and its Round 39 row, and §6.

C001-T-133 changes only its status and report (done in 44b19d0). The review also covers the IDs linked to these changes; the set is in the frontmatter. CR-36 to CR-43 are re-verified (status lines in their section). P-01's Round 39 answers are taken as final. Known and not reported: "23 whole scenarios" in the description of C001-RISK-031.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1012 of 1012 TS mapped); 4 open items.
- `git diff --stat ad8e7e2 -- 20-plan`: 7 files, 132 insertions, 61 deletions (`80-traceability.md` is generated). `git diff --stat` of the working tree: `10-strategy.md` and the T-134 "Size" bullet.
- Code state (data, read-only git): `git show --stat` of 22615f0, 0e311e5, 081be51 and 124258d; `git show 124258d -- .github/workflows/ci.yml`; `git log` with dates; `git status --short`; `crates/oxigent-core/tests/bash_readonly_eval.rs` at HEAD.
- Read in full: C001-T-134 and C001-T-135; the diffs above; `handoff.md:124-187` and `:232`; `10-strategy.md:98-103`, `:241-266` and `:336-455`; `00-index.md:20-34`; `75-rollout.md:72-91`.
- Spec text (data): `permission-rules.md` §4.1 (`:101-167`), §4.2 (`:169-300`), §5 "Words the shell evaluates" (`:910-979`) and §8 (`:1192-1390`); CAP-07 `acceptance.md:820-929`, `:1694-1955` and `:2955-2973`; `questions-log.md:1089-1124`; `nfr.md:112-120`; the defects in `change.md:15-56`.
- **Not verifiable here:** how the Git for Windows of the `windows-latest` image writes `/proc/mounts` and mounts `/tmp` (D-038 was seen in a local `win-gb` run, `change.md:53`); the parse time of 8 nested `case` commands.

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 5 |

| Finding | Severity | Owner |
|---|---|---|
| CR-44 | minor | planner |
| CR-45 | minor | planner; test designer |
| CR-46 | minor | test designer; planner |
| CR-47 | minor | planner |
| CR-48 | minor | planner; test designer |

### CR-44 — The resume record of C001-T-134 misses commit 124258d: step 12 is listed as remaining though done, the "uncommitted changes" do not exist, and the overrun judgement rests on "three commits within the hour"
- **Severity:** minor
- **Refs:** C001-T-134, C001-RISK-031, C001-TC-110, C001-TC-113, C001-M-05
- **Evidence:**
  - The task file names no commit for D-022 and lists step 12 as remaining: "D-022 is done on Linux and macOS. Remaining, in this order: …; then steps 12 and 13." — `20-plan/50-tasks/T-134-bash-path-resolution-and-matching.md:34`. And: "12. Add the release-build step to the `test` job (remaining: none of the three commits above changes `.github/workflows/ci.yml`)." — `T-134…:110`.
  - Commit 124258d is "C001-T-134: D-022 the shell session's HOME for a leading ~ of Bash path words; CI release step for bash_nesting", dated 2026-12-05 00:17, before the G2 commit 2ba3b31 at 00:34 (data from `git show 124258d`). It changes `.github/workflows/ci.yml | 2 +`, adding "name: Bash nesting bound in a release build (C001-TC-110, C001-T-134; defect D-031)" and "run: cargo test --release -p oxigent-core --test bash_nesting". It also adds "TC-113 tilde rows (TS-07538 to TS-07541; Windows blocks wait for D-021/D-038)" (`crates/oxigent-it/tests/bash_shell_paths.rs | 372 +++`), and changes `start.rs`, `redirect.rs`, `readonly.rs`, `model.rs` and `engine.rs`.
  - Step 2 records only "Done for C001-TC-109 to C001-TC-112 (0e311e5)" (`T-134…:90`). The Targets rows of `start.rs` and the tilde part of `redirect.rs` (`:62`, `:58`) are not marked done.
  - "The implementer's uncommitted changes on branch `c001-m-05-sessions` stay theirs; the task resumes from them." — `T-134…:77`; "The uncommitted changes in the working tree of branch `c001-m-05-sessions` belong to the implementer of C001-T-134; leave them to that implementer." — `handoff.md:151-152`. But `git status --short` lists only files under `.sdd/` and `.claude/`: no code change is uncommitted.
  - "C001-T-134 has used well under one: it started on 2026-12-04 at 17:37 and its three commits followed within the hour." — `T-134…:44`. In `git log`, 5af8b50 "C001-T-134 in progress" is at 2026-12-04 17:37:48 and 124258d at 2026-12-05 00:17:27, 6 h 40 min later. The status of C001-RISK-031 (`70-risks.md:49`) and the hand-off state (`handoff.md:141-143`) also name only 22615f0, 0e311e5 and 081be51.
- **Why it matters:** the hand-off sends the implementer to this record ("Its task file lists what is done and what remains", `handoff.md:149`); step 12 as written invites a second release-build step, and the precondition tells the implementer to resume from changes no longer in the working tree. 124258d commits the TC-113 tilde tests together with the D-022 fix; step 2 requires that rows failing on the code as built be recorded, and nothing says where the D-022 outcome is. P-01 decides at G3 whether the task stays whole (Q-t134size-01, C001-RISK-031) on the time used; the stated basis leaves out the commit 6 h 40 min after the start.
- **Suggested fix:** in T-134, name 124258d in the "Status" bullet (D-022 on Linux and macOS, the Linux and macOS rows of C001-TS-07538 to C001-TS-07541 in C001-TC-113, the release-build step); mark step 12 done (124258d) and the Linux and macOS part of step 9, step 2 and the `start.rs` and `redirect.rs` Targets rows "done in 124258d"; state where the task report records the D-022 test-first outcome; replace the "uncommitted changes" sentences (`T-134…:77`, `handoff.md:151-152`) with "the task resumes from 124258d"; restate the time used in `T-134…:44` and in the status of C001-RISK-031 (in progress since 2026-12-04 17:37; last commit 2026-12-05 00:17), and add 124258d to the hand-off state (`handoff.md:141-143`).
- **Status:** fixed 2026-12-05 by the planner (T-134 Status bullet, time used, "resumes from 124258d", done marks on Targets rows and steps 2, 9 and 12, D-022 test-first record; `handoff.md:141-153`; C001-RISK-031 status); verified 2026-12-05 (D-042 re-review): the Status bullet names 124258d with its contents and the D-022 test-first record (`T-134…:34`), the time used names all four commits (`:44`), the task resumes from 124258d (`:77`, `handoff.md:153`), the `model.rs`, `redirect.rs`, `engine.rs`, `start.rs`, `bash_shell_paths.rs` and `ci.yml` rows (`:54`, `:58`, `:59`, `:62`, `:68`, `:70`) and steps 2, 9 and 12 (`:90`, `:100`, `:110`) carry their done marks, and the hand-off state (`handoff.md:141-145`) and C001-RISK-031 (`70-risks.md:49`) name 124258d; C001-T-134 has since been done (1e3b0b2), and the records that still call it in progress are CR-51 and CR-52

### CR-45 — Two rules for the `shell_confirm_` test of the D-039 form: C001-T-134 keeps recording, C001-TC-111 asserts once the defect is decided
- **Severity:** minor
- **Refs:** C001-T-134, C001-TC-111, C001-REQ-0727, C001-REQ-0733, C001-TS-07524
- **Evidence:**
  - "**D-039 (no code change):** … `unset 'a[$(id)]'` stays an evaluating subcommand; the `shell_confirm_` test of that form keeps recording its outcome instead of asserting it (step 1 (a) outcome rule), and the report notes that D-039 needed no code." — `T-134…:98`. Hand-off rule 2 agrees: "and that shell's test records instead of asserting" (`handoff.md:157-159`).
  - "the test records that outcome and prints a notice instead of failing, and the task report raises it to the conductor, until the D-023 defect record decides that form for that shell; from then on the test asserts the decided outcome." — C001-TC-111, `60-test-plan.md:204`; §11 item 72 the same (`:1527-1528`).
  - The decision exists: "bash evaluates the subscript of `unset 'a[$(id)]'` only when `a` already is an indexed or associative array (defect D-039, bash 5.2.26), and the same command can create that array first (`a=(x); unset 'a[$(id)]'`), so the subcommand counts as evaluating whatever the shell's variables" — `10-spec/50-interfaces/permission-rules.md:252-256`.
  - C001-TC-111's list of forms names no `unset` form (`60-test-plan.md:204`). The group as built runs two: `("unset", format!("unset '{SUB}'"), &["bash", "zsh"])` and `"unset (array)", format!("a=(1); unset '{SUB}'")` (`crates/oxigent-core/tests/bash_readonly_eval.rs:61-64` at HEAD, data). Its `fn confirm` (`:91`) prints one line per form, including "NOTICE: listed for this shell but did not run its substitution" (`:107`); the first `assert` in the file is at `:223`, in the scenario tests.
- **Why it matters:** two contradicting rules for the same test; under C001-T-134's rule no test of the group can fail, and the group that C001-TC-111 names "the evidence for the rows of C001-TS-07524" gives no regression signal for the case §4.2 item 3 rests on (an array created in the same command).
- **Suggested fix:** one rule in T-134 step 7, hand-off rule 2 and the C001-TC-111 row; recommended, following C001-TC-111: name both `unset` forms in C001-TC-111; on Git Bash (the bash 5.2.26 that §4.2 item 3 names) assert that `a=(x); unset 'a[$(…)]'` creates the marker; keep recording the bare form with the shell's version on every leg.
- **Status:** fixed 2026-12-05 by the planner (T-134 step 7, `handoff.md:157-163`) and the test designer (C001-TC-111, §11 items 72 and 73): on `win-gb` the array form `a=(1); unset 'a[$(…)]'` is asserted to run its substitution; the bare form is recorded on every leg; verified 2026-12-05 (D-042 re-review): T-134 step 7 (`T-134…:98`), hand-off rule 2 (`handoff.md:160-163`), C001-TC-111 (`60-test-plan.md:204`) and §11 (`:1531`, `:1551-1552`) give one rule, the array form asserted on `win-gb` and the bare form recorded on every leg; the C001-T-134 report records that outcome (`T-134…:16`)

### CR-46 — Check (f) of C001-TC-113 now asserts two facts that C001-IF-011 §8 item 3 leaves open: raw spaces only, and `/tmp` on the `usertemp` directory
- **Severity:** minor
- **Refs:** C001-TC-113, C001-T-134, C001-REQ-0774, C001-AC-0773.1, C001-IF-011
- **Evidence:**
  - Check (f): "and, as item 3 states after D-038, the spaces and `/tmp`: the line of `/` names the Git installation directory with its spaces written as they are (`C:/Program Files/Git` on the runner), and with `TMP` and `TEMP` of the session's environment set to a directory `<T>/<U> t` the `/tmp` line carries the option `usertemp` and names `<T>`, the Windows user's temporary directory, not `<T>/<U> t`." and "A difference from item 3 fails the test, and the task reports it to the conductor as a defect of C001-IF-011 before the mapping is written" — `60-test-plan.md:206`. §11 item 73: "Checks (f) and (g) of C001-TC-113 assert the format and the `/cygdrive` outcome that step 1 found (D-038)" (`:1541-1542`).
  - Item 3 allows both spellings of a space: "Git For Windows writes a space inside the Windows path or the mount point as it is (…; defect D-038), and another build may escape it." — `permission-rules.md:1233-1235`. It records `/tmp` as an observation only: "In the run of C001-T-134 step 1c (D-038), Git for Windows' `/tmp` mount (option `usertemp`) named the Windows user's temporary directory although the started shell's `TMP` and `TEMP` named another directory. The mapping does not depend on where `/tmp` is mounted: it takes every mount as the table gives it." — `:1249-1252`.
  - The observation came from a "local win-gb run of C001-T-134 step 1c" (`change.md:53`); the CI's Git for Windows is the image's ("# windows-latest ships Git for Windows, so its Bash is present (Q-winshell-01).", `.github/workflows/ci.yml:67`, data).
  - The task text turns the observation into a property: "`<T>` of C001-AC-0773.1 is the `usertemp` directory" (`T-134…:40`); "`/tmp` is the `usertemp` directory, never derived from TMP or TEMP" (`:108`). The spec says "`<T>` comes from `cygpath -m /tmp` whatever that mount is" (`acceptance.md:1703`).
- **Why it matters:** on a Git for Windows that escapes spaces, or mounts `/tmp` from the started shell's `TMP`, check (f) fails although item 3 holds and the parser maps correctly; the `test` job turns red on `win-gb` and blocks the C001-M-05 exit, and the stated route (a defect against C001-IF-011) would target a section that already allows that output. Check (g) is different: whether `/cygdrive/c/…` opens `C:\…` changes the file the engine checks (rows 6 and 7 of C001-TS-07537), so asserting it is right.
- **Suggested fix:** in (f), assert only what item 3 requires: the record kinds and their order; for each mount line with at least six fields, its last four fields; no line that more than one split fits; an entry for `/`; a space inside a field written raw or as `\040`. Print the `/` line, and the `/tmp` line with its options under `TMP` and `TEMP` set to `<T>/<U> t`, for the task report, without asserting them. Reword `T-134…:40` and `:108` to the spec's terms.
- **Status:** fixed 2026-12-05 by the test designer (C001-TC-113 check (f), §11 item 73) and the planner (T-134 :40, :68, :93, :108); verified 2026-12-05 (D-042 re-review): check (f) asserts only the record kinds, their order, the last four fields of each mount line, no line that two splits fit, the `/` entry and a space written raw or as `\040`, and prints the `/` and `/tmp` lines without asserting them (`60-test-plan.md:206`); T-134 uses the spec's terms (`T-134…:40`, `:68`, `:93`, `:108`)

### CR-47 — The D-040 record of the analysis time has no outcome rule, and C001-RISK-032 quotes an estimate as the time of 8 nested `case` commands
- **Severity:** minor
- **Refs:** C001-RISK-032, C001-T-134, C001-REQ-0729, C001-TS-07520, C001-NFR-009
- **Evidence:**
  - Step 3: "Rows 8, 18 and 19 of C001-TS-07520 pass on a 2 MiB stack in the debug and the release build; the report records the analysis time of 8 nested `case` commands in both builds (C001-RISK-032)." — `T-134…:94`; "Done when": "and the report records the analysis time of 8 nested `case` commands in both (D-040)" (`:127`).
  - C001-RISK-032 (`70-risks.md:50`): description "each `case` counts 8 levels, so at most 8 nested `case` commands reach the parser (about 0.05 s in a debug build)"; trigger "a report finds a text inside the nesting bound whose analysis takes more than 1 s in a release build"; mitigation "A further slow construct is raised as a defect against C001-IF-011 §4.1 (`sdd defect add`), not fixed silently".
  - The 0.05 s is the estimate in the option P-01 chose (`10-spec/questions-log.md:1108`). D-040 measured another form: "'( case x in a) …;; esac )' nested 12 levels takes 0.36 s, 16 levels 3.1 s, 20 levels 50 s" (`change.md:55`); the bound still admits 7 steps of that form ("9 levels per step, is unparseable from its 8th step on", `permission-rules.md:166-167`).
- **Why it matters:** the record that closes D-040 has no pass or fail rule; if 8 nested `case` commands, or 7 steps of the measured form (63 levels), take more than the trigger's 1 s, the task does not say whether D-040 closes or a defect is raised, and the mitigation covers only a "further" construct. The figure in the risk reads as a measurement, but no run has made it.
- **Suggested fix:** in step 3 and "Done when", record the analysis time of 8 nested `case` commands and of 7 steps of `( case x in a) …;; esac )`, in the debug and the release build; when either takes more than 1 s in the release build, raise a defect against C001-IF-011 §4.1 before D-040 closes; in C001-RISK-032, mark "about 0.05 s" as the estimate of Q-casenesting-01, to be replaced by the figure in the C001-T-134 report.
- **Status:** fixed 2026-12-05 by the planner (T-134 step 3 and "Done when"; C001-RISK-032) and the test designer (C001-TC-110 data, C001-M-05 exit row); verified 2026-12-05 (D-042 re-review): step 3 and "Done when" record both analysis times in both builds and raise a defect for a release-build time above 1 s (`T-134…:94`, `:127`); C001-RISK-032 marks 0.05 s as the estimate of Q-casenesting-01 (`70-risks.md:50`); C001-TC-110 and the C001-M-05 exit name the record (`60-test-plan.md:203`, `:503`); the C001-T-134 report gives 1.8 ms (debug) and 0.5 ms (release) for 8 nested `case` commands and 8 ms and 1.6 ms for 7 steps (`T-134…:16`), below the trigger

### CR-48 — Records lag Round 39: the C001-M-05 exit of `10-strategy.md` §3, the index, the §4.5 heading, the rollout note and C001-RISK-031 still end at D-037, and no exit names the D-040 time record
- **Severity:** minor
- **Refs:** C001-M-05, C001-T-134, C001-RISK-031, C001-RB-001, C001-REQ-0773
- **Evidence:**
  - "the spec revision for D-012, D-013 and D-019 to D-037 is done with G2 and G3 approved again" and "and the conductor has closed D-012, D-013 and D-019 to D-037 (Q-redirfix-01)" — `10-strategy.md:101`. The hand-off gate goes to D-041 (`handoff.md:232`), and hand-off rule 7 points to §3 for D-041 (`handoff.md:185-186`).
  - The three exits (`10-strategy.md:101`, `handoff.md:232`, `60-test-plan.md:501`) name the D-023, D-031, session-query, `/cygdrive` and D-037 outcomes; none names "the analysis time of 8 nested `case` commands", which "Done when" requires (`T-134…:127`).
  - "C001-T-135 (read paths, Q-readonlypaths-01) follow it and fix D-019 and D-021 to D-037" — `00-index.md:28`. "### 4.5 Spec revision of 2026-12-04 (defects D-012, D-013 and D-019 to D-037)" — `10-strategy.md:241`.
  - The rollout note "### Fix of D-012, D-013 and D-019 to D-037 in `v0.1.0-alpha.5`" (`75-rollout.md:74-86`) names neither that a command with more than 8 nested `case` commands now asks (D-040) nor that on Windows a mount line that two splits fit leaves the session without mount table and `HOME` (D-038, item 6).
  - "C001-T-134 carries thirteen defects (D-037 added by the critic's re-review)" — `70-risks.md:49`; with D-038 to D-041 it carries seventeen.
  - The §12 row lists "C001-REQ-0728, C001-REQ-0729, C001-REQ-0774; C001-AC-0774.1" (`60-test-plan.md:1682`), omitting C001-REQ-0773 and C001-AC-0773.1, which the §4.5 row lists (`10-strategy.md:266`) and whose error cell row 7 of C001-TS-07545 fills (`acceptance.md:2968-2969`).
- **Why it matters:** the test plan holds that "`10-strategy.md` §3 and the hand-off gates name the same set" (`60-test-plan.md:329`); a gate check against §3, where rule 7 sends the reader, misses D-038 to D-041 and the D-040 record. The CHANGELOG of `v0.1.0-alpha.5` would leave out two behaviour changes users meet.
- **Suggested fix:** `10-strategy.md:101`: add the Round 39 revision, "D-019 to D-041", and the D-040 time record (also in `handoff.md:232` and `60-test-plan.md:501`); `00-index.md:28`: "D-019 and D-021 to D-041"; `10-strategy.md:241`: name the Round 39 revision in the heading; `75-rollout.md:74-86`: "D-019 to D-041" plus the two behaviour changes; `70-risks.md:49`: "seventeen defects (D-037 added by the critic's re-review, D-038 to D-041 by the task itself)", with "24 whole scenarios"; `60-test-plan.md:1682`: add C001-REQ-0773 and C001-AC-0773.1.
- **Status:** fixed 2026-12-05 by the planner (`10-strategy.md:101` and §4.5 heading, `handoff.md:236`, `00-index.md:28`, `75-rollout.md:74-91`, C001-RISK-031) and the test designer (`60-test-plan.md` C001-M-05 exit and §12 row); verified 2026-12-05 (D-042 re-review): `10-strategy.md:101` names the Round 39 revision, the D-040 times and D-019 to D-041, and the §4.5 heading names the Round 39 revision (`:241`); the hand-off gate (`handoff.md:249`), `00-index.md:28` ("D-019 and D-021 to D-041"), `75-rollout.md:74-91` (both behaviour changes), C001-RISK-031 ("seventeen defects", "24 whole scenarios", `70-risks.md:49`), the test-plan C001-M-05 exit (`60-test-plan.md:503`) and the §12 row with C001-REQ-0773 and C001-AC-0773.1 (`:1714`) are in place. Left: T-085, T-101, T-133, T-135 and `10-strategy.md:342`, `:419` still say "D-019 to D-037" where they describe the first revision (T-101:44 lists the defects to close before the archive)

### Brief-specific checks

1. **Agreement with the approved spec (pass, except CR-45 and CR-46).** §4.1: step 3 (`T-134…:94`), the `nesting.rs` row (`:52`) and C001-TC-110 (`60-test-plan.md:203`) count each `case` as 8 levels; 8 nested parse, 9 do not, and the D-040 form is unparseable from its 8th step on (`permission-rules.md:127-138`, `:164-167`); rows 18–19 of C001-TS-07520 are generated without a subshell at 64 and 72 levels; the "lowered bound" alternative of C001-TC-110 does not apply. §4.2 item 3: no code change, rule stays. §8 items 3, 4, 6: step 10 (`T-134…:101-108`) and the `shell.rs` row (`:61`) follow item 3's three steps, item 6's "not available" cases and "takes every mount as the table gives it"; `from_git_bash` keeps the drive form only; the parser checks (`T-134…:63`) cover each line of C001-TS-07545, a line with fewer than six fields, a line with no split, an escaped space, `\011`, `\012`, `\134`, and outputs without `/` or without `HOME`. C001-TS-07518 rows 2–3 with `$(make)` are the data of C001-TC-109 and step 2. C001-TS-07537 rows 6–7: C001-TC-113 checks that `C:\oxi-deny` and `<G>/cygdrive` are absent, and the callback denies. C001-TS-07545: the answering mode of `gitbash-recorder` (`T-134…:69`; `60-test-plan.md:206`) does what the Given asks (`acceptance.md:1923`).
2. **Agreement between the files (pass, except CR-48).** 24 whole and 6 partial scenarios make 30 in `verified_by` (`T-134…:12`; `60-test-plan.md:1535`); 1012 of 1012 mapped, 995 in the default CI (`60-test-plan.md:10`, `:34`); 93 integration test cases unchanged. Order of remaining work (step 10 with step 9 on Windows, step 3, the D-041 rows, then steps 12 and 13) agrees between `T-134…:82` and `handoff.md:143-149`; the D-038, D-021 and D-040 tests of step 2 come before their fixes (`T-134…:90-93`). "Done when" lists D-021, D-022 and D-038 to D-041 as open (`T-134…:137`), matching `change.md`. Split line: `T-134…:44`, C001-RISK-031 and `10-strategy.md:451-453` name the same Windows block.
3. **Code state (CR-44).** The "done" marks match 22615f0, 0e311e5 and 081be51; 124258d is not named.
4. **Size and overrun rule.** C001-T-134 holds 17 defects, 6 open; 24 whole scenarios (top of the band), 30 in `verified_by`. The planner keeps the task whole under C001-RISK-031, whose trigger has fired; no estimate changes (`10-strategy.md:447`). The basis of the judgement is CR-44.
5. **Risks (pass, except CR-47).** C001-RISK-032 covers the parse-time hotspot; C001-RISK-029 extends to D-038 to D-041; the status of C001-RISK-031 records the fired trigger.
6. **Not raised.** C001-RISK-032's table position (order only); the §4.5 Round 39 row not citing C001-REQ-0727 for D-039 (wording only); hand-off rule 2 placing the D-037 check under step 1 (predates this revision); a hypothetical split along the Windows block would list the TS-07538 to 07541 scenarios in both tasks.

### Rubric

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; C001-T-134 implements C001-REQ-0727 to 0729, 0773 and 0774, `satisfies_ac` holds C001-AC-0728.1, 0729.1, 0773.1 and 0774.1 |
| plan | P2 Each task has targets, verification and done-checks | CR-44, CR-45, CR-47; otherwise each open defect has a target, a step and a check |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: no edge changed; TR-11 acyclic; order agrees across files |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 1012 / 1012; check (f) assertions are CR-46; exit records CR-48 |
| plan | P5 Risks cover the hotspots touched | CR-47; otherwise pass |
| plan | P6 Rollout and rollback stated | CR-48; C001-RB-001 still withdraws `v0.1.0-alpha.5` as a whole |
| plan | P7 ADRs for every remaining technical decision | pass: the `case` weight and the mount-line parsing are spec decisions; no new crate; no `/cygdrive` branch |
| brief | 1 Agreement with the approved spec | CR-45, CR-46; otherwise pass |
| brief | 2 Agreement between the files | CR-48; otherwise pass |
| brief | 3 Code state named in C001-T-134 | CR-44 |
| brief | 4 Size and overrun rule | pass on the counts; basis of the judgement is CR-44 |
| brief | 5 CR-36 to CR-43 | all verified (status lines) |

### G3 readiness

- **Blockers:** none. **Major:** none.
- **Fix before C001-T-134 resumes:** CR-44 (resume record), CR-45 and CR-46 (what the remaining tests assert), CR-47 (the rule that closes D-040). **Before the C001-M-05 gate:** CR-48. All five are plan-text edits; none changes an estimate or an edge.
- **At the approval, P-01 sees:** C001-T-134 holds 17 defects (D-021, D-022, D-038 to D-041 open), 24 whole scenarios and 30 in `verified_by`; C001-RISK-031's trigger has fired, the task stays whole with the Windows session-query block as split line; the task has been in progress since 2026-12-04 17:37 with its last commit at 2026-12-05 00:17 (CR-44), and the Windows block has not started; no estimate changes (190 person-days, about 188 working days), and each day waiting for G3 adds to the calendar (C001-RISK-029); `v0.1.0-alpha.5` brings two behaviour changes the rollout note must name (CR-48); the D-038 facts come from a local run, the CI runner's Git for Windows is the image's (CR-46).

**Reviewed set of this re-review (2026-12-05, D-038 to D-041).** The frontmatter now holds the set of the D-042 re-review, so this set is reproduced here: [C001-T-134, C001-T-133, C001-T-135, C001-T-085, C001-T-039, C001-T-094, C001-T-048, C001-T-052, C001-T-122, C001-TC-109, C001-TC-110, C001-TC-111, C001-TC-112, C001-TC-113, C001-TC-115, C001-TC-037, C001-TC-043, C001-TS-07518, C001-TS-07520, C001-TS-07524, C001-TS-07533, C001-TS-07537, C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545, C001-TS-0711, C001-TS-0712, C001-AC-0706.1, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0773.1, C001-AC-0774.1, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0733, C001-REQ-0736, C001-REQ-0738, C001-REQ-0749, C001-REQ-0773, C001-REQ-0774, C001-NFR-009, C001-IF-011, C001-COMP-005, C001-COMP-016, C001-M-05, C001-RISK-029, C001-RISK-031, C001-RISK-032, C001-RB-001]

## Earlier reviews

The earlier reviews of 20-plan are unchanged in git at commit 67d9bc7, the G3 approval of
2026-12-05: `git show 67d9bc7:.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/90-critic-report.md`.
They are:
- the revision re-review of 2026-12-04 for D-012, D-013 and D-019 to D-037 (CR-36 to CR-43), with
  its reviewed set reproduced at its end;
- the re-mapping re-review for D-016 to D-018 (CR-31 to CR-35);
- the re-mapping re-review for D-014 and D-015 (CR-28 to CR-30);
- the revision re-review of 2026-12-02 for 10-spec Rounds 17 to 23 (CR-22 to CR-27);
- through the "Earlier reviews" section of that file, the reviews of 2026-11-29 at commit cd6d6a7
  (CR-1 to CR-21).

Their statuses are in "Status of the earlier findings" of the D-042 re-review above, and the
numbering of this review continues from them.
