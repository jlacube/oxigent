reviewed_ids: [C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144, C001-T-093, C001-T-096, C001-T-098, C001-T-099, C001-T-101, C001-TC-095, C001-TC-099, C001-TC-117, C001-TC-118, C001-TC-119, C001-TC-120, C001-TC-121, C001-TC-122, C001-TS-01015, C001-TS-0823, C001-TS-1237, C001-TS-0837, C001-TS-0911, C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0976, C001-TS-0977, C001-TS-1336, C001-TS-1337, C001-TS-1338, C001-TS-1339, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355, C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1372, C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1378, C001-TS-1379, C001-TS-1380, C001-TS-1381, C001-TS-1382, C001-TS-1383, C001-REQ-0107, C001-REQ-0819, C001-REQ-0907, C001-REQ-1215, C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939, C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944, C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236, C001-REQ-1242, C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-REQ-1268, C001-REQ-1269, C001-REQ-1270, C001-NFR-007, C001-NFR-011, C001-NFR-015, C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-022, C001-DOD-026, C001-DOD-030, C001-DOD-038, C001-COMP-001, C001-COMP-007, C001-COMP-012, C001-COMP-014, C001-COMP-015, C001-RISK-011, C001-RISK-015, C001-RISK-016, C001-RISK-021, C001-RISK-027, C001-RISK-030, C001-RISK-033, C001-RISK-034, C001-M-07, C001-RB-001]

## Revision re-review — CLI session additions, D-052, D-053, D-054 (2026-12-07)

**Scope.** Focused re-review of the 20-plan revision opened by the G3 Revise of 2026-12-06
(`change.md:133`): new tasks C001-T-139 to C001-T-144; changed C001-T-093 (D-053), C001-T-096
(D-054), C001-T-098, C001-T-099, C001-T-101; `60-test-plan.md` §1, §2, §4.7 (C001-TC-095,
C001-TC-099), §4.8 (C001-TC-117 to C001-TC-122), §5, §7, §8, §11 items 83 to 86, §12;
`10-strategy.md`, `40-work-breakdown.md`, `70-risks.md`, `75-rollout.md`, `78-observability.md`,
`handoff.md`, `00-index.md`. Decisions: 10-spec Rounds 48 to 52; 20-plan Rounds 21 (Q-d053-01,
Q-d052-01) and 22 (Q-cievidence-01). Basis: `git diff HEAD -- .sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan`,
the six new task files, the CAP-09 and CAP-12 acceptance and `50-interfaces/oxigent-cli.md`,
`oxigent-api.md` §10 (read-only), and the code and workflows as built (read-only): `Cargo.toml`,
`Cargo.lock`, `crates/oxigent-it/Cargo.toml`, `crates/oxigent-cli/src/{main,conversation,run,signals}.rs`,
`crates/oxigent-it/src/cli/{harness,pty}.rs`, `crates/oxigent-it/src/mock_api/mod.rs`,
`crates/oxigent-core/src/store/{dir,lookup}.rs`, `crates/oxigent-tools/src/bash/output.rs`,
`crates/oxigent/src/options.rs`, `.github/workflows/ci.yml`, `scripts/ci/run_filtered_tests.py`,
`git show edd6dfe` (C001-T-096 as built). Fault classes of
`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md` (order, timing, platform, environment,
uncheckable value, contradiction or unbuildable step) applied to the new scenarios and test cases.

**Checks run (critic).**
1. `sdd lint 001 --phase 20-plan --json`: 0 error, 0 warn, 0 info. `sdd trace 001`: TR-06
   490/490, TR-07 144/144, TR-08 1089/1089, TR-11 acyclic.
2. Counts: 144 task files; 18 S, 59 M, 67 L; 193 + 9 = 202 person-days (C001-T-139 M, C001-T-140 L,
   C001-T-141 M, C001-T-142 L, C001-T-143 L, C001-T-144 M). Critical path recomputed from the
   frontmatter: C001-T-137 ends day 38, C001-T-139 day 39, C001-T-142 and C001-T-143 day 41,
   C001-T-144 day 42, C001-T-098 day 43, C001-T-099 day 44, C001-T-101 day 44.5: pass.
3. Placement (Needs rule): every Needs entry of C001-TC-117 to C001-TC-122 resolves inside the
   owning task's `depends_on` closure (C001-REQ-0935 to C001-REQ-0939 through C001-T-140,
   C001-REQ-0940 to C001-REQ-0944 through C001-T-141, C001-REQ-1235 through C001-T-078,
   C001-REQ-1234 and C001-REQ-1239 through C001-T-088, C001-REQ-1258 through C001-T-142,
   C001-REQ-0145 through C001-T-067; the listing's signal handling reaches `signals.rs` of
   C001-T-088 through C001-T-139). The C001-T-140 / C001-T-141 split follows the test cases
   (22 + 7 = 29 scenarios). C001-T-144 has C001-T-140 (read-back check) and C001-T-143 (mixed modes,
   hold step) in `depends_on`. `mock_api/mod.rs` has header and event delays but no hold step
   today, so its placement in C001-T-143, before C001-T-144, is needed and right: pass, except
   the standard-output gap of CR-92.
4. C001-T-142 route: `main.rs:61-69` (the `-C` check), `:70-83` (standard-input read) and `:114`
   (line-based routing) match the code as built; `options.rs:650-656` maps a failed
   `current_dir` to option `cwd` and path `.` (C001-TS-1380): pass.
5. Windows split of critic CR-128: C001-TS-1343 (5 exchanges) and C001-TS-1344 (0 to 4) are rows 2
   to 7 of C001-TS-1351, C001-TS-1349 and C001-TS-1350 rows 8 and 9, C001-TS-1339 the check of
   C001-TS-1338; `@unix` in task file, §4.8, §5 and `handoff.md` agree: pass.
6. inotify helper: `Cargo.toml:69-70` pins `nix = { version = "0.32.0", features = ["signal",
   "process", "fs", "feature", "user", "term"] }`; `crates/oxigent-it/Cargo.toml:33-35` already
   has `nix` as a Unix dependency; `Cargo.lock:1497-1506` holds `nix` 0.32.0 (and 0.28.0 for
   `portable-pty`), no `inotify` crate. C001-T-141 step 1 checks and records the feature, the §5 row
   "Any crate: API or feature names differ" (`10-strategy.md:337`) covers a name difference and a
   missing or unsafe module blocks the task for the architect (`handoff.md:430-432`): pass.
7. D-053: `bash/output.rs:25-32` writes with `std::fs::write`; `store/dir.rs:63` provides
   `private_file_options`; the C001-T-093 Target, step 1, Done-when, the test-first record
   (22a7c32, CI 47700308703) and the closing rule (`handoff.md:400-404`) agree: pass.
8. D-054: driver format, thinking removal and "precondition not reached" in C001-T-096 checked
   against C001-TS-01015 and the driver as built: CR-93.
9. Ordering against the frontmatter: C001-T-089 to C001-T-092 done, C001-T-093 blocked, C001-T-094
   in progress, C001-T-096 in progress (edd6dfe, be1f54f): CR-90.
10. C001-M-07 exit (`10-strategy.md` §3, `60-test-plan.md` §8) and the alpha.7 rollout: CR-89,
    CR-95, CR-96.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 3 | 4 |

### CR-89 — The 10-run Done-when of C001-T-139 cannot be decided, and its no-reproduction path reaches no done state
- **Severity:** major
- **Refs:** C001-T-139, C001-M-07, C001-NFR-015, C001-DOD-030, C001-RISK-021
- **Evidence:**
  - "the cause counts as fixed when 10 consecutive CI runs on the fix commit have green Windows legs (the Windows leg of `test` and `test-windows-no-gitbash`) with no CLI test reaching its timeout." — `20-plan/50-tasks/T-139-windows-pty-hang-investigation.md:43-44`
  - "Run CI 10 times in a row on the fix commit (reruns of the workflow) and record the run IDs." … "A hang in these runs sends the task back to step 2 with its report." — `T-139…:102-104`
  - "When 30 iterations pass without a hang, keep the loop in a second dispatched run of 30; when that run also passes, go to step 4 with the report machinery in place and record that the fault did not reproduce." — `T-139…:93-95`
  - Done-when: "Either the cause is named in the report with its evidence, fixed in the module at fault … and 10 consecutive CI runs on the fix commit (Q-cievidence-01) have green Windows legs …; or a defect names a cause outside the repository with the hang reports as evidence (step 5)" — `T-139…:122`; the same two branches in the C001-M-07 exit: "either 10 consecutive CI runs on the fix commit have green Windows legs or a defect names a cause outside the repository and P-01 has decided it" — `10-strategy.md:112`, and in `75-rollout.md:201-203`.
  - Reruns keep their run ID: "ci 47665881821 attempt 1 on 8303409, PR run 47685093259 attempt 2 on beddad2" — `change.md:67` (D-052). The workflow runs on `pull_request` and `workflow_dispatch` among others (`.github/workflows/ci.yml:12-21`) and cancels a running run of the same ref: "group: ci-${{ github.workflow }}-${{ github.ref }}" / "cancel-in-progress: true" — `ci.yml:26-28`.
  - "The temporary loop step of step 2 is removed" — `T-139…:124`.
- **Why it matters:**
  - Counting: "reruns of the workflow" give one run ID with attempts, so "record the run IDs" does not say what is recorded. Pull-request runs and dispatched runs of the same commit both exist, and a run cancelled by the concurrency group is neither green nor red.
  - Reset: only a hang sends the task back. A Windows leg that is red for another reason (another flaky test, a runner fault) is not green, but the plan does not say whether it resets the count to 0, is skipped, or ends the task. The same holds for a commit after the fix commit (the removal of the loop step, a review fix): do the runs before it still count?
  - No reproduction: step 2 sends a hang that does not reproduce in 60 iterations to step 4, but there is no fix commit, no named cause and no outside-cause defect. Neither branch of the Done-when, the C001-M-07 exit or the rollout check can then be met, so the task can end only through the time box ("reports the task `blocked`", `T-139…:49-51`), and the C001-M-07 exit has no rule for that outcome. Intermittent hangs that do not reproduce on demand are the likely case.
- **Suggested fix:**
  - Planner: in C001-T-139 (Intent, step 4, Done-when) define the unit and the rule: a run is one workflow run attempt of `ci` on the task's last commit (the one reported as done), started after the previous one ended; it counts when both Windows legs are green; the record is "run ID / attempt"; a hang resets the count and sends the task to step 2; any other red Windows leg resets the count, and its cause is named in the report (a new defect when it is a product or harness fault). State that the loop-step removal comes before the counted runs, so they run on the final commit.
  - P-01 decides the no-reproduction outcome (question Q-d052repro-01). Then align step 2, the Done-when, the C001-M-07 exit in `10-strategy.md` §3 and §8, `75-rollout.md` "Windows test evidence" and the D-052 closing rule of `handoff.md`.
- **Status:** open

### CR-90 — The order statements ignore that C001-T-096 is already in progress, and C001-T-142 step 1 runs before its own preconditions
- **Severity:** major
- **Refs:** C001-T-139, C001-T-096, C001-T-142, C001-T-093, C001-T-094, C001-M-07
- **Evidence:**
  - "C001-T-139 comes right after C001-T-093 and C001-T-094, which are already started, and before every other open C001-M-07 task" — `handoff.md:405-406`; "the two tasks of the last milestone already started" — `10-strategy.md:93`; the same at `10-strategy.md:62` and `T-139…:35-36`.
  - "status: in-progress" — `T-096-oracle-harness.md:8`; commits edd6dfe "C001-T-096: oracle harness, gateway, approval probe, spend ledger, Grep golden run, workflow" (16 files, among them `oracle/gateway.py`, `oracle/runner.py`, `oracle/drivers/C001-TS-01015.json`, `.github/workflows/oracle.yml`) and be1f54f "C001-T-096 in progress (edd6dfe)".
  - The task file still plans these files as new: "| add | `oracle/gateway` › forwarding recording gateway |" — `T-096…:128`; it records no state of edd6dfe, and the driver as built holds `"blocked_by": "D-054"` and `"oracle_env": {"CLAUDE_CODE_MAX_OUTPUT_TOKENS": "16"}` (`git show edd6dfe:oracle/drivers/C001-TS-01015.json`, lines 4 and 11).
  - Schema copy: "committed alone, with the task ID, right after the revised spec is committed, before any other commit on the branch (C001-T-093 and C001-T-094 included)" — `handoff.md:377-379`; but C001-T-142's Preconditions say "C001-T-139, C001-T-140 and C001-T-141 done" and "Step 1 runs as soon as the revised spec is committed" — `T-142-cli-list-sessions.md:105-107`; the list rule is "Every task once, in dependency order (no task before a task it depends on)." — `handoff.md:461`.
- **Why it matters:**
  - The hand-off tells the implementer that C001-T-139 comes before every other open C001-M-07 task, while C001-T-096, an open task at position 129 after C001-T-139 (127), has most of its code committed. The implementer cannot tell whether C001-T-096 pauses until C001-T-139 is done or finishes its D-054 additions first. Since C001-T-096 needs the operator and the real API, not the Windows test step, nothing in the stated reason ("the Windows evidence of every later task depends on a test step that runs to its end") forces it to wait.
  - A task file that plans as "add" what is built invites a rebuild and hides what is left: the rewrite mode, the thinking removal, the stop-reason precondition and the TS-01015 run. The as-built driver also keeps an oracle-only environment variable that the plan does not mention (CR-93).
  - C001-T-142 step 1 is committed under C001-T-142's ID while three of its dependencies are not done. Its status cannot show that (in progress for weeks, or todo with a commit), and the list rule of `handoff.md:461` is broken.
- **Suggested fix:**
  - Planner: in `handoff.md` (rule "Defects D-052, D-053 and D-054", the state notes), `10-strategy.md` §1 and §2 and `T-139…:35-36`, name C001-T-096 as started (edd6dfe) and say where it stands relative to C001-T-139 (for example: C001-T-096 finishes its D-054 code before or after C001-T-139; its operator run is independent of the Windows test step).
  - In `T-096…` add a state note: what edd6dfe built, what remains (rewrite mode, thinking removal, required stop reason, runner checks, the TS-01015 run, clearing `blocked_by` and the oracle-only `CLAUDE_CODE_MAX_OUTPUT_TOKENS` of the driver), and change the built Targets to "modify".
  - Make the schema copy a step of a task that runs first: for example the first step of C001-T-093 when it resumes, or a commit of the conductor with the revised spec. Alternatively, say in `handoff.md` that C001-T-142 is reported `in-progress` only from step 2 on and that step 1 is the one allowed exception to the list rule.
- **Status:** open

### CR-91 — The CLI Targets miss the code that writes the end and starts the run as built: `main.rs` › `line_based` for the session line, `run.rs` › `single_turn` for the resume display
- **Severity:** major
- **Refs:** C001-T-144, C001-T-143, C001-T-142, C001-TS-1374, C001-TS-1383, C001-TS-1345, C001-REQ-1268, C001-DOD-038
- **Evidence:**
  - C001-T-144 puts the end order in `conversation.rs`: "the end order of C001-IF-004 "Session line": close, then for a new session the read-back check (…), then the restore sequence when due, then `session <id>` when the session was continued or resumed or the check returned `Ok`, then exit" — `T-144-cli-session-line.md:97`; the restore in "| modify | `crates/oxigent-cli/src/terminal/mod.rs` › `write_restore` call at the end of a conversation |" — `:99`; termination in "| modify | `crates/oxigent-cli/src/signals.rs` › termination during a conversation |" — `:98`. `main.rs` is not a Target.
  - As built, the error line and the restore of a conversation are written in `main.rs` after `converse` returns: "Ok(conversation::End::Failed(error)) | Err(error) => {" / "write_err_to(err, &sdk_error(&error));" — `crates/oxigent-cli/src/main.rs:217-218`; "let _ = terminal::write_restore(tracker.armed(), state, err);" — `main.rs:230`. The termination path is `conversation.rs` › `terminate` ("session.cancel();", `conversation.rs:223-227`); `signals.rs` is the signal source only ("The signals of the app (C001-T-088 …): the interrupt … and the termination", `signals.rs:1-3`; `pub(crate) trait SignalSource`, `:25`). The SDK-error end returns without closing: "if let Err(e) = session.send(line).await {" / "return End::Failed(e);" — `conversation.rs:208-209`.
  - The test seam needs the error line from the conversation code: "The test checks the returned status 3, the error line and the last line." — `T-144…:69-70`; C001-TC-122 places the Windows check "beside the code that ends a line-based conversation" — `60-test-plan.md:291`.
  - C001-T-143: "| modify | `crates/oxigent-cli/src/main.rs` and `crates/oxigent-cli/src/conversation.rs` › start of a run | The display runs after `Client::connect` has succeeded … in single-turn runs, `-i PROMPT` and line-based conversations" — `T-143-cli-resume-display.md:97`; the single-turn connect and send are in `run.rs`: "let (client, mut stream) = Client::connect(options).await?;" / "client.send(prompt).await?;" — `crates/oxigent-cli/src/run.rs:102-103`.
  - C001-T-142: "| modify | `crates/oxigent-cli/src/signals.rs` › handling during a listing |" — `T-142…:99`.
- **Why it matters:** C001-IF-004 "Order at the end" puts the error line first, then the read-back check, then the restore sequence, then the session line as the last line. If the session line is added in `conversation.rs` as the Targets say while `main.rs:230` keeps writing the restore after `converse` returns, the restore follows the session line, which C001-TS-1374 and its Windows check reject. The `conversation_end_` tests of C001-TS-1383 can only see the error line and status 3 once `line_based` moves them into the conversation code. For the resume display, the only point between connect and the first turn of a single-turn run is inside `run.rs` › `single_turn`, which is not a Target. Each gap is found only when tests fail, after the files the task planned have been changed.
- **Suggested fix:** Planner:
  - C001-T-144 Targets: add `crates/oxigent-cli/src/main.rs` › `line_based` (the error line of an SDK error, the restore and the exit status move behind one end routine that writes the session line last; `win_restore_session_line_` tests beside it, as `main.rs` › `win_restore_tests` already are). Name `conversation.rs` › `terminate` and `converse` (close on the `End::Failed` path) instead of `signals.rs`, and the caller of `terminal::write_restore` instead of `terminal/mod.rs`.
  - C001-T-143 Targets: add `crates/oxigent-cli/src/run.rs` › `single_turn` (display between `Client::connect` and `client.send`, options kept for `recent_exchanges`).
  - C001-T-142 Targets: put the listing's Ctrl+C and termination handling in `sessions.rs` or `main.rs`, using the `SignalSource` of `signals.rs`.
- **Status:** open

### CR-92 — Terminal runs of the new CLI scenarios read standard output, but neither the plain `pty` mode nor the new mixed modes say that standard output is captured apart
- **Severity:** minor
- **Refs:** C001-TC-121, C001-TC-120, C001-TC-122, C001-T-142, C001-T-143, C001-T-144, C001-TS-1337, C001-TS-1363, C001-TS-1365, C001-TS-1345, C001-TS-1355, C001-TS-1373
- **Evidence:**
  - CAP-12 setup: "**With a terminal**: standard input and standard error are attached to a pseudo-terminal, and standard output is captured separately." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:32-33`.
  - Scenarios: "Then standard output holds one line, which starts with the ID of S1" with a terminal (C001-TS-1337, `acceptance.md:395-396`; C001-TS-1365, `:2290-2292`); "And standard output is empty" (C001-TS-1363, `:2248-2251`); "standard output is "OK\n"" (C001-TS-1345, `:1899`; C001-TS-1355, `:2080`).
  - Test data: "with a terminal under `pty` (C001-TS-1337, C001-TS-1363, C001-TS-1365), standard input not written to, and the exit checked without input" — `60-test-plan.md:290`; "C001-TS-1373 reads standard output line by line, each record validated against C001-IF-005 or C001-IF-006" in "the mixed mode of the `pty` fixture with standard input a pseudo-terminal and standard error captured to a file" — `:291`.
  - Mixed modes: "The two mixed modes of the `pty` row; standard error captured to a file in the first, standard input a pipe in the second" — `T-143…:98` (standard output not named).
  - Harness as built: in plain pseudo-terminal mode standard output is the terminal transcript ("let terminal = pty.output.text();" / "(terminal.clone(), String::new(), terminal)", `crates/oxigent-it/src/cli/harness.rs:681-683`). The capture-mode run list ends with C001-T-088 — `handoff.md:239-244`.
- **Why it matters:** The same fault class as CR-53 and CR-56. On Windows the terminal transcript holds ConPTY's own sequences and no line ends (D-045), so "one line", "empty" and "OK\n" cannot be read from it, and the JSON-lines records of C001-TS-1373 cannot be parsed if the first mixed mode leaves standard output on the terminal. A test author who follows the TC-121 wording ("under `pty`") gets a failing or weakened Windows leg.
- **Suggested fix:**
  - Test designer: in C001-TC-120 to C001-TC-122 name the `pty` capture mode of C001-T-083 for every terminal run that reads standard output (C001-TS-1337, C001-TS-1363, C001-TS-1365, C001-TS-1345, C001-TS-1354 rows 1 and 2, C001-TS-1355), and state that both mixed modes capture standard output apart.
  - Planner: say the same in the C001-T-143 harness Target and in the Targets of C001-T-142 and C001-T-144; add the new runs to the capture-mode list of `handoff.md:239-244`.
- **Status:** open

### CR-93 — D-054 driver: the stop-reason precondition accepts any response of a side, a gateway miss is filed as "precondition not reached", and the oracle-only output-token variable of the built driver is not addressed
- **Severity:** minor
- **Refs:** C001-T-096, C001-TS-01015, C001-TC-099, C001-REQ-0107, C001-DOD-013
- **Evidence:**
  - "the runner requires that the gateway recorded, for each side, at least one response with stop reason `max_tokens`" — `T-096…:93-94`; the rewrite covers "every `POST /v1/messages` body it receives from either side" and the check "every recorded model request of that side" — `:74-80`, so a side can send several model requests.
  - "The runner checks after each side's run that every recorded model request of that side was forwarded with the cap; when one was not, the outcome is "precondition not reached" with the record, as for a missing tool call." — `T-096…:78-80`.
  - The driver as built: `"oracle_env": {"CLAUDE_CODE_MAX_OUTPUT_TOKENS": "16"}`, `"blocked_by": "D-054"` (`git show edd6dfe:oracle/drivers/C001-TS-01015.json`, lines 11 and 4); C001-T-096 says only "The driver of C001-TS-01015 sets 16 (D-054)" — `:56-57`. The scenario sets the cap through the gateway for both sides: "the gateway sets max_tokens to 16 in every model request of both sides" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:200`.
- **Why it matters:**
  - "At least one response" is met by any request of a side, not by the request of the scenario's prompt. When the prompt's request ends in an HTTP 400 while another request of that side is cut at 16 tokens, the precondition passes and the comparison records a gateway-caused difference, the case Q-d054-02 meant to exclude (value that cannot be checked).
  - The gateway's rewrite is the harness's own deterministic code. A request it did not rewrite is a harness defect, not a property of either runtime. Filing it as "precondition not reached" puts it into the parity notes and still lets D-054 close ("when that driver has run with the cap and its outcome is recorded", `handoff.md:418-419`).
  - Keeping `CLAUDE_CODE_MAX_OUTPUT_TOKENS` on the oracle side only sets the two sides up differently, against the scenario's Given (environment taken for granted).
- **Suggested fix:** Planner, in C001-T-096:
  - Bind the precondition to the request whose last user message is the scenario's prompt ("Write a 500-word essay about rivers"), on each side.
  - Make a request not forwarded with the cap, or forwarded with `thinking`, a harness failure that stops the run and is fixed before the outcome is recorded.
  - State that the driver drops `oracle_env.CLAUDE_CODE_MAX_OUTPUT_TOKENS` and `blocked_by` and sets the cap field instead.
  - Mirror the first point in the C001-TC-099 data (`60-test-plan.md:263`).
- **Status:** open

### CR-94 — C001-T-139 Targets name a CI step and a harness function that do not exist as built, and miss the two waits the D-052 hangs went through
- **Severity:** minor
- **Refs:** C001-T-139, C001-TS-0823, C001-TS-1237, C001-NFR-015
- **Evidence:**
  - "job `test-windows-no-gitbash`, its `cargo test --workspace --all-targets` step | `--no-fail-fast` added" — `T-139…:64`. The job's test step is "- name: Run the nogitbash_ groups" / "run: python scripts/ci/run_filtered_tests.py nogitbash_ --workspace" — `.github/workflows/ci.yml:180-181`, which runs `cmd = ["cargo", "test", *extra, "--", name_filter]` — `scripts/ci/run_filtered_tests.py:27`.
  - "`crates/oxigent-it/src/cli/pty.rs` › `wait_for`, `wait_for_line`, `wait_for_end` (timeout paths)" — `T-139…:61`. `pty.rs` has `wait_for` (`:105`), `wait_for_line` (`:112`), `wait_closed` (`:167`) and `wait_timeout` (`:289`), no `wait_for_end`.
  - The C001-TS-1237 hang ("CLI did not exit within 90 s", `change.md:67`) goes through `CliProcess::wait` → `pty.wait_timeout` ("the child did not exit within {timeout:?} and was killed", `crates/oxigent-it/src/cli/harness.rs:651-698`). The C001-TS-0823 wait for "One done." runs in the `pty` capture mode (`.pty_capture(...)`, `crates/oxigent-it/tests/cli_trust.rs:126`) through `wait_for_stdout` → `captured.collector.wait_for` (`harness.rs:571-573`).
- **Why it matters:** The implementer must find the real `--no-fail-fast` place (an extra argument passed before `--` through `run_filtered_tests.py`) and the real timeout paths. If the report hooks only the named `pty.rs` functions, the exit wait of C001-TS-1237 (`wait_timeout` behind `harness.rs` › `wait`) writes no hang report, so step 2 cannot test the reading "the child exited and the harness missed its exit" on the one hang that ended that way.
- **Suggested fix:** Planner, in the C001-T-139 Targets:
  - `test-windows-no-gitbash` › step "Run the nogitbash_ groups": `python scripts/ci/run_filtered_tests.py nogitbash_ --workspace --no-fail-fast`.
  - Hang report on every timeout path: `pty.rs` › `wait_for`, `wait_for_line`, `wait_timeout`, and `harness.rs` › `wait_for_stdout`, `wait_for_line`, `wait_for_stderr`, `wait` (capture collector included).
  - Step 1 self-test: one timeout of each kind (marker and exit).
- **Status:** open

### CR-95 — Test-plan rows lag the task files: `filetime`, a dev-dependency route of `oxigent-cli` that C001-DOD-028 forbids, an open crate choice for inotify, and the D-052 note
- **Severity:** minor
- **Refs:** C001-TC-117, C001-TC-119, C001-TC-120, C001-TC-121, C001-T-140, C001-T-141, C001-T-139, C001-DOD-028, C001-M-07
- **Evidence:**
  - §2 `session-files` row: "a set modification time (`filetime`, after the last write); and a file-tree snapshot (path, kind, size, content and modification time of every entry; access times not compared). The `capture_` and `listing_` unit tests of `oxigent-cli` (C001-TC-120, C001-TC-121) write the same records through a dev-dependency on it or a writer in their test module, the task's choice" — `60-test-plan.md:63`. Against it: "modification times set to whole seconds with the standard library's `File::set_modified` (no new crate)" — `T-140…:52-53` (no `filetime` package in `Cargo.lock`); file modes in the snapshot — `T-141…:66-70`; "the CLI crate cannot use `oxigent-it` or `oxigent-core` (C001-NFR-013, C001-DOD-028)" — `T-143…:51-53`; "The `cargo metadata` check reports 0 dependencies of the cli crate on workspace crates other than `oxigent` and `oxigent-protocol`" — `10-spec/70-dod.md:76`.
  - C001-TC-119: "the inotify binding is a dev-dependency of `oxigent-it` for Linux only, the task's choice of crate" — `60-test-plan.md:288`; against "Any further crate, even test-only, needs such a note before it is added." — `handoff.md:54-55` and the `nix` feature of `T-141…:50-65`.
  - §7 D-052 note: "it adds `--no-fail-fast` to the Windows `shell: pwsh` step of `test`" and the report holds "whether the child still runs or its exit status, and its process tree" — `60-test-plan.md:473-478`; C001-T-139 changes both Windows test steps and takes the child state "from the `portable-pty` child handle and the standard library" — `T-139…:64`, `:71-72`. §8 C001-M-07 exit: "the Windows step of `test` runs with `--no-fail-fast` (D-052, §7)" — `60-test-plan.md:761`, while `10-strategy.md:112` says "both Windows test steps run with `--no-fail-fast`", and "If this table and §8 disagree, §8 wins" — `10-strategy.md:102`.
- **Why it matters:** The fixture row offers a route (a dev-dependency of `oxigent-cli` on `oxigent-it`) that fails the `metadata` job and C001-DOD-028, and names a crate the workspace does not have. "The task's choice of crate" leaves open a new crate that needs an architect note. A process tree on Windows has no safe source in the pinned set. And because §8 wins over §3, the narrower §8 exit drops the `test-windows-no-gitbash` change and the 10 clean runs from the authoritative exit.
- **Suggested fix:** Test designer:
  - §2 `session-files`: `File::set_modified`, file modes on Linux and macOS, and "a writer in their test module" only.
  - C001-TC-119: "the `inotify` feature of the pinned `nix` (C001-T-141)".
  - §7 note and `test-windows-no-gitbash` row: both Windows steps; child state from a non-blocking wait, no process tree.
  - §8 C001-M-07 exit: C001-T-139 done as its Done-when states (after CR-89), both Windows test steps.
- **Status:** open

### CR-96 — The alpha.7 rollout says the additions change no existing output, but every line-based conversation with a transcript now ends with a new standard-error line
- **Severity:** minor
- **Refs:** C001-M-07, C001-RB-001, C001-REQ-1268, C001-REQ-1254, C001-T-099
- **Evidence:**
  - "They change no existing output: the resume display is written only with `-c` or `-r` in the `text` format at a terminal, the session line only on standard error at the end of a line-based conversation, and the listing only with its new flag" — `75-rollout.md:191-194`.
  - "Regression of done CLI tests: a line-based conversation whose session has a transcript now ends with the session line, and a continued or resumed session at a terminal in the `text` format shows the resume display. Done tests of C001-TC-079 to C001-TC-090 that check an empty standard error, read its last line or resume at a terminal can meet these new lines." — `60-test-plan.md:2143-2146`.
- **Why it matters:** The alpha.6 standard error of a line-based conversation and of a `-c`/`-r` run at a terminal does change. The plan itself expects done tests to break on it. A user script that reads the last standard-error line or expects it empty breaks in the same way. The rollout text, and the CHANGELOG entry C001-T-099 writes from it, would understate a behaviour change of a pre-release.
- **Suggested fix:** Planner: in `75-rollout.md` "CLI session additions", say that standard output and the `json` and JSON-lines records are unchanged, and that standard error of line-based conversations (session line) and of `-c`/`-r` runs at a terminal in `text` (resume display) gains new lines. In C001-T-099 Targets, have the CHANGELOG name this as a change of standard error.
- **Status:** open

### Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 490/490; C001-REQ-0931 to C001-REQ-0944 in C001-T-140 and C001-T-141, C001-REQ-1254 to C001-REQ-1270 and the revised C001-REQ-1208, 1209, 1235, 1236, 1242 in C001-T-142 to C001-T-144 |
| plan | P2 Targets, verification and done-checks | CR-89, CR-91, CR-94 |
| plan | P3 Graph acyclic, milestones coherent | CR-90; otherwise pass: TR-11 acyclic, critical path 44.5 days recomputed, edges C001-T-140 → C001-T-144 and C001-T-143 → C001-T-144 off the chain |
| plan | P4 Every scenario maps to a planned test | CR-92, CR-93, CR-95; TR-08 1089/1089; Needs entries resolve (check 3) |
| plan | P5 Risks cover the hotspots touched | pass: C001-RISK-034 (scope, reads without lock, escape and end paths), C001-RISK-021 and C001-RISK-027 (D-052), C001-RISK-011 (`nix` feature), C001-RISK-015 (D-054), C001-RISK-016, C001-RISK-030, C001-RISK-033 extended |
| plan | P6 Rollout and rollback stated | CR-96; CR-89 for the "Windows test evidence" check; C001-RB-001 applies to alpha.7: pass |
| plan | P7 ADRs for every remaining technical decision | pass: no new crate; the `inotify` feature of the pinned `nix` follows the "to verify" rule and the §5 row of `10-strategy.md:337`; the test seams are plan choices the CAP-12 setup leaves to 20-plan |

### Checked without findings
- C001-T-142's listing route: `main.rs:61-69`, `:70-83` and `:114` as stated. `run::builder` reads `OXIGENT_*` (`run.rs:27-34`), so the listing must build its own `Options`, which `T-142…:98` states. `start.rs` reads `ANTHROPIC_BASE_URL` and the proxies at start, not at `build()`, so C001-TS-1364 holds.
- C001-T-140 and C001-T-141: `store/lookup.rs` › `latest_blocking` and `by_id_blocking` (`lookup.rs:117-165`) give the candidate order, and the no-match and unreadable outcomes, that C001-TS-0950, C001-TS-0953, C001-TS-0967 and C001-TS-0968 need. `prepare_with` exists for the C001-TS-0974 seam (`crates/oxigent/src/start.rs:336`). `Error::Storage` and `Error::SessionClosed` can be built outside the crate for the C001-TS-1371 and C001-TS-1383 doubles (`error.rs:24-81`: `#[non_exhaustive]` on the enum only).
- D-053: the fix, its module test, the test-first record and the closing rule; components gain C001-COMP-012.
- Counts, estimates and sizes: C001-T-142 at 24 scenarios (top of the band), C001-T-141 at 7, C001-T-144 at 9 with 27 rows, all within the sizing rule of `10-strategy.md` §6. C001-RISK-034's 8 person-days match the five tasks.

### G3 readiness
Three majors (CR-89 to CR-91) and four minors are open. CR-89 needs P-01's answer on the
no-reproduction outcome of C001-T-139 (Q-d052repro-01); the other findings are planner and
test-designer edits with no new edge and no estimate change.
