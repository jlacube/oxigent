---
id: "C001-PLAN-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 20-plan
status: draft
reviewed_ids: all
---
# Critic report — CHG-001 20-plan

## Limitations

- **Checks run.** `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
  `sdd trace 001`: TR-01 to TR-08 at 100 % (439 REQ, 16 NFR, 101 tasks, 896 of 896 TS mapped),
  TR-11 task graph acyclic; open items 30 (the 26 spec markers plus the 4 ideation assumptions).
  `20-plan/85-open-items.md` lists 0 markers.
- **Read in full:** every top-level plan file (00-index, 10-strategy, 40-work-breakdown, 60-test-plan,
  70-risks, 75-rollout, 78-observability, handoff, questions-log), C001-ADR-001 to C001-ADR-005,
  C001-ADR-009, C001-ADR-010, the relevant parts of C001-ADR-004 and C001-OA-007, and 33 of the 101
  task files, sampled by risk with every milestone covered: M-01 C001-T-001 to C001-T-006,
  C001-T-008, C001-T-100; M-02 C001-T-011, C001-T-012, C001-T-020; M-03 C001-T-035, C001-T-043;
  M-04 C001-T-049, C001-T-052, C001-T-062, C001-T-063, C001-T-064; M-05 C001-T-069, C001-T-074;
  M-06 C001-T-077, C001-T-082 to C001-T-085, C001-T-088; M-07 C001-T-089, C001-T-090,
  C001-T-092, C001-T-096, C001-T-097, C001-T-099, C001-T-101. The frontmatter of all 101 tasks
  (estimates, `implements`) was checked with searches. C001-ADR-006 to C001-ADR-008 and the
  other OAs were read only where a finding needed them.
- **Not verifiable here:** the crate facts the ADRs mark "to verify" (no web access; they are
  C001-T-003's job); whether the npm package that `handoff.md:185` installs exists; whether the
  project repository is public. Estimates are judged by the scenario count and scope of each task,
  not measured.
- **Spec fixes made after the last spec re-review**, sampled where tasks depend on them: CR-19 is
  fixed (C001-TS-1301 and C001-TS-1304 now use `touch`); CR-21 is fixed (the Q-webfetch-02 row of
  C001-IF-012 §10; C001-ADR-009 point 1 and C001-T-062 cover "the two single metadata
  addresses"); C001-T-069 and C001-TC-070 cover the removed-directory case of CR-23. CR-20 and
  CR-22 were not re-checked.

## Summary
| Severity | Count |
|---|---|
| blocker | 0 |
| major | 7 |
| minor | 4 |

## Findings

### CR-1 — The spec revision task (C001-T-100) is narrower than the revision the plan relies on, and the plan overstates what P-01 decided
- **Severity:** major
- **Refs:** C001-T-100, C001-RISK-014, C001-REQ-0609, C001-REQ-0236, C001-IF-012, C001-IF-001, C001-T-011, C001-T-052, C001-T-064
- **Evidence:**
  - Done criterion of the revision: "Every row of Targets is recorded in the spec, citing its question or ADR" — `20-plan/50-tasks/T-100-spec-revision-after-foundation.md:68`. The Targets (lines 35–44) name only `builtin-tools.md` §2/§9/§10, `messages-api-usage.md` §2, `oxigent-cli.md`, the constraints, the C001-NFR-004 method, C001-COMP-005 and C001-REQ-0449. They name no `requirements.md` of CAP-02 or CAP-06, no `acceptance.md`, no C001-IF-001 section and no `errors.md`.
  - The test plan expects more: "The revision adds or adjusts these scenarios, and this plan then maps them to the named test case." — `20-plan/60-test-plan.md:321-322`; "C001-IF-012 §10; new requirement next to C001-REQ-0609" — `20-plan/60-test-plan.md:326`; "C001-IF-014 §2; new requirement next to C001-REQ-0236" — `20-plan/60-test-plan.md:328`; "C001-IF-012 §9 (replaces file descriptor 3), C001-IF-001 §11 (variable name)" — `20-plan/60-test-plan.md:330`.
  - The risk register treats that extra scope as a risk event: "or the revision changes an item beyond its row" — `20-plan/70-risks.md:31`.
  - ADR-derived items left out of the Targets: "A schema that needs look-around or backreferences fails with ERR-CFG-009, and the reason names the pattern." — `20-plan/20-decisions/ADR-004-json-schema-validator.md:66-67` (an engine-specific rejection of patterns that are valid JSON Schema, which no spec text states); "to record in the parity notes and architecture.md §6.1 at the next spec revision" — `20-plan/20-decisions/ADR-003-process-tree-handling.md:73`.
  - The test plan gives other timings for the revision: "spec revision of Q-specrev-01 (C001-T-100) applied or scheduled" (M-03 entry) and "the proxy-scheme scenarios of §10 added to C001-TC-009" (M-04 entry) — `20-plan/60-test-plan.md:278-279`. Meanwhile C001-T-011, the owner of C001-TC-009, closes in M-02.
  - Overstatement: "P-01 decided ten spec changes in questions-log Rounds 4 and 5" — `20-plan/handoff.md:46-47`. Several sub-cases are only planner proposals, for example "(planner's proposal: the directory stays unchanged; the approved text does not state this case for fd 3 either)" — `20-plan/50-tasks/T-100-spec-revision-after-foundation.md:37`. One of them is already decided in a task: "(an `EXIT` trap set in the prelude also covers a command that calls `exit`)" — `20-plan/50-tasks/T-052-bash-shell-state.md:51`. The test plan still leaves that case to the revision: "add the row "cd sub && exit 0" so that a command ending with `exit` still reports its final directory, or state that it reports none" — `20-plan/60-test-plan.md:330`.
- **Why it matters:** The ordering itself is safe. Every task that builds a revised behaviour depends on C001-T-100, and the hand-off forbids building from the old wording. But C001-T-100 can be reported done after amending only the interface sections. The body cap, the proxy-scheme error and the temporary-file mechanism would then be built and tested (C001-T-011, C001-T-064, C001-T-052) with no requirement, acceptance criterion or scenario in the spec. TR-06 and TR-08 would still read 100 % because the new behaviours have no IDs, and DOD-G-06 would be met only on paper. The M-03 and M-04 entry rows let the revision slip past M-01, which contradicts the M-01 exit criterion. P-01 could approve G3 believing every sub-case is decided, when the revision gate will still ask them.
- **Suggested fix:** Extend the Targets of C001-T-100 to the full revision scope:
  - the new requirements next to C001-REQ-0609 and C001-REQ-0236, with their AC and TS in the CAP-02, CAP-05, CAP-06 and CAP-12 acceptance files;
  - C001-IF-001 §11 (the variable name);
  - the `errors.md` row of `too_large` for WebFetch;
  - the C001-ADR-004 item 6 pattern-engine rule;
  - the C001-ADR-003 residual risks for architecture §6.1.

  Add these done criteria: "every new behaviour has REQ, AC and TS" and "the test plan maps the new TS and the dependent tasks' `verified_by` lists them". Change the C001-RISK-014 trigger to "beyond the Targets". Make the test-plan entry rows say "C001-T-100 done (M-01 exit)". Say in `handoff.md` and `10-strategy.md` §4 that the sub-cases marked "planner's proposal" are decided by P-01 at the revision. Drop the `EXIT`-trap decision from C001-T-052 until then.
- **Status:** open

### CR-2 — Two tasks build contradictory behaviour for an unsupported proxy scheme
- **Severity:** major
- **Refs:** C001-T-011, C001-T-063, C001-ADR-009, C001-ADR-001, C001-IF-014, C001-REQ-0629
- **Evidence:**
  - "a proxy variable (`HTTP_PROXY`, `HTTPS_PROXY` or their lowercase forms) whose value is not an `http` or `https` URL is a configuration error at session start that names the variable" — `20-plan/50-tasks/T-011-connection-seam-tls-proxy.md:30`
  - "4. Unsupported proxy schemes give `network_failure` naming the proxy." — `20-plan/50-tasks/T-063-webfetch-redirects-deadline-proxy.md:50`
  - "Any other proxy scheme gives `network_failure` naming the proxy." — `20-plan/20-decisions/ADR-009-webfetch-networking.md:106-107`
  - "The client is rebuilt when a turn-start reload changes the merged proxy variables." — `20-plan/20-decisions/ADR-001-messages-api-client-and-tls.md:86`
  - "state the outcome when the variable holds an unsupported scheme, since C001-ADR-009 point 4 gives `network_failure` on the WebFetch proxy path" — `20-plan/60-test-plan.md:328`
- **Why it matters:** Q-proxyscheme-01 made the value a configuration error, but C001-ADR-009 point 4 was not superseded, and C001-T-063 builds the opposite outcome on the shared rule function. A value introduced by a turn-start reload (the `env` settings key) gets past the start-time check. Under C001-ADR-001 the rebuilt model client would then fail and retry, or WebFetch would report `network_failure`. Neither task nor C001-T-100 decides that case. The phrase "naming the proxy" also risks echoing a proxy URL with credentials in its user info, which C001-T-011 forbids ("never its value", line 54; C001-NFR-003).
- **Suggested fix:** Move the scheme check into the shared proxy rule function of C001-T-011 so that every evaluation, start and reload, gives the same outcome. Remove step 4 from C001-T-063, or rewrite it to that outcome. Add the reload case and the WebFetch proxy path to the C001-IF-014 §2 Target of C001-T-100. Record a superseding note on C001-ADR-009 point 4. See question Q-proxyscheme-02.
- **Status:** open

### CR-3 — The stderr-escaping and terminal tasks verify scenarios that only later tasks, which depend on them, can run
- **Severity:** major
- **Refs:** C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-086, C001-T-087, C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1311, C001-TS-1312, C001-TS-1313, C001-TS-1320, C001-TS-1321, C001-TC-084, C001-TC-085
- **Evidence:**
  - "depends_on: [C001-T-078]" with "verified_by: [C001-TS-1301, C001-TS-1302, C001-TS-1303, C001-TS-1304, C001-TS-1320, C001-TS-1321]" and the done criterion "All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)" — `20-plan/50-tasks/T-082-cli-stderr-escaping.md:9,12,55`
  - C001-TS-1301 needs the terminal approval prompt: "When the user runs oxigent "Do it" with a terminal and answers "n" at the approval prompt" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:740`. C001-TS-1303 needs the trust question: "Then the trust question on standard error shows a visible escape sequence in place of U+202E" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:772`. C001-TS-1320 and C001-TS-1321 need the stderr warning and error reporting that C001-T-087 builds (`20-plan/78-observability.md:22-24`).
  - "depends_on: [C001-T-003, C001-T-077, C001-T-082, C001-T-100]" while `verified_by` holds C001-TS-1311, C001-TS-1312 and C001-TS-1313 — `20-plan/50-tasks/T-083-cli-terminal-module.md:9,12`. Those scenarios need a line-based conversation, the approval prompt and the trust question: "types "n" and a line feed after the approval prompt appears" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:941`.
  - The prompts come later in the graph: "depends_on: [C001-T-045, C001-T-046, C001-T-084]" — `20-plan/50-tasks/T-085-cli-permission-prompts.md:9`. C001-T-084 and C001-T-086 depend on C001-T-083 (`20-plan/40-work-breakdown.md:467,469`), so C001-T-082 precedes C001-T-083, which precedes C001-T-084, which precedes C001-T-085 and C001-T-086.
  - C001-TC-084 and C001-TC-085 name only C001-T-082 and C001-T-083 as owners, with no "extended by" task — `20-plan/60-test-plan.md:182-183`.
- **Why it matters:** The done criteria of C001-T-082 and C001-T-083 cannot be met when those tasks finish. An implementer either leaves the tasks open until M-06 is nearly over, which breaks the graph and the hand-off order, or marks them done with failing or missing tests. In the second case the escaping of prompt text and the typed-ahead discard, two of the security-relevant CLI behaviours, are checked only by whoever remembers to add the tests later.
- **Suggested fix:** Move C001-TS-1301, C001-TS-1302 and C001-TS-1304 to C001-T-085, C001-TS-1303 to C001-T-086, and C001-TS-1320 and C001-TS-1321 to C001-T-087. Move C001-TS-1311 and C001-TS-1312 to C001-T-085 and C001-TS-1313 to C001-T-086. Alternatively, keep the scenarios with C001-T-082 and C001-T-083 and name those tasks as extenders in the Task column of C001-TC-084 and C001-TC-085. Give C001-T-082 and C001-T-083 module-level verification (unit and property tests of the escape function, injected console-mode results) as their own done criteria.
- **Status:** open

### CR-4 — The milestone gating rule contradicts the critical path, the parallel tracks and the effort statement
- **Severity:** major
- **Refs:** C001-M-01, C001-M-03, C001-M-04, C001-M-05, C001-T-100, C001-RISK-002, C001-RISK-014
- **Evidence:**
  - "A milestone starts only when the previous one meets its exit criterion in `10-strategy.md` §3 and its pre-release is tagged (`75-rollout.md`)." — `20-plan/handoff.md:61-62`
  - "C001-M-01 additionally waits for C001-T-100 (spec revision, G2 and G3 approved again) before the next milestone starts." — `20-plan/75-rollout.md:30-31`
  - "C001-T-100 (spec revision) finishes on day 3 and gates C001-T-011, which then ends on day 5 together with C001-T-012" — `20-plan/40-work-breakdown.md:508-509`. That schedule starts the M-02 task C001-T-012 before C001-T-008 ends M-01 on day 5.
  - "Two parallel tracks after the agent-loop milestone | The permissions and settings tasks (C001-T-031 to C001-T-047) and the process-runner and network tasks (C001-T-048, C001-T-049, C001-T-062, C001-T-063) share no files" — `20-plan/10-strategy.md:56`. The second group are M-04 tasks.
  - "The critical path of `40-work-breakdown.md` is 28.5 days; with two implementers the M-03 and M-04 tracks overlap." — `20-plan/10-strategy.md:107-109`. The chain (lines 488–506) goes from C001-T-066 (M-04) straight to C001-T-079 (M-06) and skips M-05.
- **Why it matters:** The implementer gets two incompatible instructions: serial milestones in the hand-off and rollout, overlapping milestones in the strategy and work breakdown. Under the stated gating rule, with unlimited staff inside each milestone, the longest chain is about 50 days, not 28.5. Serial milestones also remove the RK-2 mitigation "two parallel tracks". C001-T-100 then gates all of M-02, not just C001-T-011, so the critical-path note understates C001-RISK-014. No staffing level is stated. With 121 person-days, one implementer means about 121 working days and two mean at least 61, so the 28.5-day figure gives P-01 no usable calendar estimate.
- **Suggested fix:** Pick one rule. Either let tasks start as soon as their dependencies are done, with milestones as release and tag points only (then reword `handoff.md:61-62` and `75-rollout.md:30-31`), or keep serial milestones and recompute the critical path. State the assumed number of implementers and the calendar duration that follows from it. Give C001-T-100 a calendar allowance for the spec critic review and the G2 and G3 re-approvals. See question Q-staffing-01.
- **Status:** open

### CR-5 — Several estimates do not fit the scale, which makes the effort figure and the RK-2 trigger unreliable
- **Severity:** major
- **Refs:** C001-T-097, C001-T-096, C001-T-002, C001-T-042, C001-T-073, C001-T-100, C001-RISK-002, C001-RISK-008
- **Evidence:**
  - "Estimates: S ≤ ½ day, M ≤ 1 day, L ≤ 2 days." — `20-plan/40-work-breakdown.md:10`
  - C001-T-097 is "estimate: L" (`20-plan/50-tasks/T-097-evaluation-harness.md:15`) and adds "| add | `eval/scenarios/` › scenario repositories and checks | From the test plan |" (line 38). The test plan defines 20 of them: "Each scenario is a repository snapshot under `eval/scenarios/<label>/`, a one-shot prompt, and a completion check script that exits 0 on success." — `20-plan/60-test-plan.md:288-289`. That is 20 repositories, 20 check scripts, a harness, a workflow and 120 agent runs within 2 days. The task file still says "Scenario set: defined in the test plan (later step)" (line 30).
  - C001-T-096 (L) writes "one driver per scenario that runs both sides" for 17 `@oracle` scenarios — `20-plan/50-tasks/T-096-oracle-harness.md:15,45`.
  - C001-T-073 (M) owns C001-TC-074 with 23 scenarios and C001-T-042 (M) owns C001-TC-040 with 21 scenarios, a `linux-root` container case included — `20-plan/60-test-plan.md:126,168`. The hand-off requires tests first (`20-plan/handoff.md:35-37`).
  - C001-T-002 (L) sets up 15 jobs in two workflow files: 11 pull-request jobs, `nfr` and `bench`, and the scheduled `audit` and `slow-tests` (`20-plan/50-tasks/T-002-ci-pipeline.md:35-37`). C001-T-100 (M) covers a spec revision, a spec critic review, two gate approvals and edits to ten plan files (`20-plan/50-tasks/T-100-spec-revision-after-foundation.md:52-58`).
  - "A milestone takes more than 1.5 times the sum of its task estimates" (C001-RISK-002 trigger) — `20-plan/70-risks.md:19`
  - "The report shows at least 20 scenarios and a ratio ≥ 80 % (C001-DOD-031)" — `20-plan/50-tasks/T-097-evaluation-harness.md:58`. No task or time is set aside for reworking prompts if the ratio is lower (C001-RISK-008 has only a trigger).
- **Why it matters:** The 121 person-days shown to P-01 understate the work. The RK-2 trigger will fire on milestones whose tasks were never sized to fit, so it stops signalling a real stall. C001-T-097 can stay open indefinitely, because its done criterion is an NFR pass and no remediation work is planned.
- **Suggested fix:** Split C001-T-097 into "harness and scenario format", "scenario repositories ev01–ev10", "scenario repositories ev11–ev20" and "evaluation run and report". Split C001-T-096 into the harness and two driver batches. Split C001-T-002 into the pull-request jobs and the `nfr`, `bench` and scheduled jobs. Re-estimate tasks with more than about 12 scenarios at M, or split them. Add a time-boxed prompt-iteration task (or an explicit contingency) between C001-T-097 and C001-T-099. Then recompute the totals in `10-strategy.md` §6.
- **Status:** open

### CR-6 — The pseudo-terminal and Windows console-event dependency of the CLI test harness is left to the implementer
- **Severity:** major
- **Refs:** C001-T-077, C001-CON-16, C001-T-003, C001-ADR-010
- **Evidence:**
  - "| add | `crates/oxigent-it/src/cli/pty.rs` › pseudo terminal backend | Dev-dependency chosen and justified here (Principle 7), checked by `cargo deny` |" and "SIGINT and SIGTERM on Unix; console control events on Windows" — `20-plan/50-tasks/T-077-pty-cli-harness.md:37-38`
  - "no task picks a new library on its own" — `20-plan/10-strategy.md:20-21`; "No `unsafe` code (C001-CON-16) and no library choice outside the ADRs." — `20-plan/handoff.md:40`
  - Workspace crates use "safe APIs of `std` (for example `CommandExt::process_group`) or a vetted dependency chosen in 20-plan" — `10-spec/60-architecture/constraints.md:17`
- **Why it matters:** `oxigent-it` is a workspace crate, so C001-CON-16 binds it. ConPTY creation and sending console control events to a child have no safe `std` API. Without a vetted crate the implementer must write `unsafe` code, which breaks Principle 2 without an ADR, or choose an unreviewed crate that C001-T-003 never verified, against the plan's own rule. The harness gates every CAP-12 scenario and the CLI half of C001-NFR-002 (C001-T-090). A late discovery that ConPTY cannot deliver the needed control events would stall all of M-06.
- **Suggested fix:** Add an ADR, with an options analysis, for the pseudo-terminal backend and Windows control-event delivery: candidate crates, licence, RustSec state, whether ConPTY input of `0x03` covers Ctrl+C, and how the termination signal is delivered on Windows. Add its to-verify items to C001-T-003 and its fallback to `10-strategy.md` §5. If it is cheap, move the self-test of C001-T-077 earlier (M-01 or M-02) so the risk surfaces before M-06.
- **Status:** open

### CR-7 — Several "to verify" items have no fallback, but the hand-off says a failed check applies the §5 fallback and "nothing else changes"
- **Severity:** major
- **Refs:** C001-ADR-003, C001-ADR-004, C001-ADR-009, C001-ADR-010, C001-RISK-020, C001-T-003, C001-T-049
- **Evidence:**
  - "that its Job Object wrapper starts the child suspended, assigns it, resumes it, and waits until the job is empty;" (to verify) — `20-plan/20-decisions/ADR-003-process-tree-handling.md:99-100`. The options analysis would keep the crate even if this fails: "Even if verification showed that `process-wrap` assigns after spawn (correctness 3, A = 3.75), A would still lead C." — `20-plan/20-decisions/OA-007-process-tree-handling.md:118-119`
  - The risk mitigation assumes the fact holds: "Suspended-start Job Object assignment and group signalling through process-wrap (C001-T-049)" — `20-plan/70-risks.md:37`
  - "the existence and safety of `winapi_util::console::mode` and its standard-error handle;" and "the Windows console's handling of a partial line when no read is pending." — `20-plan/20-decisions/ADR-010-terminal-input-and-vt.md:96,102`
  - `10-strategy.md` §5 (lines 95–104) lists eight conditional items. None covers these, nor hyper's `CONNECT` upgrade (C001-ADR-009 follow-up 1) or a `jsonschema` build without `reqwest`/`resolve-file` (C001-ADR-004 follow-up).
  - "A failed check applies the fallback of `10-strategy.md` §5; nothing else changes." — `20-plan/handoff.md:55`
- **Why it matters:** If `process-wrap` assigns the Job Object after spawn, children can escape the job. C001-NFR-002 and C001-REQ-0518 then fail intermittently on Windows, and the only "fallback" is silently accepting the race. If the console drain does not remove a partial line, C001-REQ-1244 fails on Windows consoles. In both cases the implementer has no instruction, and the plan does not say whether P-01 must decide (for example a C001-CON-16 revision, as for `crossterm_winapi`).
- **Suggested fix:** For every to-verify item of the ten ADRs, give C001-T-003 (or the task that verifies it) an outcome rule: the fallback, or "stop and raise to P-01", or "accepted residual risk" with the parity note. Add the missing rows to `10-strategy.md` §5, at least the `process-wrap` suspended start (with the P-01 decision it would need), the Windows console partial line and the console-mode API. Make C001-RISK-020's mitigation conditional on the C001-T-003 outcome.
- **Status:** open

### CR-8 — The M-03 exit criterion cannot be met: two CAP-07/CAP-08 scenarios are built in later milestones
- **Severity:** minor
- **Refs:** C001-M-03, C001-TS-0762, C001-TS-0811, C001-T-059, C001-T-079
- **Evidence:**
  - "Every non-`@oracle` scenario of C001-CAP-07 and C001-CAP-08 and the web-rule scenarios of C001-T-044 pass" — `20-plan/10-strategy.md:63`
  - C001-TS-0762 ("Scenario Outline: C001-TS-0762 — Denied files hidden from results", `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1152`) is run only by C001-TC-059 of C001-T-059 in M-04 — `20-plan/60-test-plan.md:149`
  - C001-TS-0811 ("Scenario: C001-TS-0811 — CLI run applies user, project and local layers", `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:205`) is run only by C001-TC-080 of C001-T-079 in M-06 — `20-plan/60-test-plan.md:178`
- **Why it matters:** Step 1 of the release procedure checks the exit criterion literally, so the `v0.1.0-alpha.3` tag cannot be cut as written, or it is cut against an unmet criterion.
- **Suggested fix:** Exclude C001-TS-0762 and C001-TS-0811 from the M-03 exit criterion and name them in the M-04 and M-06 exits, or phrase the exit by the M-03 test cases (C001-TC-029 to C001-TC-045), as `60-test-plan.md` §8 already does.
- **Status:** open

### CR-9 — The 26 spec assumptions are tracked by one risk whose confirmation comes after all code depends on them
- **Severity:** minor
- **Refs:** C001-RISK-017, C001-AS-04, C001-T-065, C001-T-096
- **Evidence:**
  - "P-01 confirms the list before the implementation gate" — `20-plan/70-risks.md:34`
  - "Server-side WebSearch through the Messages API is available to the user's account (ideation §10, C001-R-003) | WebSearch falls back to a client-side provider or moves to a later change" — `10-spec/10-context/scope.md:46`. No task checks it before the oracle run of C001-T-096 in M-07. The only other plan mention of A-1 to A-4 is C001-RISK-017 itself.
- **Why it matters:** C001-RISK-017 covers all 26 markers, which meets the brief's tracking check, but its mitigation runs at the end. If P-01 rejects a question-based assumption (for example Q-permupdate-01 or Q-resumecwd-01) at the implementation gate, the code of M-03 and M-05 has to be reworked. If C001-AS-04 is wrong, C001-T-065 and part of the evaluation set (ev10) lose their basis, a scope change found in the last milestone.
- **Suggested fix:** Have P-01 confirm or replace the assumption list during the C001-T-100 revision, which already needs a G2 re-approval. Add an opt-in real-API check of server-side WebSearch to C001-T-065, or to an early manual run, before M-04 closes.
- **Status:** open

### CR-10 — NFR-001 and the mock-drift risk get their first evidence in the last milestone
- **Severity:** minor
- **Refs:** C001-NFR-001, C001-T-089, C001-RISK-007, C001-T-096, C001-T-012
- **Evidence:**
  - "C001-TC-091; skips with a printed notice until the benchmark exists; p95 reporter and 5 ms gate from C001-T-089 on" — `20-plan/60-test-plan.md:260`; C001-T-089 is in M-07 (`20-plan/50-tasks/T-089-nfr001-benchmark.md:7`).
  - `70-risks.md` (lines 16–42) has no risk for C001-NFR-001, while C001-NFR-002, C001-NFR-003, C001-NFR-006, C001-NFR-012 and C001-NFR-016 each have one.
  - C001-RISK-007 mitigation: "`@oracle` runs against the real API with a real key (C001-T-096)" — `20-plan/70-risks.md:24`; the `oracle` job runs "before the implementation gate" — `20-plan/60-test-plan.md:263`.
- **Why it matters:** The 5 ms p95 budget includes settings and session I/O and permission evaluation, which M-03 and M-05 build. A miss found in M-07 means rework across those crates under the release deadline. Six milestones are built against an own mock, and C001-RISK-007's trigger can fire only at the end.
- **Suggested fix:** Add a C001-NFR-001 risk. Let C001-T-089's benchmark run scenarios (a) and (b) from the M-02 exit onwards, with information-only reporting until the gate. Add a one-request opt-in smoke run against the real Messages API (same secret handling as the `oracle` job) to the M-02 release procedure.
- **Status:** open

### CR-11 — CI jobs, fixtures and evidence locations disagree between the test plan, the observability plan and the tasks
- **Severity:** minor
- **Refs:** C001-T-002, C001-T-092, C001-T-011, C001-T-063, C001-T-008, C001-T-101, C001-NFR-008, C001-TC-009
- **Evidence:**
  - Required checks per observability: "`fmt`, `clippy`, `test` (three-OS matrix), `test-windows-no-gitbash`, `msrv`, `deny`, `coverage`, `metadata`, `semver`, `doc`" — `20-plan/78-observability.md:55-57`. The test plan lists `test-linux-root` as required "yes" — `20-plan/60-test-plan.md:253`.
  - C001-NFR-008 evidence: "Scheduled `@slow` artifact `kill-injection-report` per platform" — `20-plan/78-observability.md:43`. The test plan runs it in the `nfr` job on push and nightly — `20-plan/60-test-plan.md:259`.
  - "| modify | `.github/workflows/ci.yml` › job `release-features`" — `20-plan/50-tasks/T-092-nfr006-network-isolation.md:39`. The test plan says "C001-T-092 switches on the release-build feature check of `deny`" — `20-plan/60-test-plan.md:268`.
  - The `net` fixture with "a recording proxy that refuses and records every request" is built by "C001-T-011, C001-T-062, C001-T-063" — `20-plan/60-test-plan.md:43`, and C001-TC-009 of C001-T-011 uses it (line 91). But only C001-T-092 (M-07) has it as a Target: "| add | `crates/oxigent-it/src/recording_proxy.rs` › refusing recording proxy" — `20-plan/50-tasks/T-092-nfr006-network-isolation.md:38`.
  - "Copy the schema files into `schemas/v1/` with a CI check that they stay byte-identical to the spec files." — `20-plan/50-tasks/T-008-schema-harness.md:46`. C001-T-101 then moves the change folder: "Moved to `.sdd/_archive/` by `sdd archive 001`" — `20-plan/50-tasks/T-101-archive-change.md:37`.
- **Why it matters:** An implementer following one file builds a different pipeline from one following another. The recording proxy has no owner when C001-T-011 and C001-T-063 need it. The schema check breaks on the first pull request after the archive.
- **Suggested fix:** Align `78-observability.md` §2–§3 with `60-test-plan.md` §7 (add `test-linux-root`; NFR-008 in the `nfr` job). Name one job for the release-feature check in C001-T-002, C001-T-092 and the test plan. Make C001-T-011 the owner of the recording proxy file. Point the C001-T-008 check at a path that survives the archive (`.sdd/_living/` or the archived folder), or have C001-T-101 update it.
- **Status:** open

## Rubric
| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 439 / 439. Spot checks of the non-building tasks (C001-T-001, C001-T-003, C001-T-012, C001-T-077, C001-T-099, C001-T-100, C001-T-101) found each of their requirements also implemented by a building task. Behaviours added by the revision have no requirement yet (CR-1) |
| plan | P2 Each task has targets, verification and done-checks | CR-3 (done criteria of C001-T-082 and C001-T-083 unreachable), CR-5 (C001-T-097 done criterion depends on unplanned rework) |
| plan | P3 Dependency graph acyclic, milestones coherent | CR-4, CR-8 (TR-11 acyclic: yes; the critical-path arithmetic of 28.5 days checks out against the edges) |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 896 / 896; levels, environments, tags, `@oracle` and evaluation handling in `60-test-plan.md` §1–§9. The new scenarios of the revision are covered by CR-1 |
| plan | P5 Risks cover the hotspots touched | CR-7, CR-9, CR-10 |
| plan | P6 Rollout and rollback stated | pass: per-milestone pre-releases, `publish = false` in every manifest with a `metadata` job check, no publish or announcement before the RK-1 review, rollbacks C001-RB-001 to C001-RB-005, including the rejected-revision case C001-RB-003 |
| plan | P7 ADRs for every remaining technical decision | CR-6 (pseudo-terminal backend), CR-2 (C001-ADR-009 point 4 not superseded) |
| domain/architecture | D5 Decisions with alternatives recorded | pass: C001-ADR-001 to C001-ADR-010 each cite an OA with 4–5 candidates, ≥ 2 presented options, P-01's verbatim answer and consequences |
| brief | Strategy and milestones: tested increments (RK-2) | CR-4, CR-8 |
| brief | Constitution fit: Principle 2, Principle 7, forbidden list | pass for the ADRs: no `unsafe` in workspace code, copyleft candidates rejected (`html2md`, `yash-syntax`), OpenSSL, native-tls and `aws-lc-sys` banned, RustSec checks scheduled. CR-6 for the harness dependency |
| brief | "To verify" items scheduled with fallbacks | CR-7 (scheduled in C001-T-003, C001-T-004, C001-T-005, C001-T-014, C001-T-065, C001-T-083; fallbacks incomplete) |
| brief | Test plan: levels, environments, CI jobs, oracle and evaluation | pass with CR-11 (job and fixture inconsistencies) |
| brief | Observability: one entry per NFR | pass: 16 rows for C001-NFR-001 to C001-NFR-016, each with signal, task, DoD item and location; CR-11 for two location mismatches |
| brief | Hand-off: implementer can start | pass with CR-4 (contradictory milestone rule): reading order, rules, ordered task list, reporting protocol and definition of done are present |
| brief | Deferred spec revision: ordering safe and honest | CR-1 (ordering safe for every dependent task; scope and "decided by P-01" overstated), CR-2 |
| brief | Work items beyond the approved spec | CR-1 (C001-ADR-004 pattern-engine rejection; `EXIT`-trap case in C001-T-052), CR-2 (C001-T-063 `network_failure`) |
| brief | 26 spec assumptions tracked as risks | CR-9 (tracked by C001-RISK-017; confirmation too late) |

Rubric sections ideation, stories, requirements, NFRs, acceptance, DoD and index judge the spec
and ideation phases; they do not apply to this plan review.
