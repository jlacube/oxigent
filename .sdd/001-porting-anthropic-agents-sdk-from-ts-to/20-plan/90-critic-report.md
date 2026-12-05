---
id: "C001-PLAN-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 20-plan
status: draft
reviewed_ids: [C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-T-106, C001-T-081, C001-T-088, C001-TC-079, C001-TC-080, C001-TC-083, C001-TC-084, C001-TC-085, C001-TC-087, C001-TS-1205, C001-TS-1208, C001-TS-1215, C001-TS-1216, C001-TS-1223, C001-TS-1224, C001-TS-1258, C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1318, C001-TS-1320, C001-TS-1321, C001-TS-1332, C001-AC-1242.1, C001-REQ-1242, C001-REQ-1248, C001-DOD-012, C001-DOD-037, C001-IF-004, C001-COMP-015, C001-M-06, C001-RISK-031, C001-RISK-033, C001-RB-001]
---
# Critic report — CHG-001 20-plan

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
