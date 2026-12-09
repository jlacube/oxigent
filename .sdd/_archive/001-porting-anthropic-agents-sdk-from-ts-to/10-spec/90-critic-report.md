---
id: "C001-SPEC-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 10-spec
status: draft
reviewed_ids: [C001-REQ-1113, C001-REQ-1114, C001-REQ-1106, C001-REQ-0532, C001-NFR-003, C001-REQ-0236, C001-REQ-0237, C001-AC-1113.1, C001-TS-1138, C001-AC-1114.1, C001-TS-1139, C001-TS-1140, C001-TS-1141, C001-AC-0236.1, C001-TS-02076, C001-AC-0237.1, C001-TS-02078, C001-US-1102, C001-DOD-011, C001-DOD-016, C001-DOD-017, C001-DOD-032, C001-IF-001, C001-IF-011, C001-IF-012, C001-IF-014, C001-COMP-009, C001-COMP-010, C001-COMP-016, C001-CON-15, C001-CON-16, C001-REQ-0242, C001-REQ-0775, C001-REQ-0815, C001-REQ-1105, C001-TS-1110, C001-CAP-02, C001-CAP-11]
---
# Critic report — CHG-001 10-spec

## Revision re-review — D-066 and the C001-DOD-017 observations (2026-12-09)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Findings are the critic's, condensed. Statuses and the post-fix check are the conductor's.*

**Scope.** `git diff a0dcb76 -- 10-spec/`. P-01's Round 57 answers: Q-d066-01, Q-dodreview-01, Q-dod017obs-01.

**Checks (critic).**
- Lint: only the expected TR-06 and TR-08 errors.
- The lookup rule reads the same across the requirement, C001-IF-012 §9 item 7, the glossary, C001-COMP-009 and -016, C001-DOD-032 and the session-start sequence.
- O2 passes.
- The C001-CON-15 breach is a code fix; the constraint text stays as it is.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 3 | 9 |

| ID | Severity | Finding | Status |
|---|---|---|---|
| CR-151 | major | "URLs in texts" left the user info visible in malformed ERR-CFG-016 values (`http//u:p@x` and similar) | resolved: errors.md rule 1 masks the whole value up to its last `@`; rule 2 keeps `://` for other texts; rows added to TS-02076 and TS-02078 |
| CR-152 | major | `Options` `Debug` printed `base_url` unmasked; the rule covered only error and diagnostic texts | resolved: C001-IF-001 §3 states the masking; the scope of "URLs in texts" includes `Debug` of public options types |
| CR-153 | major | TS-1141 checked "at most once per process", which no requirement stated | resolved: new C001-REQ-1115 and C001-AC-1115.1 (TS-1141 as an outline, new TS-1142 for a stopped lookup) |
| CR-154 | minor | Blank output gave `macOS `/`Linux `, not `unknown`; the Linux file was not named | resolved: C001-REQ-1114 covers a blank Linux file (TS-1140 row); the rationale names the code fix; `/proc/sys/kernel/osrelease` is named |
| CR-155 | minor | C001-CON-15 Affects left out C001-COMP-009 and -016; the outcome of a stopped lookup was open | resolved: Affects updated; C001-IF-012 §9 item 7 and C001-REQ-1115 say a stopped run is not kept |
| CR-156 | minor | `cmd /C ver` without `/D` runs the user's AutoRun commands | resolved: `cmd /D /C ver` everywhere, in C001-DOD-032 and the TS-1138 note |
| CR-157 | minor | TS-1139's expected values pointed to TS-1110 | resolved: compared with a block built in the same job without the seam |
| CR-158 | minor | TS-1138 could not reach the probe through `OXI_PROBE` | resolved: the probe is named by its Windows path; the conventions note that `OXI_PROBE` does not apply |
| CR-159 | minor | No component realized C001-REQ-1114; "three code paths"; the session-start guard | resolved: COMP-009 Realizes and the IF-012 register list REQ-1114 and -1115; "four code paths"; guard corrected |
| CR-160 | minor | "URLs in texts" reached command output (ERR-TOOL-019) | resolved: limited to texts the runtime composes and library error texts; tool output passes through unchanged |
| CR-161 | minor | Secret kinds overlapped for `ANTHROPIC_BASE_URL` and the proxy variables set through `env` | resolved: C001-NFR-003 counts only their user info as secret, from any source |
| CR-162 | minor | Q-d066-01 and Q-dod017obs-01 lacked candidate counts and rejected candidates | resolved: added in Round 57 |

**Post-fix check (conductor, 2026-12-09).**
- `sdd lint 001` reports 0 errors.
- Trace is 100 % (497 REQ, 1103 TS). The plan links are in place: C001-T-072 implements C001-REQ-1113 to -1115, and C001-TC-125 maps TS-1138 to TS-1142.
- Two conductor edits:
  - the errors.md rule 1 example now uses `ftp://u:p q@x`, because an `https` value with a space passes the parser;
  - the architecture §6.2 note says that the rework removes the lookup's own runtime.
- Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set (D-062 and Windows line reader)

[C001-TS-0816, C001-IF-004, C001-AC-0814.1, C001-REQ-0814, C001-US-0802, C001-REQ-0232, C001-REQ-0234, C001-DOD-002, C001-DOD-008, C001-DOD-035, C001-REQ-1208, C001-REQ-1209, C001-REQ-1211, C001-REQ-1232, C001-REQ-1239, C001-REQ-1240, C001-REQ-1242, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-AC-1209.1, C001-AC-1211.1, C001-AC-1243.1, C001-AC-1244.1, C001-AC-1268.1, C001-TS-1229, C001-TS-1294, C001-TS-1295, C001-TS-1310, C001-TS-1311, C001-TS-1312, C001-TS-1313, C001-TS-1324, C001-TS-1372, C001-US-1203, C001-US-1204, C001-US-1205, C001-COMP-015, C001-DOD-012, C001-DOD-037]

## Revision re-review — D-062 and the Windows line reader (2026-12-08)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Scope, checks, findings and wording are the critic's, condensed. Statuses are the conductor's.*

**Scope.** C001-TS-0816 (D-062) and C001-IF-004 "Terminal input": the Windows bullet and the new paragraph "Line reading on a Windows console". The basis is P-01's answers Q-d052fix-01 and Q-adr010-01 (20-plan Round 34) and impl-0049, impl-0051, cnd-0040, impl-0052.

**Checks run (critic).**
- Lint 0/0. TR-01 to TR-08 are at 100 %, and TR-11 confirms the task graph is acyclic.
- D-062: `claude-haiku-5-5` has prices in the release table (`crates/oxigent-model/data/model-table.json:270-299`), so no C001-REQ-0234 warning fires. Pass, apart from CR-149 and CR-150.
- IF-004 against CAP-12, pass:
  - echo to `CONOUT$` (C001-REQ-1208, 1232, 1242);
  - console mode unchanged (1211, 1239, 1240);
  - nothing read during a turn (1243, 1245);
  - the console drain (1244 on a console).
- Findings: CR-146 (mintty), CR-147 (line content), CR-148 (end-of-input key).

**Limitations.** No cargo command and no Windows run. The code was read only to understand the text.

### Summary
| blocker | major | minor |
|---|---|---|
| 1 | 1 | 3 |

### CR-146 — Under mintty, "one line per request" leaves whole typed-ahead lines in the pipe, where the next prompt reads them as its answer
- **Severity:** blocker · **Refs:** C001-IF-004, C001-REQ-1244, C001-REQ-1243, C001-COMP-015
- **Evidence:**
  - The new text: "the reader reads standard input as text, one line per request" (`oxigent-cli.md:154-155`).
  - "a line typed ahead can never approve, deny or trust" (`:114-115`).
  - Architecture §6.1 accepts only a partial line under mintty (`architecture.md:251`).
  - C001-REQ-1244 (`CAP-12-cli-app/requirements.md:250`).
  - The code waits for a request on every Windows source (`input.rs:102-105`, `:85`).
- **Why it matters:** a line such as "a" typed during a turn stays in the pipe. The next approval prompt reads it as "allow always", with no ERR-CLI-009 notice.
- **Suggested fix:** P-01's answer to Q-minttyahead-01.
- **Status:** resolved. P-01 answered "Read ahead on a pipe (Recommended)" (Round 56). In IF-004, on a non-console stdin the reader reads each line as it arrives, also during a turn. Those lines enter the type-ahead queue and are dropped at a prompt with ERR-CLI-009. The Best-effort bullet now matches §6.1, so only a partial line survives. The code follows under C001-T-139 (cnd-0043).

### CR-147 — The contract does not say which key events give which characters of the line
- **Severity:** major · **Refs:** C001-IF-004, C001-REQ-1209, C001-AC-1209.1, C001-REQ-1245
- **Evidence:** `oxigent-cli.md:143-151` states echo, Backspace, Enter and the dropped extras only. The code (`line_editor.rs`) decides several cases on its own:
  - control characters, Esc and a Ctrl+Z after the first position;
  - Alt+numpad and surrogate pairs;
  - the repeat count;
  - line feed.
- **Why it matters:** a tester cannot derive the expected user message for such input.
- **Suggested fix:** one bullet that states the key-to-character rules.
- **Status:** resolved. IF-004 now states the rules:
  - repeat count;
  - Alt+numpad release;
  - surrogate pairs, with a lone half adding nothing;
  - Backspace/Ctrl+H, erasing one cell of echo, with the cosmetic limit stated;
  - leading Ctrl+Z;
  - Enter/Ctrl+M;
  - control characters U+0000–U+001F and U+007F–U+009F except Tab.

  The conductor set the U+007F–U+009F range, consistent with the escape rule of IF-004 "Output". The code still adds U+007F–U+009F, and the fix follows under C001-T-139 (standing approval, cnd-0044).

### CR-148 — TS-1229 and TS-1372 name Ctrl+D as end of input, which a Windows console does not treat as end of input
- **Severity:** minor · **Refs:** C001-TS-1229, C001-TS-1372, C001-REQ-1211, C001-DOD-012
- **Evidence:** "ends standard input (Ctrl+D)" (`CAP-12-cli-app/acceptance.md:435`, `:2466`) against IF-004's Ctrl+Z rule (`oxigent-cli.md:150`).
- **Suggested fix:** "ends standard input (Ctrl+D; on Windows a line that starts with Ctrl+Z, then Enter)".
- **Status:** resolved. TS-1229 and TS-1372 are fixed, and TS-1379 and TS-1381 carry the same wording.

### CR-149 — TS-0816's "no warning" depends on a model-table entry that its Given does not state
- **Severity:** minor · **Refs:** C001-TS-0816, C001-REQ-0234, C001-DOD-035
- **Evidence:** `CAP-08-settings-and-workspace-trust/acceptance.md:275`, `:278`. CAP-02 states the same precondition explicitly (`CAP-02-model-client-and-auth/acceptance.md:1255`).
- **Suggested fix:** add "And the release's model table gives prices for "claude-haiku-5-5"" to the Given.
- **Status:** resolved. The Given now states it.

### CR-150 — C001-AC-0814.1 says ten keys; C001-REQ-0814 lists eleven
- **Severity:** minor · **Refs:** C001-AC-0814.1, C001-REQ-0814
- **Evidence:** `CAP-08-settings-and-workspace-trust/acceptance.md:271` against `requirements.md:134` and `:336`.
- **Suggested fix:** "Eleven keys are honoured; others are ignored silently".
- **Status:** resolved. The title is fixed.

**Post-fix check (conductor, 2026-12-08).** `sdd lint 001 --phase 10-spec` reports 0 errors and 0 warnings. Open findings: 0 blockers, 0 majors, 0 minors.

## Previous revision re-review — reviewed set (D-057)

[C001-REQ-0532, C001-REQ-0242, C001-REQ-0775, C001-US-0505, C001-US-0202, C001-US-0705, C001-AC-0532.1, C001-TS-0570, C001-TS-0571, C001-TS-0572, C001-TS-0573, C001-AC-0242.1, C001-TS-02100, C001-AC-0775.1, C001-TS-07546, C001-DOD-002, C001-DOD-005, C001-DOD-007, C001-DOD-032, C001-IF-012, C001-IF-011, C001-COMP-016, C001-COMP-012, C001-COMP-010, C001-CAP-02, C001-CAP-05, C001-CAP-07, C001-REQ-0518, C001-REQ-0519, C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210, C001-REQ-0502, C001-REQ-0137, C001-REQ-1239, C001-NFR-002, C001-ADR-003, C001-CON-16]

## Revision re-review — D-057, console of the runtime process (2026-12-07)

*Written by the conductor from the critic's report (the critic run had no Edit tool). Scope, checks, findings and wording are the critic's, condensed. Statuses are the conductor's.*

**Scope.** Focused re-review of the 10-spec revision for D-057, the outside cause of D-052 (G2 revise row 2026-12-07). It applies P-01's Round 53 answers: Q-winconsole-01 "All three" and Q-winconsole-02 "100 under load". Basis: `git diff -- 10-spec` against HEAD (38e98af).
- **Changed:** C001-REQ-0532, 0242, 0775; C001-US-0505, 0202, 0705; C001-AC-0532.1 (C001-TS-0570 to 0573) with the CAP-05 "Console checks" convention, C001-AC-0242.1 (C001-TS-02100), C001-AC-0775.1 (C001-TS-07546); C001-DOD-002, 005, 007, 032; C001-IF-012 §9 "Console on Windows", C001-IF-011 §8 items 3 and 5, the register rows; architecture §1 Shells row, C001-COMP-010, 012, 016, §6.2 revision block; two glossary terms; `00-index.md` counts.
- **Linked IDs read:** C001-REQ-0518, 0519, 0207, 0208, 0209, 0210, 0502, 0137, 1239; C001-NFR-002; C001-ADR-003; C001-CON-16; the turn state machine.

**Checks run (critic).**
1. Lint: 9 errors, all expected (TR-06 for the three requirements, TR-08 for the six scenarios; 20-plan adds them).
2. Requirements against interfaces: one rule, in the same terms, in all four places. Pipes, empty stdin, the Job Object and kill-on-close are unchanged. The one gap is the end of a key-helper run (CR-142).
3. `process-wrap` 11.0.0: `JobObject::pre_spawn` replaces the inner command's creation flags, so only the `CreationFlags` wrapper (feature `creation-flags`, no new crate) keeps them. The spec does not contradict this. Pass.
4. Testability on a GitHub Windows runner: CR-140, CR-141, CR-143.
5. Side effect on Bash commands (a `CONIN$` read waits until the command's timeout): acceptable as specified.
6. Side effect on key-helper runs (no time limit, no interrupt end): CR-142.
7. Coverage, DoD ranges, register rows and Realizes lists are consistent. Index counts: CR-144. Glossary: CR-145.

**Limitations.** No cargo command and no Windows run. The critic read the pinned crate sources in the local registry.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 3 | 3 |

### CR-140 — The console checks need Win32 calls that are `unsafe fn`, in workspace crates that forbid `unsafe`
- **Severity:** major
- **Refs:** C001-AC-0532.1, C001-TS-0570, C001-TS-0573, C001-AC-0242.1, C001-AC-0775.1, C001-CON-16
- **Evidence:** the convention uses `AllocConsole`/`FreeConsole`/`GetConsoleProcessList` (`CAP-05-bash-tool/acceptance.md:39-42`, `:882`). These are `pub unsafe fn` in the pinned windows 0.62.2 (`Console/mod.rs:22, 93, 250`). The workspace sets `unsafe_code = "forbid"` (`Cargo.toml:91`) and C001-CON-16 says workspace crates contain no `unsafe` code.
- **Why it matters:** the scenarios cannot be written in `oxigent-it` as specified.
- **Suggested fix:** route per Q-consoletest-01.
- **Status:** resolved. Q-consoletest-01 answered "Safe flags + outside helper (Recommended)" (Round 54). The CAP-05 "Console checks" convention now starts the runtime test process through std's safe `creation_flags` (`CREATE_NEW_CONSOLE` or `DETACHED_PROCESS`). The probe and the console-list reader are one helper program outside the workspace crates, and 20-plan places it.

### CR-141 — "Equals L" also sees processes outside the tree whenever the runtime's console is shared
- **Severity:** major
- **Refs:** C001-TS-0570, C001-TS-0572, C001-TS-02100, C001-TS-07546
- **Evidence:** "Then the runtime's console list, read while the probe waits, equals L" (`CAP-05-bash-tool/acceptance.md:840`; same step in CAP-02 `:553` and CAP-07 `:1971`). An inherited CI console is shared with cargo, sibling tests and the test's own `tasklist` calls (`crates/oxigent-core/tests/process_tree.rs:76-81`).
- **Why it matters:** the check is flaky in the Windows job, whose clean runs D-052 and D-057 depend on.
- **Suggested fix:** give the runtime process a console of its own, or check that the list "holds none of the process IDs of the tree".
- **Status:** resolved. Both are applied: the runtime test process has its own console, and the single rule "holds no process of the tree" is stated once in the convention. "Equals L" is gone from C001-TS-0570, 0572, 02100 and 07546.

### CR-142 — A key-helper run that waits on the console has no defined end
- **Severity:** major
- **Refs:** C001-REQ-0242, C001-IF-012, C001-REQ-0137, C001-REQ-0209, C001-REQ-0518, C001-US-0202
- **Evidence:** C001-IF-012 §9 item 5 says such a run ends by "an interrupt or cancel (a key-helper run has no time limit)" (`50-interfaces/builtin-tools.md:387-391`). C001-REQ-0518 covers the Bash tool only. C001-REQ-0137 names no key-helper state. The turn state machine has no interrupt transition from `SettingUp` (`40-domain/state-machines.md:20-43`). "The key helper has no timeout" (`30-nfr/nfr.md:54`).
- **Why it matters:** on Windows a helper that prompts at the console now waits with no input and no time limit, and Ctrl+C has no specified effect there.
- **Suggested fix:** per Q-helperinterrupt-01.
- **Status:** resolved. Q-helperinterrupt-01 answered "Interrupt ends it (Recommended)" (Round 54). The fix adds:
  - new C001-REQ-0243: an interrupt or cancel ends a key-helper run's tree; before the first request the turn ends with `turn_setup_failed`, during the 401/403 rerun with `aborted_streaming`, and a cancel gives `Error::Cancelled`;
  - C001-AC-0243.1 with C001-TS-02101 to 02103;
  - `SettingUp --> Ending : interrupt` in the turn state machine;
  - C001-IF-001 §14 interrupt and cancel rows, and C001-IF-012 §9 item 5;
  - C001-COMP-003, 010 and 016 Realizes.

  The architect's §6.2 note records two code gaps for 20-plan: the setup token, and the helper token in `start.rs`, so C001-COMP-014 joins the task.

### CR-143 — Two notes say the runtime's console list holds the tree's processes, the opposite of the steps they explain
- **Severity:** minor
- **Refs:** C001-TS-0570, C001-TS-07546
- **Evidence:** "The list read while the probe waits holds every process of the tree that is alive" (`CAP-05-bash-tool/acceptance.md:850-851`); "the list read while the probe waits holds both" (`CAP-07-permissions/acceptance.md:1981-1982`).
- **Suggested fix:** say that every process of the tree is alive when the list is read, so any of them attached would show.
- **Status:** resolved. Both notes are rewritten in the critic's wording.

### CR-144 — Index TS counts do not include the six new scenarios
- **Severity:** minor
- **Refs:** C001-CAP-02, C001-CAP-05, C001-CAP-07
- **Evidence:** `00-index.md:59, 62, 64, 107` show 99/69/143/1089; the acceptance files define 100/73/144/1095.
- **Suggested fix:** update the counts and name the six scenarios in the counts note.
- **Status:** resolved. Counts are now CAP-02 103, CAP-05 73, CAP-07 144 and TS 1098, matching trace, and the note names all nine new scenarios.

### CR-145 — Glossary "Session query" says "the one run per session", while C001-IF-011 §8 item 5 runs it again after an interrupt or cancel
- **Severity:** minor
- **Refs:** C001-REQ-0775, C001-IF-011
- **Evidence:** `40-domain/glossary-delta.md:114` against `50-interfaces/permission-rules.md:1274-1276`.
- **Suggested fix:** "at most once per session unless an interrupt or cancel ends it first (C001-IF-011 §8 item 5)".
- **Status:** resolved. The glossary term now says this.

**Post-fix check (conductor, 2026-12-07).**
- Lint: 13 errors, all TR-06 (C001-REQ-0242, 0243, 0532, 0775 have no task) and TR-08 (C001-TS-02100 to 02103, 0570 to 0573, 07546 have no test case). 20-plan adds them.
- Trace: every REQ has an AC, every AC a TS, every REQ a DoD item.
- Search: "equals L", "holds every process of the tree", "holds both" and "the one run per session" are gone. The remaining `AllocConsole` mention says not to call it.
- Open: 0 blockers, 0 majors, 0 minors.

### Downstream (20-plan)
- **Mechanism ADR:** `CreationFlags(CREATE_NO_WINDOW)` with the `creation-flags` feature, plus a feature line in `docs/dependencies.md`. Verify that the job still empties, including the console host, and that C001-NFR-002 holds.
- **Tasks and test cases:** for C001-REQ-0242, 0532, 0775 and the six scenarios (TR-06, TR-08).
- **Test route:** Q-consoletest-01.
- **Closing condition of D-057 and D-052:** 100 Windows CLI jobs under CPU load, plus the 10 counted runs (Q-winconsole-02), in C001-T-139.

## Previous revision re-review — reviewed set

**Reviewed set of the CLI session additions re-review (2026-12-07).** The frontmatter now holds the set of the D-057 re-review, so the earlier set is kept here: [C001-US-1211, C001-US-1212, C001-US-1213, C001-US-1214, C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-REQ-1268, C001-REQ-1269, C001-REQ-1270, C001-AC-1254.1, C001-AC-1255.1, C001-AC-1256.1, C001-AC-1257.1, C001-AC-1258.1, C001-AC-1259.1, C001-AC-1260.1, C001-AC-1261.1, C001-AC-1262.1, C001-AC-1263.1, C001-AC-1264.1, C001-AC-1265.1, C001-AC-1266.1, C001-AC-1267.1, C001-AC-1268.1, C001-AC-1269.1, C001-AC-1270.1, C001-TS-1336, C001-TS-1337, C001-TS-1338, C001-TS-1339, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355, C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1372, C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1378, C001-TS-1379, C001-TS-1380, C001-TS-1381, C001-TS-1382, C001-TS-1383, C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236, C001-REQ-1242, C001-AC-1208.1, C001-AC-1209.1, C001-AC-1235.1, C001-AC-1236.1, C001-AC-1242.1, C001-US-1202, C001-US-1203, C001-US-1204, C001-US-1205, C001-US-1207, C001-US-1208, C001-US-1209, C001-REQ-1211, C001-REQ-1212, C001-REQ-1226, C001-REQ-1227, C001-REQ-1228, C001-REQ-1229, C001-REQ-1234, C001-REQ-1237, C001-REQ-1248, C001-TS-1223, C001-TS-1224, C001-TS-1225, C001-TS-1226, C001-TS-1227, C001-TS-1229, C001-TS-1231, C001-TS-1262, C001-TS-1264, C001-TS-1265, C001-TS-1266, C001-TS-1267, C001-TS-1269, C001-TS-1282, C001-TS-1283, C001-TS-1284, C001-TS-1286, C001-TS-1288, C001-TS-1301, C001-TS-1304, C001-TS-1309, C001-TS-1325, C001-TS-1326, C001-TS-1327, C001-TS-1329, C001-TS-1330, C001-TS-1331, C001-TS-1332, C001-TS-1333, C001-US-0901, C001-US-0906, C001-US-0907, C001-US-0908, C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939, C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944, C001-AC-0931.1, C001-AC-0932.1, C001-AC-0933.1, C001-AC-0934.1, C001-AC-0935.1, C001-AC-0936.1, C001-AC-0937.1, C001-AC-0938.1, C001-AC-0939.1, C001-AC-0940.1, C001-AC-0941.1, C001-AC-0942.1, C001-AC-0943.1, C001-AC-0944.1, C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0976, C001-TS-0977, C001-IF-001, C001-IF-002, C001-IF-004, C001-IF-009, C001-IF-010, C001-IF-014, C001-IF-016, C001-COMP-007, C001-COMP-014, C001-COMP-015, C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-026, C001-DOD-038, C001-NFR-011, C001-TS-01015, C001-AC-0107.1, C001-REQ-0107, C001-DEC-005]

## Revision re-review — CLI session additions and D-054 (2026-12-07)

*Written by the conductor from the critic's report (the critic run had no Edit tool); scope, checks, findings and wording are the critic's, condensed; statuses and the post-fix check are the conductor's.*

**Scope.** Focused re-review of the 10-spec revision for P-01's CLI requests (Round 48: Q-cliplacement-01, Q-clireplay-01, Q-clilist-01, Q-cliexitid-01), Round 50 (Q-clireplay-02, Q-sessionhelpers-01), Round 51 (Q-cliexitid-02, Q-clilistjson-01) and D-054 (Round 49, Q-d054-01). Changed: CAP-12 C001-US-1211 to 1214, C001-REQ-1254 to 1270, C001-TS-1336 to 1380 and the modified C001-REQ-1208, 1209, 1235, 1236, 1242; CAP-09 C001-US-0906 to 0908, C001-REQ-0931 to 0944, C001-TS-0949 to 0976; C001-IF-001 §10, C001-IF-002, C001-IF-004, C001-IF-010 §4–§5, new C001-IF-016, `errors.md`; architecture and two new sequences; C001-DOD-009, 012, 026, 038; C001-NFR-011; C001-TS-01015. C001-DEC-005 read only.

**Checks run (critic).**
1. Lint: only the expected TR-06/TR-08 for the new IDs (mapped by the parallel 20-plan revision); trace TR-01 to TR-05 at 100 %.
2. Requirements, C001-IF-004, C001-IF-016, `errors.md` and scenarios agree on line formats, cut lengths (80; 50 + "..."), the terminal condition, exit statuses (2 for a bad `-C`, 3 otherwise; `crates/oxigent-cli/src/main.rs:61-69`) and the JSON cut — except CR-127, CR-131, CR-133.
3. Modified requirements against existing scenarios (C001-TS-1223 to 1231, 1262, 1282 to 1288, 1301 to 1304, 1309, 1318 to 1321, 1329 to 1332): no conflict.
4. Sweep fault classes: order, timing pass; platform CR-128; environment CR-130; unverifiable CR-129, CR-137; contradictions CR-127, CR-131, CR-133.
5. Scope: the new functions stay within Q-sessionhelpers-01; the CLI uses the facade only; scope statement CR-134.

**Post-fix check (conductor).** P-01's Round 52 answers applied (Q-cliexitid-03 "Follow exactly", Q-d054-02 "Gateway drops thinking"). New scenarios C001-TS-0977, 1381, 1382, 1383. `sdd lint 001 --phase 10-spec` 0/0/0 (the new requirements and scenarios are covered by C001-T-139 to C001-T-144 and C001-TC-117 to 122 of the parallel 20-plan revision); `sdd trace 001` TR-08 1089/1089.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 4 | 9 |

### CR-127 — The session-line condition of C001-IF-004 wrote the line for sessions that cannot be resumed, against Q-cliexitid-02
- **Severity:** major · **Refs:** C001-REQ-1268, C001-REQ-1269, C001-IF-004, C001-AC-1268.1, C001-TS-1379
- **Evidence:** `oxigent-cli.md:435-436` ("at least one `Client::send` … returned `Ok`") and the "Kept" bullet `:458-462`, against "only when the session can be resumed" (`questions-log.md`, Round 51).
- **Status:** resolved — P-01 Q-cliexitid-03 "Follow exactly" (Round 52): C001-REQ-1268/1269 "can be read back"; C001-IF-004 "Read-back check" with `recent_exchanges(&options, &id, 0)`, "Kept" bullet removed; architecture §3, §6.2 and the sequence aligned; new C001-TS-1381 (first turn failed its setup: no line).

### CR-128 — On Windows the "text of standard error" loses its line breaks, while resume-display scenarios checked exact lines
- **Severity:** major · **Refs:** C001-TS-1343, 1344, 1347, 1348, 1349, 1350, 1355, C001-REQ-1254, C001-DOD-012
- **Evidence:** ConPTY renders line feeds as cursor moves (D-045, `change.md:60`); exact-line steps in non-`@unix` scenarios; two checked lines wider than 200 columns on Windows.
- **Status:** resolved — C001-TS-1343, 1344, 1349, 1350 `@unix` with their Windows check as rows of the C001-TS-1351 capture outline; C001-TS-1345, 1347, 1348, 1355 check by substring and first-occurrence order; preamble "text" note and C001-DOD-012 updated.

### CR-129 — "Takes no lock" was checked with certainty only against a held lock
- **Severity:** major · **Refs:** C001-REQ-0941, C001-REQ-1265, C001-TS-0971, 0972, 1367, C001-DOD-009, C001-DOD-012
- **Evidence:** `CAP-09-sessions/acceptance.md:1039-1041` (probe detected with a probability); the C001-REQ-1265 coverage cell n/a.
- **Status:** resolved — new `@linux` C001-TS-0977 (SDK) and C001-TS-1382 (CLI): inotify records no IN_OPEN of a `.lock` file; `@linux` defined in both preambles and C001-DOD-009/012; C001-REQ-1265 cell names C001-TS-1382; note under C001-TS-0971 corrected; C001-TS-0970 and 1366 record file modes.

### CR-130 — D-054: C001-TS-01015 capped max_tokens but left thinking open
- **Severity:** major · **Refs:** C001-TS-01015, C001-AC-0107.1, C001-REQ-0107, C001-DOD-013
- **Evidence:** a thinking budget is at least 1024 (`messages-api-usage.md:126-128`), so a 16-token cap makes the API reject every request.
- **Status:** resolved — P-01 Q-d054-02 "Gateway drops thinking" (Round 52): the Given removes the thinking parameter on both sides; "precondition not reached" rule (SW-C-04) noted under the scenario.

### CR-131 — C001-IF-004 had a fifth end of a conversation (SDK error, exit 3) missing from C001-REQ-1268
- **Severity:** minor · **Status:** resolved — the fifth end is in C001-REQ-1268, C001-US-1214, the glossary and C001-IF-004; new C001-TS-1383 below the binary.

### CR-132 — Glossary and stories described the session line and resume display as before Rounds 50–51
- **Severity:** minor · **Status:** resolved — glossary and C001-US-1214 carry the Q-cliexitid-02/03 condition; C001-US-1211 cites Q-clireplay-02 "shown in full".

### CR-133 — C001-REQ-1259/1260 left out the trim at both ends
- **Severity:** minor · **Status:** resolved — C001-REQ-1259 states the trim and the inner-run step before the cut; C001-REQ-1260 refers to it.

### CR-134 — `scope.md` still deferred the two helpers brought forward
- **Severity:** minor · **Status:** resolved — `10-context/scope.md` §1 CAP-09 row and §2 name Q-sessionhelpers-01; refinement note for C001-DEC-005 kept for the next ideation revision.

### CR-135 — Index counts and sequence titles lagged the revision
- **Severity:** minor · **Status:** resolved — `00-index.md` counts (AC 490, TS 1089) and the "realizes" lines of both sequences match their lists.

### CR-136 — No scenario named by C001-DOD-026 produced a zero-exchange record
- **Severity:** minor · **Status:** resolved — C001-TS-1361 adds S3 (`"turns": 0, "first_prompt": ""`); C001-DOD-026 cites it.

### CR-137 — No defined error for a current directory unreadable at `build()`
- **Severity:** minor · **Status:** resolved — C001-IF-001 §3: ERR-CFG-004 with option `cwd` and path `.` (as built, `crates/oxigent/src/options.rs:652-659`); C001-TS-1380 checks the whole line on Linux.

### CR-138 — Three material questions logged fewer than four candidates
- **Severity:** minor · **Status:** resolved — rejected candidates added to Q-cliplacement-01, Q-d054-01 and Q-sessionhelpers-01 in `questions-log.md`.

### CR-139 — Key order of tool-line JSON unspecified
- **Severity:** minor · **Status:** resolved — C001-IF-004: keys sorted at every depth (the transcript already records sorted keys; serde_json without `preserve_order`); C001-TS-1353 two-key row.

### G2 readiness
CR-127 to CR-139 resolved; no P-01 question open from this review.

### Downstream (20-plan)
- C001-T-142: the `--list-sessions` route before `check_environment` reads standard input (`main.rs:70-83`) and before line-based routing (`main.rs:114`).
- Harness: Windows capture rows (CR-128), the Linux inotify helper (CR-129), C001-TS-1366 capture files outside `<home>`.
- C001-T-096: gateway thinking removal and the precondition outcome (CR-130).

## Revision re-review — scenario sweep (2026-12-06)

*Written by the conductor from the critic's hand-back (the critic run had no Edit tool); scope, checks, findings and wording are the critic's, condensed; statuses are the conductor's.*

**Scope.** Focused re-review of the 10-spec revision for the scenario-wording sweep (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`, spec-owned rows). P-01's answers: Round 45 (Q-evalratio-01, Q-panichook-01, Q-maxturnszero-01, Q-helpertimeout-01, Q-semverminor-01) and Round 46 (Q-msrvdrift-01). Basis: `git diff -- 10-spec` against HEAD. Changed: the CAP-12 test-setup preamble (canonical `<home>`; default end_turn "OK"), C001-TS-1215, 1223, 1235, 1238, 1239, 1244, 1246, 1248, 1252, 1253, 1263, 1266, 1274, 1316, 1317, 1325, 1327, 1334 notes; C001-TS-01042, 01055, 01090; C001-TS-03046; C001-TS-04506; the CAP-09 `/tmp` convention; C001-NFR-001, 003, 010, 016; C001-IF-014 §2; C001-DOD-013, 025, 034, 035. Linked IDs: the frontmatter set, including unchanged CAP-12 scenarios checked against the two preamble rules.

**Checks run.**
1. `sdd lint 001 --phase 10-spec`: 0/0/0; `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 %; no ID added or retired.
2. Every spec-owned sweep row is applied as its row and P-01's answer say (including the blocker SW-B-14); consequences raised below for SW-A-06, A-07, A-08, SW-B-21, B-22, SW-C-18.
3. Canonical `<home>` rule against C001-IF-010 §3 and C001-IF-011 §8–§9: one rule per path in C001-TS-1316 and C001-TS-1317 holds on all three platforms; C001-TS-1325 names the recorded form.
4. Default "OK" answer against unchanged scenarios: request counts unchanged (C001-TS-1201, 1202, 1232, 1283, 1284, 1260, 1203); "no further request" steps unaffected (C001-TS-1229, 1295, 1314); C001-TS-1219's summary request completes; no CAP-12 scenario relies on the mock running out of answers. Several-run scenarios: CR-122.
5. C001-TS-01090 matches C001-TS-01066 and C001-REQ-0135; the hook exception covers only the "boom" handler's own panic.
6. C001-DOD-013 exemption agrees with C001-TS-03046, the CAP-03 conventions, DOD-G-07 and C001-REQ-0303.
7. NFRs: C001-NFR-001 consistent with C001-DOD-014; C001-NFR-003's 11 s is above the 10 s warning; C001-NFR-016 and C001-DOD-031 state the same share.
8. CAP-09 `/tmp` rule matches C001-TS-0922; C001-TS-04506 with `autoCompactWindow` 100000 meets the Given in a fresh session; C001-TS-1253 `dontAsk` gives `old` with no terminal (C001-REQ-0705).
9. Questions log Rounds 45 and 46 verbatim; material questions show 4 candidates.

**Limitations.** Only `sdd lint`, `sdd trace` and read-only `git diff`; no cargo command.

**Out of the reviewed set.** C001-TS-1233 has the SW-A-10 pattern ("the error text of the first turn", HTTP 400 with no message); its task C001-T-084 is done and was not swept. Not raised.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 5 |

### CR-120 — C001-TS-01055 now depends on the Linux coverage run, but C001-DOD-001 required it on three platforms
- **Severity:** major
- **Refs:** C001-TS-01055, C001-AC-0130.1, C001-REQ-0130, C001-DOD-001, C001-NFR-012
- **Evidence:** CAP-01 `acceptance.md:763` (Linux coverage run Given, untagged); `70-dod.md:49` ("on Linux, macOS and Windows"); `nfr.md:152` (coverage on the CI Linux runner).
- **Suggested fix:** DOD-001 exception "C001-TS-01055 in the Linux coverage job only", a note under the scenario, and a Given saying the run has ended.
- **Status:** resolved — conductor added the exception to C001-DOD-001, the note under C001-TS-01055 and the reworded Given.

### CR-121 — C001-NFR-010 and C001-DOD-025 compared the declared version on different days
- **Severity:** major
- **Refs:** C001-NFR-010, C001-DOD-025, C001-DOD-035
- **Evidence:** `nfr.md:127` ("on the release date"); `70-dod.md:73` ("on the day the release is prepared"); next stable expected about 2026-12-24.
- **Suggested fix:** one reference in both texts: the day the release is prepared, re-checked on the day of the release tag (the C001-DOD-035 pattern), within Q-msrvdrift-01.
- **Status:** resolved — conductor applied that wording to the NFR-010 Metric and Method and to C001-DOD-025.

### CR-122 — The default "OK" rule counted scripted answers per scenario, while C001-TS-1238 and C001-TS-1244 script a later run
- **Severity:** minor
- **Refs:** C001-TS-1238, C001-TS-1244, C001-REQ-1216, C001-REQ-1219
- **Evidence:** CAP-12 `acceptance.md:25-26`; C001-TS-1244 second run and C001-TS-1238 later run each with their own script.
- **Suggested fix:** the rule applies per run of oxigent; each run has its own script.
- **Status:** resolved — conductor reworded the CAP-12 setup rule.

### CR-123 — C001-IF-014 §2 could be read as leaving `HTTP_PROXY` out of "the other three"
- **Severity:** minor
- **Refs:** C001-IF-014, C001-TS-1334, C001-REQ-0239
- **Evidence:** `messages-api-usage.md:39-41` against the C001-TS-1334 note (CAP-12 `acceptance.md:1460-1464`).
- **Suggested fix:** "no entry exists under any of the other names, compared letter for letter; on Windows a case variant of the set name names that same variable".
- **Status:** resolved — conductor applied the suggested sentence to C001-IF-014 §2.

### CR-124 — The release-time check of C001-NFR-010 had no environment and an evidence type that did not fit a record entry
- **Severity:** minor
- **Refs:** C001-NFR-010, C001-DOD-025
- **Evidence:** `nfr.md:130` ("CI Linux runner."), `nfr.md:132` and `70-dod.md:73` (command-output only).
- **Suggested fix:** Environment adds release preparation; evidence "command-output, review-record".
- **Status:** resolved — conductor updated the NFR-010 Environment and DoD line and the C001-DOD-025 evidence type.

### CR-125 — The C001-DOD-034 link check showed no broken link, not that the five links exist
- **Severity:** minor
- **Refs:** C001-DOD-034, C001-REQ-0151, C001-REQ-0905, C001-REQ-0411, C001-REQ-0732, C001-NFR-011
- **Evidence:** `70-dod.md:82` ("reports no broken link to these targets").
- **Suggested fix:** the check finds a link to each of the five targets; say how targets outside the built HTML count.
- **Status:** resolved — conductor reworded C001-DOD-034 (a link to each target found, none broken; a `docs/` or `schemas/` target counts when the file exists at the linked path).

### CR-126 — With C001-TS-1246 tagged `@unix`, the Windows link case of C001-REQ-1219 has no scenario
- **Severity:** minor (optional)
- **Refs:** C001-TS-1246, C001-AC-1219.1, C001-REQ-1219, C001-DOD-012, C001-IF-010
- **Evidence:** CAP-12 `acceptance.md:690-692` and the coverage note at `:1776-1777`; CAP-07 junction form at `acceptance.md:2214`.
- **Suggested fix (optional):** the junction form and drop `@unix`, or keep the note.
- **Status:** resolved — kept as is: the coverage note records the Windows gap, as sweep row SW-A-06's first option; shown to P-01 at the gate.

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| acceptance | A1, A3, A5 | pass |
| acceptance | A2 | CR-120, CR-122 |
| acceptance | A4 | CR-126 |
| requirements | R3 | CR-123 |
| requirements | R7 | CR-120, CR-121 |
| requirements | other items | n/a: no requirement statement changed |
| NFR | N1, N2, N5 | pass |
| NFR | N3 | CR-121 |
| NFR | N4 | CR-124 |
| interfaces | D3 | CR-123 |
| decisions | D5 | pass: Rounds 45 and 46 |
| DoD | O1, O3 | pass |
| DoD | O2 | CR-120, CR-124, CR-125 |

### G2 readiness
No blocker; CR-120 to CR-126 resolved in this revision; no P-01 question open from this review.

### Downstream (20-plan)
- C001-T-095: release-record entries on preparation and tag days (CR-121, CR-124); C001-TS-01055 in the `coverage` job (CR-120).
- C001-T-098: the C001-DOD-034 check finds each of the five links (CR-125).
- CLI harness (C001-T-085, T-086, T-087, T-106, C001-TC-079): one script per run (CR-122), canonical `<home>`, default "OK"; the C001-TS-1246 `@unix` list.
- NFR plan rows: as the sweep note says.

**Reviewed set of the scenario-sweep re-review (2026-12-06).** The frontmatter now holds the set of the CLI session additions re-review, so this set is reproduced here: [C001-TS-1215, C001-TS-1223, C001-TS-1235, C001-TS-1238, C001-TS-1239, C001-TS-1244, C001-TS-1246, C001-TS-1248, C001-TS-1252, C001-TS-1253, C001-TS-1263, C001-TS-1266, C001-TS-1274, C001-TS-1316, C001-TS-1317, C001-TS-1325, C001-TS-1327, C001-TS-1334, C001-TS-1201, C001-TS-1202, C001-TS-1203, C001-TS-1207, C001-TS-1219, C001-TS-1224, C001-TS-1229, C001-TS-1230, C001-TS-1232, C001-TS-1241, C001-TS-1243, C001-TS-1260, C001-TS-1264, C001-TS-1283, C001-TS-1284, C001-TS-1291, C001-TS-1295, C001-TS-1297, C001-TS-1299, C001-TS-1314, C001-TS-1322, C001-TS-01042, C001-TS-01055, C001-TS-01090, C001-TS-01066, C001-TS-03046, C001-TS-04506, C001-TS-04505, C001-TS-0922, C001-AC-1206.1, C001-REQ-1206, C001-AC-1208.1, C001-REQ-1208, C001-AC-1214.1, C001-REQ-1214, C001-REQ-0772, C001-AC-1216.1, C001-REQ-1216, C001-AC-1246.1, C001-REQ-1246, C001-AC-1219.1, C001-REQ-1219, C001-AC-1220.1, C001-REQ-1220, C001-AC-1248.1, C001-REQ-1248, C001-AC-1221.1, C001-REQ-1221, C001-AC-1222.1, C001-REQ-1222, C001-REQ-0705, C001-AC-1226.1, C001-REQ-1226, C001-AC-1228.1, C001-REQ-1228, C001-AC-1231.1, C001-REQ-1231, C001-AC-1232.1, C001-REQ-1232, C001-AC-0122.1, C001-REQ-0122, C001-AC-0130.1, C001-REQ-0130, C001-AC-0146.1, C001-REQ-0146, C001-REQ-0135, C001-AC-0303.1, C001-REQ-0303, C001-AC-0453.1, C001-REQ-0453, C001-REQ-1017, C001-REQ-1003, C001-AC-0917.1, C001-REQ-0917, C001-REQ-0209, C001-REQ-0239, C001-NFR-001, C001-NFR-003, C001-NFR-010, C001-NFR-012, C001-NFR-016, C001-IF-014, C001-IF-010, C001-IF-011, C001-IF-004, C001-DOD-001, C001-DOD-012, C001-DOD-013, C001-DOD-014, C001-DOD-016, C001-DOD-025, C001-DOD-031, C001-DOD-034, C001-DOD-035]

## Revision re-review — D-049 (2026-12-06)

*Written by the conductor from the critic's hand-back (the critic run had no Edit tool); findings, checks and wording are the critic's, statuses are the conductor's.*

**Scope.** Focused re-review of the 10-spec revision for D-049 (Gate log 2026-12-06). P-01's answer: Round 44, Q-d049order-01 "Any order (Recommended)". Changed: C001-TS-1296, C001-TS-1333, the CAP-12 acceptance "Answers applied" header and questions-log Round 44. Linked IDs read: C001-AC-1214.1, C001-REQ-1214; C001-AC-1248.1, C001-REQ-1248; C001-AC-1244.1, C001-REQ-1244; C001-US-1204, C001-US-1205; C001-IF-004 "Terminal input", "Permission handler", "Terminal state"; C001-DOD-012, C001-DOD-037; C001-REQ-0318, C001-REQ-0319, C001-REQ-0320. Read only, for the order sweep: C001-IF-001 §8, C001-REQ-0748, C001-TS-0605, the CAP-03 scheduling scenarios, the CAP-07 "first call" callbacks, C001-TS-0640, the architecture runtime flows; C001-T-085 and C001-T-106 (20-plan).

**Checks run.**
1. `sdd lint 001 --phase 10-spec`: 0/0/0. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 %; no ID added or retired.
2. Testability of C001-TS-1296. Each Then step can be decided without knowing the order: the first prompt's file is read from its "Input:" lines; the other file must not appear until that prompt is answered; the next request's tool results are tied to the calls by tool-use ID. An app that shows both prompts at once fails step 1; an app that answers the second request without a prompt fails step 2.
3. Platform. `<home>` is a fresh temporary directory and the working directory is `<home>/repo`, so both files lie outside it on every platform, with no protected component; each Read reaches the ask outcome. The old `/etc` paths do not exist on Windows; the move lets C001-DOD-012 run the scenario on three platforms.
4. C001-TS-1333 keeps `/etc/hosts` and `/etc/passwd` under `@unix`. Both Then steps still require one restore sequence directly before each prompt.
5. Against C001-REQ-1214: "once no earlier approval or trust prompt waits for an answer" shows one prompt at a time, ordered by arrival at the app; the note under C001-TS-1296 says the same.
6. Against C001-REQ-1244 and C001-IF-004 "Terminal input": the answer to the first prompt is never queued, so the discard before the second prompt removes nothing and writes no ERR-CLI-009 notice.
7. Against C001-IF-004 "Terminal state": the control-character record is kept for the run, so the second prompt of C001-TS-1333 also gets the sequence.
8. Order sweep of 10-spec: no other scenario or interface text fixes the order of concurrent approval requests (C001-TS-0605 decides by URL; the CAP-03 scheduling scenarios measure run intervals; the CAP-07 "first call" callbacks and C001-TS-0640 are calls in successive turns; C001-IF-001 §8, C001-IF-004 "Permission handler" and the first runtime flow set no order).
9. Questions log Round 44 complete; answer verbatim.

**Limitations.** Only `sdd lint`, `sdd trace` and `git diff` were run; no cargo command.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 2 |

### CR-118 — C001-TS-1296 names no content for its two files, so its last step has no value to check
- **Severity:** minor
- **Refs:** C001-TS-1296, C001-AC-1214.1, C001-REQ-1214
- **Evidence:** the Given step named the files without content; Read of an empty file returns the notice `<path> is empty.` (`50-interfaces/builtin-tools.md:89`, C001-REQ-0408).
- **Why it matters:** with an empty file the allowed call's result holds no content to compare (A2).
- **Suggested fix (test designer):** name the contents "alpha" and "beta" and check for them in the last step.
- **Status:** resolved — conductor applied the suggested fix in CAP-12 `acceptance.md` (C001-TS-1296 Given and last Then step).

### CR-119 — The C001-REQ-1214 rationale cites the custom-tool scheduling requirement for concurrent Read calls
- **Severity:** minor
- **Refs:** C001-REQ-1214, C001-TS-1296, C001-REQ-0318, C001-REQ-0319, C001-REQ-0320
- **Evidence:** "Read-only calls run concurrently (C001-REQ-0320)" — CAP-12 `requirements.md:161`; C001-REQ-0320 covers custom tools; built-in Read calls run concurrently by C001-REQ-0318 and C001-REQ-0319.
- **Why it matters:** the reason C001-TS-1296 has two concurrent requests could not be traced to the requirements that cause it.
- **Suggested fix (spec author):** "(C001-REQ-0318, C001-REQ-0319; custom tools per C001-REQ-0320)", rationale only.
- **Status:** resolved — conductor applied the suggested wording to the C001-REQ-1214 rationale; statement and C001-AC-1214.1 unchanged.

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| stories | S4 | pass: C001-US-1204 lists C001-REQ-1214, C001-REQ-1244, C001-REQ-1248 |
| requirements | R1–R6, R8–R9, R12 | pass: unchanged; both scenarios decidable in either order |
| requirements | R7 Consistent | CR-119 |
| acceptance | A1, A3–A5 | pass: TR-02 and TR-03 at 459 of 459 |
| acceptance | A2 Observable and concrete | CR-118 |
| interfaces | D3 | pass: checks 6–8 |
| decisions | D5 | pass: Round 44 |
| DoD | O1, O2 | pass: TR-05 459/459; C001-DOD-012 now runs C001-TS-1296 on three platforms |

### Why no further findings
The step "no prompt for the other file until that prompt is answered" needs a bounded wait, as the approved text already did. The scenario cannot show both requests pending at once; D-049 measured that the SDK sends them together, and an app showing two prompts at once still fails. C001-REQ-1214, C001-REQ-1244 and C001-REQ-1248 need no change: they hold per prompt, whatever the order. C001-IF-004 serialises prompts without fixing an order.

### G2 readiness
No blocker and no major; CR-118 and CR-119 resolved in this revision. No P-01 question is open.

### Downstream (20-plan)
- C001-T-085: the C001-TS-1296 test puts the files under `<home>` with contents "alpha" and "beta" and accepts either order. No target, edge or estimate changes.
- C001-T-106: the C001-TS-1333 test accepts either order. No target, edge or estimate changes.

**Reviewed set of the D-049 re-review (2026-12-06).** The frontmatter now holds the set of the scenario-sweep re-review, so this set is reproduced here: [C001-TS-1296, C001-TS-1333, C001-AC-1214.1, C001-REQ-1214, C001-AC-1248.1, C001-REQ-1248, C001-AC-1244.1, C001-REQ-1244, C001-US-1204, C001-US-1205, C001-IF-004, C001-DOD-012, C001-DOD-037, C001-REQ-0318, C001-REQ-0319, C001-REQ-0320]

## Revision re-review — D-046 to D-048 (2026-12-06)

**Scope.** Focused re-review of the 10-spec revision for D-047 and D-048, found by the D-046 placement sweep of the plan critic (CR-63, CR-65). P-01's answers are final: Round 43, Q-ts1289exit-01 "130, as IF-004 says (Recommended)" and Q-ts0823cli-01 "CLI run, local only (Recommended)" (`questions-log.md:1207-1225`). Basis: `git diff fcefbc1 -- 10-spec`. Changed: C001-TS-1289 (CAP-12 `acceptance.md:1646-1648`) and C001-TS-0823 (CAP-08 `acceptance.md:370-380`). Linked IDs read: C001-AC-1239.1, C001-REQ-1239, C001-TS-1290, C001-US-1210; C001-IF-004 "Permission handler", "Trust handler", "Signals", "Exit codes"; C001-REQ-1230, 1231; C001-AC-0819.1, C001-REQ-0819, C001-TS-0824, C001-US-0802; C001-REQ-1216, 0757; C001-TS-0795, 0775, 0776; coverage rows of C001-REQ-1239 (`:1724`) and C001-REQ-0819 (CAP-08 `:882`); C001-DOD-008, 012, 015. Read only: C001-TS-1280, 1291, 01056; `permission-rules.md:511-516`; `errors.md:112`.

**Checks run.**
1. `sdd lint 001 --phase 10-spec --json`: 0/0/0. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 %; no ID added or retired.
2. C001-TS-1289 against C001-IF-004: 130 matches "Signals" (`oxigent-cli.md:273-274`), the 130 row (`:290`) and ERR-CLI-007 (`errors.md:112`); meets the "non-zero" of C001-REQ-1231 and the C001-REQ-1239 rationale; check (5) already lists 130 apart from `<F>` (`acceptance.md:986`); the `<F>` definition (`:26-27`) is still used elsewhere. Table overlap: CR-115. Approval route: CR-116.
3. C001-TS-0823 against C001-REQ-1216, 0757 and C001-IF-004: allow always saves "each destination set to `Local`" (`oxigent-cli.md:168-169`; `requirements.md:176`); expected rules in the saved-permission file under `/home/u/.oxigent` (C001-AC-0759.1); Then steps observable, saved rules a positive control; C001-REQ-0819 stays covered for local updates, trust and transcripts. Coverage citation: CR-113. Given: CR-114.
4. Coverage and DoD: C001-REQ-1239 and C001-REQ-0819 rows unchanged and true; C001-DOD-008 covers C001-TS-0823 on three platforms (no raw-byte step, no `@unix`); C001-DOD-012, 015 unchanged.
5. Questions log: Round 43 both Material: no; extracted instructions none. Headers: CR-117.

**Limitations.** Only `sdd lint` and `sdd trace`; no cargo command.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 5 |

Both answers applied as worded. Minors: CR-113, CR-114 (spec author, C001-TS-0823), CR-115 (architect, C001-IF-004), CR-116 (spec author, C001-TS-1289), CR-117 (spec author).

### CR-113 — The note under C001-TS-0823 names C001-TS-0795 for project and user saves, but that scenario has no project row and checks no `.claude` folder
- **Severity:** minor
- **Refs:** C001-TS-0823, C001-AC-0819.1, C001-REQ-0819, C001-TS-0795, C001-TS-0775, C001-TS-0776
- **Evidence:** "project and user saves keep their coverage at SDK level in C001-TS-0795 (Q-ts0823cli-01, D-048)." — CAP-08 `acceptance.md:379-380`. C001-TS-0795 rows: destinations `session`, `user`, `local`, `session`, `session`, `user`, reading only the user settings file or the saved-permission file — CAP-07 `acceptance.md:2779-2784`. C001-TS-0775: "And both files under "/work/proj/.claude" are byte-identical to their known content", rows `project` and `local` — `:2662-2669`; C001-TS-0776: "And no file under "/home/u/.claude" is created or modified" — `:2682`. Same reference in the chosen option (`questions-log.md:1221`) and `20-plan/60-test-plan.md:224`.
- **Why it matters:** the real coverage exists but is not cited; a reader checking it lands on a scenario without a project row or `.claude` check.
- **Suggested fix (spec author):** cite C001-TS-0775 (project) and C001-TS-0776 (user); keep C001-TS-0795 only for layer effects; the test designer aligns `60-test-plan.md:224`.
- **Status:** resolved at the 2026-12-06 revision — the note cites C001-TS-0775 (project) and C001-TS-0776 (user), C001-TS-0795 for layer effects only (CAP-08 `acceptance.md:380-384`); `60-test-plan.md:224` aligned. Verified by the conductor.

### CR-114 — The revised Given of C001-TS-0823 does not set up its trust question, and leaves its fixture and turn lines open
- **Severity:** minor
- **Refs:** C001-TS-0823, C001-AC-0819.1, C001-REQ-1218, C001-IF-004
- **Evidence:** Given: ""/work/proj/.claude" holds settings.json and settings.local.json, no rule of which allows Bash" and "a trust question answered "trust and remember"" — CAP-08 `acceptance.md:371-372`. "The SDK calls it only when no trust option is set, the trust record does not hold the folder and a loaded project file holds a sensitive key" — `oxigent-cli.md:173-175`. CAP-08 fixture: mocked model client and a recording proxy — CAP-08 `acceptance.md:13-15`. "When the user chooses allow always at the approval prompt of each of the 3 turns" — `:374`.
- **Why it matters:** the trust question needs a sensitive key, none is named (a Bash allow rule or `defaultMode` key would remove the prompts); the CAP-08 fixture cannot drive the binary; the three turn lines are not named. Inferable, so minor (A2).
- **Suggested fix (spec author):** e.g. "…settings.json holds "env": {"FOO": "bar"} and no rule that allows Bash" and "the CLI app runs with the CAP-12 setup as a line-based conversation with a terminal; the user enters "One", "Two" and "Three"".
- **Status:** resolved at the 2026-12-06 revision — the Given names the sensitive key "env", settings.local.json `{}`, the CAP-12 test setup as a line-based conversation with a terminal, and the lines "One", "Two", "Three" (CAP-08 `acceptance.md:370-376`). Verified by the conductor.

### CR-115 — Two rows of the C001-IF-004 exit-code table match an interrupted single-turn run, and the table states no precedence
- **Severity:** minor
- **Refs:** C001-IF-004, C001-REQ-1239, C001-REQ-1231, C001-TS-1289, C001-TS-01056
- **Evidence:** "| 1 | Failed run: … `is_error` is true (C001-REQ-1231) |" and "| 130 | Single-turn run interrupted with Ctrl+C; …" — `oxigent-cli.md:287`, `:290`. Interrupted result has `is_error` true: "| error_during_execution | aborted_tools | true |" — CAP-01 `acceptance.md:780`. C001-REQ-1239 rationale "exits with a non-zero status (C001-REQ-1231)" — CAP-12 `requirements.md:431`. Only prose decides: `oxigent-cli.md:273-274`, `acceptance.md:1648`.
- **Why it matters:** this overlap produced `<F>` (D-047); C001-T-087 builds its mapping from the table (`T-087…:54`) before C001-T-088 (`handoff.md:446-448`).
- **Suggested fix (architect):** row 1 "… is true, except a run interrupted with Ctrl+C (130)", or "130 and 143 take precedence over 1" under the table; optionally point the C001-REQ-1239 rationale at "130 (C001-IF-004)".
- **Status:** resolved at the 2026-12-06 revision — row 1 of the C001-IF-004 exit-code table now reads "… (C001-REQ-1231), except a run interrupted with Ctrl+C (130) or ended by a termination signal (143)" (`oxigent-cli.md:287`); the 130 and 143 rows and "Signals" agree. The optional C001-REQ-1239 rationale change is not made. Verified by the conductor.

### CR-116 — C001-TS-1289 does not say how the sleeper Bash call is approved, though with a terminal that call needs approval
- **Severity:** minor
- **Refs:** C001-TS-1289, C001-AC-1239.1, C001-REQ-1239
- **Evidence:** "Given the mock answers with a Bash call for the sleeper command and its two child processes have started" and "… running with a terminal" — `acceptance.md:1642-1643`; sleeper `sh -c "sleep 60 & sleep 60 & wait"` (`:28`). "Scenarios that need an approval prompt use a Bash command outside the read-only command set" — `:45-46`. `sh -c '…'` "needs an allow rule, the mode or the user's approval" — `permission-rules.md:513-516`. C001-TS-1294 names "the allowed-tools flag "Bash(sleep *)"" (`:421`). C001-TS-1280 (`:1524`) and C001-TS-1291 (`:1667`) share the Given.
- **Why it matters:** answering "y" needs the prompt of C001-T-085, outside the closure of C001-T-088 (the D-046 class); an allow rule's match on `sh -c "…"` depends on C001-IF-011.
- **Suggested fix (spec author):** name the route in the Given, e.g. "started with the permission-mode flag "bypassPermissions" and its opt-in flag"; same in C001-TS-1280 and C001-TS-1291.
- **Status:** resolved at the 2026-12-06 revision — C001-TS-1280 (`acceptance.md:1525`), C001-TS-1289 (`:1644`) and C001-TS-1291 run with the permission-mode flag "bypassPermissions" and the bypass opt-in flag (C001-REQ-1222, C001-REQ-1223), with a note at `:1651-1655`; C001-T-088 target aligned. Verified by the conductor.

### CR-117 — The "Answers applied" headers of CAP-12 and CAP-08 do not list Q-ts1289exit-01 and Q-ts0823cli-01
- **Severity:** minor
- **Refs:** C001-TS-1289, C001-TS-0823, C001-AC-1239.1, C001-AC-0819.1
- **Evidence:** CAP-12 header ends "… Q-resumecwd-01 (C001-TS-1325; …)" — `acceptance.md:38-44`; CAP-08 header ends "… Q-trustno-01 (C001-TS-0834, C001-TS-0851)." — CAP-08 `acceptance.md:34-37`.
- **Why it matters:** the headers index decided wording; the scenario notes cite the answers, so nothing is lost.
- **Suggested fix (spec author):** add "Q-ts1289exit-01 (C001-TS-1289)" and "Q-ts0823cli-01 (C001-TS-0823)".
- **Status:** resolved at the 2026-12-06 revision — both headers updated (CAP-12 `acceptance.md:45`, CAP-08 `:37`). Verified by the conductor from the test designer's hand-back.

### Rubric
| Rubric | Item | Result |
|---|---|---|
| acceptance | A1 | pass |
| acceptance | A2 Observable and concrete | CR-114, CR-116 |
| acceptance | A3, A4 | pass |
| acceptance | A5 | pass; cross-reference CR-113 |
| requirements | R3 Unambiguous | CR-115 (in C001-IF-004) |
| requirements | R7 Consistent | pass |
| interfaces | D3 | CR-115 |
| DoD | O1, O2 | pass (TR-05 459/459) |

### G2 readiness
No blocker and no major. P-01 chose to fix the five minors in this revision (20-plan questions-log Round 16, Q-minorfixes-01).

**Reviewed set of the D-046 to D-048 re-review (2026-12-06).** The frontmatter now holds the set of the D-049 re-review, so this set is reproduced here: [C001-TS-1289, C001-AC-1239.1, C001-REQ-1239, C001-TS-1290, C001-US-1210, C001-IF-004, C001-REQ-1230, C001-REQ-1231, C001-TS-0823, C001-AC-0819.1, C001-REQ-0819, C001-TS-0824, C001-US-0802, C001-REQ-1216, C001-REQ-0757, C001-TS-0795, C001-TS-0775, C001-TS-0776, C001-DOD-008, C001-DOD-012, C001-DOD-015]

## Revision re-review — D-045 (2026-12-05)

**Scope.** This is a focused re-review of the 10-spec revision for D-045 (Gate log 2026-12-05: "ConPTY adds raw control sequences of its own … so the 'standard error holds no raw U+001B / U+0007' steps of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 cannot be observed on Windows as written"). P-01 decided it in Round 42 (Q-ctrlwindows-01, "@unix + Windows unit checks (Recommended)"). It also verifies CR-107. The basis is `git diff -- 10-spec` against HEAD: the four `@unix` tags, the "Answers applied" header entry, the notes under C001-TS-1302 and C001-TS-1321 (the Windows escaping check), the C001-REQ-1242 coverage note, C001-DOD-037 and questions-log Round 42. P-01's answers are final; only their consequences are reviewed.

- Changed: C001-TS-1301, C001-TS-1302, C001-TS-1320, C001-TS-1321, C001-DOD-037.
- Linked IDs read:
  - C001-AC-1242.1 and C001-REQ-1242 with C001-TS-1303, C001-TS-1304 and C001-TS-1318.
  - C001-US-1204 and C001-US-1205.
  - C001-IF-004: "Escaping of untrusted text", "Terminal state", "Output" and the exit codes.
  - C001-DOD-012.
  - The note under C001-TS-1332 (checks (1)–(5)) and C001-TS-1328.
  - C001-TS-1240, C001-TS-1223 and C001-TS-1215, which the note cites for Windows.
  - C001-REQ-1248 and C001-REQ-1244, which C001-DOD-037 covers.
- Read only: C001-TC-084 and C001-T-083 (20-plan), `docs/parity-notes.md:179`, and the Unix harness `crates/oxigent-it/tests/cli_terminal.rs`.

The set replaces the frontmatter list. The D-044 set is reproduced at the end of its section. Not in the set: the rest of 20-plan (see "Downstream"), `change.md`, and earlier findings other than CR-107.

**Checks run.**
1. **Lint and trace.** `sdd lint 001 --phase 10-spec --json` gives 0 errors, 0 warnings, 0 info. `sdd trace 001` gives TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 459 AC, 16 NFR, 135 tasks, 1012 TS). No new ID was added.
2. **Tag form and decision.**
   - `@unix` sits on its own line inside the fence (`acceptance.md:739, 763, 795, 806`), as for C001-TS-1303 (`:775`).
   - The header names Q-ctrlwindows-01 with the four IDs (`:42-43`).
   - Option 1 (`questions-log.md:1185`) is applied as worded: the tags, the escape-module tests and a writer-capture unit check, with probe part (c) cited.
3. **Windows coverage of C001-REQ-1242.**
   - The Windows escaping check covers the tool input (9 rows), the tool name, the diagnostic text and the error report (`acceptance.md:829-832`). The escape-module tests of C001-TC-084 cover the escape function. C001-TS-1304 covers the "unchanged characters" side at binary level.
   - The check is observable: a writer capture, named inputs and named expected bytes, with no ConPTY involved.
   - Gap: the folder path and the update lines (CR-111).
4. **The other steps of the four on Windows.**
   - "the Bash call does not run" is covered by C001-TS-1240 (`:586-592`, untagged, with a terminal).
   - "the mock receives the first request" is covered by C001-TS-1223, a run that reaches the mock after a settings warning (`:291-296`). The skipped-entry rule itself is C001-REQ-0817.
   - The `json` record is covered by C001-TS-1215 (`:210-215`) and by probe part (a) (`parity-notes.md:179`). The probe ran once. JSON escaping is done by the serialiser and does not depend on the platform, so this is accepted.
   - Exit status: none of the four asserts one, and C001-TS-1215 asserts `<F>` on Windows. Coverage is complete apart from CR-111.
   - Unix observability: CR-108.
5. **Windows check against C001-IF-004 and checks (1)–(5).**
   - The escape form agrees with C001-IF-004: `\u{hex}`, and the serialiser's `\u00XX` inside the tool input (`oxigent-cli.md:203-213`). The line-feed exception agrees too (`:206-210`).
   - "no restore sequence" follows from "nothing has been written through the app's standard-output path" (`:250-252`).
   - The setup matches check (4): the terminal check of standard error is injected. No console-mode query result is needed, because nothing reaches standard output.
   - A failed console drain before the prompt is the best effort of check (3), so the prompt is still written.
   - Conflict with the colour sentence of C001-IF-004: CR-109.
6. **C001-DOD-037 against C001-DOD-012.**
   - C001-DOD-012 runs `@unix` scenarios on Linux and macOS only, and still names C001-TS-1302 as a handler test (`70-dod.md:60`). There is no conflict.
   - C001-DOD-037 now also covers C001-REQ-1242, which is inside C001-DOD-012's range. The restatement is CR-110.
7. **Other 10-spec text.** No NFR, architecture text (`architecture.md:249`), interface or other capability names the four scenarios with a platform. The notes at `acceptance.md:813-816` and `:887-890` make no platform claim.
8. **Was the C001-TS-1302 tag necessary?** Yes, as written. Its Given is "writing to a captured pseudo-terminal" (`:765`), which on Windows is a ConPTY pseudo console (`:770-771`), and probe part (b) shows such transcripts hold raw controls. A writer-capture Given would turn C001-TS-1302 into the TS-1302 part of the Windows check. The tag plus the check gives the same coverage, so this is not raised.
9. **CR-107:** verified (status updated in its entry).

**Limitations.** ConPTY behaviour rests on the probe recorded in `docs/parity-notes.md:179`. The Unix pty behaviour rests on the harness comment cited in CR-108. Only `sdd lint` and `sdd trace` were run; no cargo command, build or test.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 1 | 4 |

- The tags, the header entry and C001-DOD-012 follow the conventions. The Windows check agrees with C001-IF-004's escape form and with checks (1)–(5).
- **Major:** CR-108 (test designer).
- **Minors:** CR-109 (architect), CR-110 and CR-111 (test designer), CR-112 (conductor).
- CR-107 is verified.

### CR-108 — The U+000D row of C001-TS-1301 cannot pass as written on the Unix pseudo-terminal, whose output processing turns each line feed of the prompt into CR LF
- **Severity:** major
- **Refs:** C001-TS-1301, C001-AC-1242.1, C001-REQ-1242
- **Evidence:**
  - "And the bytes standard error holds for the prompt contain no raw <char>" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:745`; the row "| U+000D (carriage return)                    |" — `:752`
  - "**With a terminal**: standard input and standard error are attached to a pseudo-terminal" — `acceptance.md:21`
  - The prompt spans several lines: "Tool: <tool name>", "Input:", "<tool input as indented JSON>", … "Allow? [y] once, [n] deny, [a] always:" — `10-spec/50-interfaces/oxigent-cli.md:139-144`
  - The `cfg(unix)` harness of C001-T-083: "the pty's output processing writes each line feed as CR LF." — `crates/oxigent-it/tests/cli_terminal.rs:67-68`
- **Why it matters:**
  - The bytes read from the pty hold a raw U+000D before every line feed of the prompt, and the app did not write them. The input's carriage return reaches the prompt as the JSON escape `\r` (`oxigent-cli.md:211-213`).
  - After D-045, the Linux and macOS jobs are the only binary-level home of this step. C001-T-106 would stop on a defect of the D-045 kind. The issue predates D-045.
- **Suggested fix (owner: test designer):**
  - In the note under C001-TS-1302, state that a U+000D the pseudo-terminal's output processing puts directly before a line feed is not a byte of standard error and is not counted. The app's own raw CR, if a defect wrote one, would be followed by "x.txt".
  - 20-plan chooses the means: output processing off for the run, or CR-before-LF removed from the transcript.
  - The Windows check needs no change: a writer capture has no output processing.
- **Status:** fixed 2026-12-05 by the test designer (paragraph after the C001-TS-1302 note, `acceptance.md:774-777`: a U+000D the pseudo-terminal puts directly before a line feed is not counted; the app's own raw U+000D would be followed by "x.txt"; 20-plan chooses the means); not re-verified

### CR-109 — C001-IF-004 implies colour codes on a terminal standard error, which the Windows escaping check and C001-TS-1320/C001-TS-1321 forbid
- **Severity:** minor
- **Refs:** C001-IF-004, C001-REQ-1242, C001-TS-1320, C001-TS-1321, C001-DOD-037
- **Evidence:**
  - "No colour codes are written when standard error is not a terminal." — `10-spec/50-interfaces/oxigent-cli.md:316`
  - The fixed texts are "(labels, prompt questions, `warning: `, `error: `, the directory suffix of the permission handler and the restore sequence of "Terminal state") are written as they are" — `oxigent-cli.md:199-200`. Colour codes are not among them.
  - Windows check: "the terminal check of standard error is injected and answers that standard error is a terminal" — `acceptance.md:827-828`; "The captured bytes hold no raw U+001B" — `:834`. C001-TS-1320, run with a terminal: "And standard error holds no raw U+001B" — `:801`
- **Why it matters:** Line 316 reads as permission to colour terminal output, but the fixed-text list rules colour codes out, so C001-IF-004 can be read two ways. An implementer who colours `error:` on a terminal follows line 316 and fails the Windows check, C001-DOD-037, C001-TS-1320 and C001-TS-1321.
- **Suggested fix (owner: architect):** Replace the sentence with "The app writes no colour codes or other control sequences of its own to standard error; the restore sequence of "Terminal state" is the only one."
- **Status:** fixed 2026-12-05 by the architect (`oxigent-cli.md:316-318`, sentence as suggested; the next sentence starts "It is written only to a terminal, …"); not re-verified

### CR-110 — C001-DOD-037 restates the Windows escaping check and leaves out two of its parts
- **Severity:** minor
- **Refs:** C001-DOD-037, C001-TS-1321, C001-TS-1301, C001-REQ-1242
- **Evidence:**
  - The note: "and nothing has been written through the app's standard-output path before" — `acceptance.md:828`; "and the TS-1301 prompts show "rm -rf ~"" — `:833`
  - C001-DOD-037: "the Windows escaping check under C001-TS-1321 passes: standard error is a writer capture, the terminal check of standard error is injected and answers that standard error is a terminal, and each input of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 gets a fresh run. The captured bytes show the visible escape sequences of that scenario's Then steps. Apart from the line feeds where the layout starts a new line, …" — `10-spec/70-dod.md:85`. Neither part appears.
- **Why it matters:** The text after the colon reads as the definition of "passes", so the DoD item asks less than the note. CR-107 was the same kind of drift. "rm -rf ~" is the anti-spoofing point of C001-TS-1301, and on Windows only this check covers it.
- **Suggested fix (owner: test designer):** Reduce the clause to "the Windows escaping check under C001-TS-1321 passes as worded there" and drop the restatement, or add the two parts.
- **Status:** fixed 2026-12-05 by the test designer (first option: C001-DOD-037 reads "the Windows escaping check under C001-TS-1321 passes as worded there", `70-dod.md:85`); not re-verified

### CR-111 — The Windows escaping check leaves out the trust-prompt folder path and the update lines, yet the coverage note says it covers the C001-REQ-1242 row on Windows
- **Severity:** minor
- **Refs:** C001-REQ-1242, C001-AC-1242.1, C001-TS-1303, C001-TS-1318, C001-DOD-037
- **Evidence:**
  - "TS-1301, TS-1302, TS-1320 and TS-1321 are `@unix` (Q-ctrlwindows-01, D-045), and so are TS-1303 and TS-1318. On Windows, the Windows escaping check in the note under TS-1321, the escape-module tests of C001-TC-084 and C001-DOD-037 cover it." — `acceptance.md:1732-1735`
  - The check's inputs are only those of C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 — `acceptance.md:829-832`
  - C001-REQ-1242: "a tool name, tool input, folder path or permission update in a prompt" — `20-capabilities/CAP-12-cli-app/requirements.md:228`. C001-TS-1303 checks the folder path of the trust question (`acceptance.md:779`) and C001-TS-1318 the update line (`:576`).
- **Why it matters:** On Windows, the folder path shown by the trust handler and the update lines of the permission handler are checked only through the escape function of C001-TC-084, never through the writer that shows them. Both were Unix-only before D-045, but the note now claims Windows coverage of the whole row. The check runs at writer level and needs no file, so both values could be added at the same level.
- **Suggested fix (owner: test designer):** Add to the Windows escaping check and to C001-DOD-037 the folder path of C001-TS-1303, written by the trust handler, and the update line of C001-TS-1318, written by the permission handler. Alternatively, narrow the coverage note to say that on Windows these two values rest on C001-TC-084 alone. Both fit option 1 of Q-ctrlwindows-01, so no P-01 question is needed.
- **Status:** fixed 2026-12-05 by the test designer (first option: the Windows escaping check adds the update line of C001-TS-1318 written by the permission handler and the folder path of C001-TS-1303 written by the trust handler, `acceptance.md:835-838`); not re-verified. Also applied, conductor's choice on the observation below: exit status 3 added to check (5) (`acceptance.md:986`) and to C001-DOD-037

### CR-112 — Round 42 logs "Candidates considered: 4" but lists five candidates
- **Severity:** minor
- **Refs:** C001-REQ-1242, C001-TS-1321
- **Evidence:**
  - "- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4" — `10-spec/questions-log.md:1182`
  - It lists three options (`:1185-1187`) and two rejected candidates: "keep the steps on Windows unchanged … capture standard error to a file on Windows inside the scenario" — `:1188`
  - Round 41 records the same shape (3 options, 2 rejected) as 5 — `:1156, 1159-1162`
- **Why it matters:** The record of a material decision misstates how many candidates P-01 saw.
- **Suggested fix (owner: conductor):** Change the count to 5.
- **Status:** fixed 2026-12-05 by the conductor (`questions-log.md:1182`, count 5); not re-verified

**Observation outside the D-045 changes (not a finding).**
- Check (5) asks for the restore sequence "once before exit with status 0, with `<F>`, with 130 and with 143" (`acceptance.md:980`). The C001-TS-1330 rows check statuses 0 and 143 (`:911-913`).
- C001-IF-004 writes the sequence "before the app exits, whatever its exit code" (`oxigent-cli.md:234`). Exit code 3 is "The app ended because of an SDK error before or during a run" (`:289`).
- A line-based conversation whose later turn hits a storage failure can exit with status 3 after a control character. No check covers that exit on any platform.
- Suggestion (test designer): add status 3 to check (5) and C001-DOD-037 at the next C001-REQ-1248 revision, or record the gap as accepted.

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| stories | S1–S3, S5, S6 | n/a: no story changed |
| stories | S4 At least one requirement per story | pass: C001-US-1204 and C001-US-1205 list C001-REQ-1242 (`stories.md:54, 64`); TR-01 at 74 of 74 |
| requirements | R1 Singular outcome | pass: C001-REQ-1242 unchanged, one SHALL |
| requirements | R2 Testable | CR-108; CR-111 (binary level on Unix, unit level on Windows per Q-ctrlwindows-01) |
| requirements | R3 Unambiguous | pass: escape form and fixed texts defined in C001-IF-004 |
| requirements | R4 Correct EARS pattern | pass: ubiquitous, unchanged |
| requirements | R5 Implementation-free | pass: the statement points to C001-IF-004 |
| requirements | R6 Complete | pass: values, escape form and line-feed exception in C001-IF-004 (`oxigent-cli.md:188-216`) |
| requirements | R7 Consistent | CR-109 |
| requirements | R8 Feasible | pass: the Windows check needs no console and no ConPTY |
| requirements | R9 Necessary | pass: each change answers D-045 |
| requirements | R10 Units and limits | n/a: no measurable value changed |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority | pass: Must, unchanged |
| NFRs | N1–N5 | n/a: no NFR names C001-REQ-1242 or the four scenarios |
| acceptance | A1 Every REQ has AC, every AC has TS | pass: TR-02 and TR-03 at 459 of 459; the C001-REQ-1242 coverage row (`:1693`) is unchanged and still correct |
| acceptance | A2 Observable and concrete | CR-108 (Unix); the Windows check names inputs, setup and expected bytes |
| acceptance | A3 One behaviour per scenario | pass: the tags change no step |
| acceptance | A4 Error and abuse cases | pass: C0, C1, DEL and bidi rows of C001-TS-1301 and the OSC title of C001-TS-1302, all run by the Windows check |
| acceptance | A5 `n/a` justified | pass: "n/a: escaping has no failure path" (`:1693`) is credible |
| domain, interfaces, architecture | D1, D2 | n/a: no entity or lifecycle linked |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-109 |
| domain, interfaces, architecture | D4 Components | n/a: no component changed |
| domain, interfaces, architecture | D5 Decisions recorded | CR-112 |
| DoD and index | O1 Every REQ and NFR covered | pass: TR-05 at 459 of 459; C001-REQ-1242 is in C001-DOD-012 and now C001-DOD-037 |
| DoD and index | O2 Evidence types fit | pass on type (test-report); CR-110 on the wording |
| DoD and index | O3 Global items referenced | pass: unchanged (`70-dod.md:26-39`) |
| DoD and index | X1 Index is navigation only | n/a: 00-index unchanged |

### Why no further findings
- **Acceptance.** The four tags match the header and P-01's option. The note's reason matches probe part (b) (`parity-notes.md:179`). The "other steps" mapping holds (check 4). Two wording points are not raised because their meaning is clear in context:
  - In the C001-TS-1304 bullet (`acceptance.md:838-839`), the second clause rests on probe part (c), which ran once, on a usage error. Option 1 accepted that probe as the Windows evidence that escaped text survives ConPTY.
  - "writer capture" (note) and "redirected to a capture" (check 4) name the same setup.
- **Interfaces.** Apart from CR-109, the Windows check uses only rules that C001-IF-004 states.
- **DoD.** Apart from CR-110, C001-DOD-037 and C001-DOD-012 split the work without overlap or conflict.

### G2 readiness
No blocker. CR-108 should be fixed before G2; the fix is one sentence by the test designer. CR-109 to CR-112 can be fixed in the same pass or accepted at the gate. Q-ctrlwindows-01 is applied as answered, and no P-01 question is open.

### Downstream (20-plan)
- `60-test-plan.md:252`: add C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 to the `@unix` list.
- C001-TC-084 row (`:220`): add the Windows escaping check (unit level, Windows leg of `OS3`) and name its answer source for the handler runs (end of input or an injected reader), so no run waits on the console. Mark the probe outcome rule as met by D-045.
- C001-T-106 Done-when (`T-106-cli-approval-prompt-terminal-checks.md:66`) and C001-T-087 Done-when (`T-087-cli-sessions-exit-codes.md:87`): exempt the four as `@unix`. Split the Windows check: the C001-TS-1301 and C001-TS-1302 inputs in C001-T-106, the C001-TS-1320 and C001-TS-1321 inputs in C001-T-087. Tie each to C001-DOD-037.
- C001-T-082 verification split (`T-082-cli-stderr-escaping.md:28`): the four tests in `cli_escape.rs` become `#[cfg(unix)]`.
- After CR-108 is fixed: C001-T-106 adds the handling of a CR directly before a LF for the U+000D row.

**Reviewed set of the D-045 re-review (2026-12-05).** The frontmatter now holds the set of the D-046 to D-048 re-review, so this set is reproduced here: [C001-TS-1301, C001-TS-1302, C001-TS-1320, C001-TS-1321, C001-DOD-037, C001-AC-1242.1, C001-REQ-1242, C001-TS-1303, C001-TS-1304, C001-TS-1318, C001-US-1204, C001-US-1205, C001-IF-004, C001-DOD-012, C001-TS-1332, C001-TS-1328, C001-TS-1240, C001-TS-1223, C001-TS-1215, C001-REQ-1248, C001-REQ-1244, C001-TC-084, C001-T-083]

## Revision re-review — D-044 (2026-12-05)

**Scope.** Focused re-review of the 10-spec revision for D-044 (Gate log 2026-12-05: "D-044: C001-TS-1331 asserts the bytes of standard output and standard error with a terminal on every platform, but on Windows the ConPTY pseudo-console re-renders output and interprets the restore sequence, so the bytes never reach the harness (measured in C001-T-083)"), decided by P-01 in Round 40 of the questions log (Q-ts1331windows-01, "@unix + Windows unit tests (Recommended)"). The review also covers Q-compactorder-01 of the same round, and checks the fixes of CR-97 to CR-99. Basis: `git diff -- 10-spec` against HEAD (3 files, +40/−5): the `@unix` tag of C001-TS-1331 and its note, check (4) in the note under C001-TS-1332, the "Answers applied" line of the CAP-12 header, C001-DOD-037, and questions-log Round 40. P-01's answers are final; only their consequences are reviewed.

- Changed: C001-TS-1331, the note under C001-TS-1332, C001-DOD-037.
- Linked IDs read: C001-AC-1248.1 and C001-REQ-1248 with C001-TS-1326 to C001-TS-1330 and C001-TS-1333; C001-US-1204, C001-US-1205; C001-IF-004 "Terminal state"; C001-REQ-1244 (C001-DOD-037 covers it); C001-DOD-012; C001-COMP-015. C001-ADR-010 and C001-ADR-011 (20-plan) were read only.
- For Q-compactorder-01: C001-REQ-1004, C001-REQ-1005, C001-AC-1004.1, C001-AC-1005.1, C001-TS-1012, C001-TS-1015, C001-TS-1219 (C001-AC-1207.1); C001-COMP-008 (state-machines §6), architecture §3, `sequences/compaction.md`.
- For CR-97 to CR-99: C001-IF-011 §8, C001-AC-0773.1, C001-AC-0774.1, C001-TS-07545, C001-TS-07518, C001-AC-0728.1, the C001-REQ-0773 coverage row.

The set is in the frontmatter. The set of the D-038 to D-041 re-review is reproduced at the end of its section. Not in the set: 20-plan (see "Downstream" below), `change.md`, and earlier findings other than CR-97 to CR-99, which keep their last recorded status.

**Checks run.**
1. **Lint and trace.** `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 459 AC, 16 NFR, 135 tasks, 1012 TS). No new ID, so the index counts are unchanged.
2. **Tag form.** `@unix` sits on its own line above the outline, inside the fence (`acceptance.md:877`), as for C001-TS-1318 (`:569`) and C001-TS-1303 (`:768`). The header defines `@unix` as "Linux and macOS jobs only" (`:38`) and names "Q-ts1331windows-01 (C001-TS-1331)" under "Answers applied" (`:41`). P-01's option 1 (`questions-log.md:1134`) is applied as worded: the tag, plus a byte test of the restore writer with standard error redirected and the mode query injected.
3. **Coverage of C001-REQ-1248 per platform.**
   - Unix: C001-TS-1326 to C001-TS-1333 cover it at binary level.
   - Windows: checks (1)–(4) under C001-TS-1332 cover it at unit level, except the mode-on outcome (CR-101). The six other byte scenarios cannot be observed on Windows (CR-100).
4. **Check (4) against checks (1)–(3), IF-004 and the TS-1331 rows.**
   - Row counts match "exactly once per result text holding a control character that triggers it and none for the other rows": U+0008, U+000B, U+000D, U+001F, U+007F and U+009F give 1; U+000A, U+0009, U+00A0 and U+202E give 0. The trigger classes match `acceptance.md:47-49` and `oxigent-cli.md:224-226`.
   - The query-failed and mode-off outcomes match checks (1) and (2) and `oxigent-cli.md:258-264`.
   - The setup is open on three points (CR-104), and the stdout reason in the TS-1331 note conflicts with the setup (CR-105).
5. **Coverage table, C001-REQ-1248 row (`acceptance.md:1638`).** Still correct. It lists scenarios without platform marks, as the C001-REQ-1242 row (C001-TS-1303) and the C001-REQ-1246 row (C001-TS-1318) already do for `@unix`. On Windows, the boundary class now lives in check (4).
6. **Other 10-spec text that assumes TS-1331 runs on Windows.**
   - C001-DOD-012 does (CR-102).
   - The note at `acceptance.md:804-807` cites TS-1331 for scenarios that run on Windows. Its statement is about behaviour and still holds by C001-REQ-1248; on Windows, the count-0 rows of check (4) support it. Not raised.
   - Architecture §6.1 (`architecture.md:249`) and IF-004 make no platform claim about the tests.
   - C001-ADR-011 names no TS-1331. It says only "Every CAP-12 scenario drives the real `oxigent` binary through the harness … a Unix pty, or ConPTY on Windows" (`ADR-011:12-14`).
7. **Q-compactorder-01.**
   - C001-REQ-1004 (`CAP-10 requirements.md:51`), C001-REQ-1005 (`:59`), C001-TS-1012 (`CAP-10 acceptance.md:153-154`) and C001-TS-1015 (`:183`) fix no relative order.
   - C001-TS-1219 (`CAP-12 acceptance.md:256`) puts the cleared status first, as decided.
   - No order is given in the protocol API doc comment (`oxigent-protocol-api.md:290-291`), the glossary "Compact boundary" (`glossary-delta.md:34`) or the CAP-10 parity table (`requirements.md:183`).
   - Three architecture and domain artifacts give the opposite order: CR-103.
8. **CR-97 to CR-99.** All three fixes verified (statuses updated in their entries).

**Limitations.** ConPTY behaviour rests on D-044's measurement (`change.md:59`) and on the critic's knowledge; nothing was run. 20-plan was not reviewed. No cargo, build or test was run.

### Summary
| blocker | major | minor |
|---|---|---|
| 1 | 3 | 4 |

- The tag and header follow the CAP-12 convention. Check (4) agrees with checks (1)–(3), with IF-004 and with the TS-1331 rows on the outcomes it names.
- **Blocker CR-100 (P-01, then test designer):** the cause of D-044 applies to six more scenarios that still run on Windows. Q-restorewindows-01 asks P-01 how to cover them.
- **Majors:** CR-101 (test designer), CR-102 (test designer), CR-103 (architect; one optional step for the test designer).
- **Minors:** CR-104, CR-105 (test designer), CR-106 (architect), CR-107 (test designer, fix verification).
- CR-97 to CR-99 are verified.

### CR-100 — Six other scenarios assert restore-sequence bytes on a terminal standard error and still run on Windows, where the D-044 measurement says those bytes never reach the harness
- **Severity:** blocker
- **Refs:** C001-REQ-1248, C001-AC-1248.1, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1333, C001-DOD-012
- **Evidence:**
  - The new note states the cause in general terms: "it interprets the restore sequence instead of passing its bytes on" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:900-901`. D-044: "No safe way exists to make stderr a terminal yet capture its bytes on Windows." — `change.md:59`
  - "**With a terminal**: standard input and standard error are attached to a pseudo-terminal" — `acceptance.md:21`
  - None of these six scenarios carries a tag:
    - C001-TS-1326: "And the bytes of standard error hold the restore sequence directly followed by the line "Tool: Bash" of the approval prompt" — `acceptance.md:819`
    - C001-TS-1327: "Then the bytes of standard error hold the restore sequence directly followed by "warning: discarded 1 line(s) typed during the turn"" — `:835`
    - C001-TS-1328: "whose standard error is a captured pseudo-terminal" — `:841`; "Then the captured standard error holds the restore sequence before the folder path" — `:843`
    - C001-TS-1329: "Then the bytes of standard error hold the restore sequence once between the first result and the request of the second turn" — `:855`
    - C001-TS-1330: "And the bytes of standard error hold the restore sequence exactly <count> time(s)" — `:864`
  - C001-TS-1333: "Then the bytes of standard error hold the restore sequence directly followed by the line "Tool: Read"" — `:935`
  - C001-DOD-012: "passes as an automated test of the `oxigent` binary in CI on Linux, macOS and Windows" — `70-dod.md:60`
- **Why it matters:**
  - The six scenarios need standard error to be a terminal, because the sequence is written only then. They also need its bytes captured. Per D-044, both cannot hold on Windows, and the spec now states that fact itself (`:900-901`). The spec therefore contradicts itself: six of its scenarios cannot pass on a platform where they must.
  - They are planned in C001-T-106 (TS-1326, TS-1327, TS-1333), C001-T-084 (TS-1329), C001-T-086 (TS-1328) and C001-T-088 (TS-1330). Each would block on a defect identical to D-044 and need another G2 revision.
  - The answer to Q-ts1331windows-01 covered only C001-TS-1331, so the way forward needs P-01.
- **Suggested fix (owner: test designer, after P-01 answers Q-restorewindows-01):**
  - With the recommended option, tag C001-TS-1326 to C001-TS-1330 and C001-TS-1333 `@unix`, and add them to "Answers applied".
  - Widen the TS-1331 note to name them.
  - Extend the note under C001-TS-1332 with unit-level Windows checks of each write point: before an approval or trust prompt, after the ERR-CLI-009 notice; at each return to the input prompt; before exit, whatever the status. Add the mode-on outcome (CR-101).
  - Under the coverage table, add one sentence: the C001-REQ-1248 row is Unix-only at binary level, and on Windows the checks under C001-TS-1332 and C001-DOD-037 cover it.
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 (Q-restorewindows-01, Round 41: "@unix + unit checks (Recommended)") by the test designer: the six scenarios tagged `@unix` (CAP-12 `acceptance.md:815, 833, 843, 856, 865, 948`), header "Answers applied" (`:42`), TS-1331 note (`:904-909`), check (5) per write point under C001-TS-1332 (`:933-945`; the prompt write point placed directly before the ERR-CLI-009 notice, per C001-IF-004 and C001-TS-1327), coverage-table sentence (`:1692-1694`); verified 2026-12-05 in the D-044 fix verification: C001-TS-1326 to C001-TS-1330 and C001-TS-1333 carry `@unix` (CAP-12 `acceptance.md:815, 833, 843, 856, 865, 948`) and are named under "Answers applied" (`:42`); the TS-1331 note names them (`:904-909`); check (5) (`:937-945`) covers each write point of C001-IF-004 "Terminal state" with the mode on, and the case without a triggering character, as option 1 of Q-restorewindows-01 words it; the coverage-table note (`:1692-1694`) agrees with the C001-REQ-1248 row (`:1657`). The prompt write point, "directly followed by the ERR-CLI-009 notice when typed-ahead lines were discarded" (`:941`), departs from the suggested fix ("after the ERR-CLI-009 notice"); the suggested fix was wrong and the new text is right: IF-004 writes the sequence "before the first line of the prompt, the ERR-CLI-009 notice included" (`oxigent-cli.md:231-232`), and C001-TS-1327 expects the restore sequence "directly followed by "warning: discarded 1 line(s) typed during the turn"", then "Tool: Bash" (`acceptance.md:838-839`). The C001-DOD-037 summary of check (5) is CR-107

### CR-101 — Check (4) and C001-DOD-037 leave out the mode-on outcome of C001-IF-004, the one Windows path that C001-TS-1331 covered
- **Severity:** major
- **Refs:** C001-REQ-1248, C001-IF-004, C001-TS-1332, C001-DOD-037
- **Evidence:**
  - IF-004 has three outcomes. The first is "query succeeds, `ENABLE_VIRTUAL_TERMINAL_PROCESSING` (0x0004) set: the terminal interprets control sequences;" — `10-spec/50-interfaces/oxigent-cli.md:258-259`
  - "the pseudo-console of the Windows CI job turns virtual terminal processing on" — `acceptance.md:914`. So on Windows, C001-TS-1331 exercised the mode-on path.
  - Check (4) names only two outcomes: "when the query fails on a handle that counts as a terminal, … when the query succeeds with virtual terminal processing off, they hold no restore sequence" — `acceptance.md:923-926`. Checks (1) and (2) cover the same two (`:917-919`).
  - "C001-REQ-1248 still holds on Windows; check (4) of the note under TS-1332 covers it there." — `acceptance.md:901-902`
  - C001-DOD-037 likewise names only "when the query fails on a terminal handle, and none when the query succeeds with virtual terminal processing off" — `70-dod.md:85`
- **Why it matters:** Mode on is the path a Windows Terminal or ConPTY user takes. After the revision, no check in 10-spec observes the restore bytes on Windows with the mode on. An implementation that writes the sequence only when the query fails would pass checks (1)–(4) and C001-DOD-037. The plan's unit test injects "mode on" (`20-plan/60-test-plan.md:265`), but the spec and its DoD item do not require it, so "covers it there" claims more than the checks hold.
- **Suggested fix (owner: test designer):**
  - In check (4), add: "when the query succeeds with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, the captured bytes hold the restore sequence exactly once per result text holding a control character that triggers it and none for the other rows".
  - Add the same clause to C001-DOD-037.
  - Together with CR-100, add the write-point check (5).
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the test designer; verified 2026-12-05 in the D-044 fix verification: check (4) gives the mode-on outcome together with the query-failed one, "when the query fails, and when the query succeeds with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, the captured bytes hold the restore sequence exactly once per result text holding a control character that triggers it and none for the other rows" (`acceptance.md:933-936`); C001-DOD-037 carries the same clause (`70-dod.md:85`); check (5) adds the mode-on outcome at each write point (`:937-945`), so "checks (4) and (5) of the note under TS-1332 cover it there" (`:908-909`) no longer claims more than the checks hold

### CR-102 — C001-DOD-012 requires every non-`@oracle` CAP-12 scenario, C001-TS-1331 included, to pass on Windows
- **Severity:** major
- **Refs:** C001-DOD-012, C001-TS-1331, C001-REQ-1248
- **Evidence:**
  - "Every acceptance scenario of C001-CAP-12 that is not tagged `@oracle` passes as an automated test of the `oxigent` binary in CI on Linux, macOS and Windows, the scenarios tagged `@windows-no-gitbash` in the Windows job without Git Bash" — `70-dod.md:60`
  - Compare C001-DOD-002: "the `@unix` examples on Linux and macOS" — `70-dod.md:50`
  - CAP-12 has `@unix` at `acceptance.md:569, 768, 877` and `@windows-gitbash` at `:1167`
- **Why it matters:** As written, the item can be met only if C001-TS-1331 passes on Windows, which D-044 shows cannot happen. The final DoD check would fail. The Done-when of C001-T-078 to C001-T-106 copies "on Linux, macOS and Windows (C001-DOD-012)". The gap already existed for C001-TS-1303, C001-TS-1318 and C001-TS-1305; the D-044 decision now rests on it too.
- **Suggested fix (owner: test designer):** "…passes as an automated test in CI on Linux, macOS and Windows, the scenarios and examples tagged `@unix` on Linux and macOS only, those tagged `@windows-gitbash` in the Windows job with Git Bash, and those tagged `@windows-no-gitbash` in the Windows job without Git Bash". C001-TS-1302 and C001-TS-1328 test a handler, not the binary. Either drop "of the `oxigent` binary" or name these two as exceptions.
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the test designer; verified 2026-12-05 in the D-044 fix verification: C001-DOD-012 runs the `@unix` scenarios and examples on Linux and macOS only, and the `@windows-gitbash` and `@windows-no-gitbash` ones in their Windows jobs. It names C001-TS-1302 and C001-TS-1328 as the tests that drive the terminal handlers (`70-dod.md:60`); they are the only CAP-12 scenarios whose Given names a handler instead of the binary (`acceptance.md:762, 845`). The tags it names are the ones the file uses (`@unix` from `:570`, `@windows-gitbash` at `:1186, 1212`, `@windows-no-gitbash` at `:1196`)

### CR-103 — Architecture §3, the compaction sequence and the compaction state table give the boundary-first order that P-01 declined in Q-compactorder-01
- **Severity:** major
- **Refs:** C001-REQ-1004, C001-REQ-1005, C001-TS-1219, C001-TS-1012, C001-COMP-008
- **Evidence:**
  - "6 compact boundary emitted and recorded; 7 status cleared; 8 next request" — `10-spec/60-architecture/architecture.md:193`
  - "C001_COMP_003-->>APP: compact boundary (trigger auto, pre_tokens)" — `10-spec/60-architecture/sequences/compaction.md:37`, then "C001_COMP_003-->>APP: status message with no status" — `:39`. The diagram "realizes C001-TS-1001, C001-TS-1009, C001-TS-1012, C001-TS-1015" — `:8`
  - "emit compact boundary `auto` with pre-compaction context size (C001-REQ-1005); status cleared;" — `10-spec/40-domain/state-machines.md:296`
  - "Then the stream holds a status message "compacting", then a status message without a status, then a compact-boundary message with trigger "auto", before the result message" — `20-capabilities/CAP-12-cli-app/acceptance.md:256`
  - "C001-REQ-1004, C001-REQ-1005, C001-TS-1012 and C001-TS-1015 fix no relative order, C001-TS-1219 puts the cleared status first." — `questions-log.md:1143`. The option not taken: "Revert to the old order — boundary first" — `:1146`. Answer: "Keep, name in CHANGELOG (Recommended)" — `:1148`
- **Why it matters:**
  - The question's premise missed these three artifacts. They state the alpha.5 order, which P-01 declined, while C001-TS-1219 and the answer state the opposite (R7, D2).
  - An implementer or reviewer who follows the architecture would restore boundary first and fail C001-TS-1219.
  - Only that CLI scenario pins the order. The SDK-level scenarios of CAP-10 would not catch the change, though library users see the same stream.
- **Suggested fix:**
  - Owner architect:
    - `architecture.md:193`: "6 status cleared; 7 compact boundary emitted and recorded; 8 next request".
    - `sequences/compaction.md`: move line 39 above line 37.
    - `state-machines.md:296`: "…; status cleared; emit compact boundary `auto` …; append boundary and summary records …".
  - Optional, owner test designer: in C001-TS-1012 add "And the status message without a status comes before the compact-boundary message", so CAP-10 pins the SDK order kept by Q-compactorder-01.
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the architect (`architecture.md:193`, `sequences/compaction.md:37-39`, `state-machines.md:296`, status cleared before the boundary) and the test designer (optional step: C001-TS-1012 last step, CAP-10 `acceptance.md:155`); verified 2026-12-05 in the D-044 fix verification: architecture §3 reads "6 status cleared (Q-compactorder-01); 7 compact boundary emitted and recorded" (`architecture.md:193`); the sequence sends "status message with no status" before "compact boundary" (`sequences/compaction.md:37-38`); state-machines §6 clears the status before it emits the boundary (`state-machines.md:296`), and its diagram edge "Rebuilding --> Normal : boundary emitted" (`:281`) agrees. The optional step "And the status message without a status comes before the compact-boundary message" (CAP-10 `acceptance.md:155`) agrees with C001-TS-1219 (CAP-12 `acceptance.md:257`); C001-TS-1015 and C001-TS-1016 fix no order (CAP-10 `acceptance.md:184, 192`), and C001-REQ-1004 and C001-REQ-1005 tie both messages to the end of the compaction (CAP-10 `requirements.md:51, 59`), so no scenario or requirement contradicts the step

### CR-104 — Check (4) leaves its setup open: no terminal answer is injected, no write point is named, and no fresh run per row is required
- **Severity:** minor
- **Refs:** C001-TS-1332, C001-DOD-037, C001-IF-004
- **Evidence:**
  - "the bytes of the restore writer, with standard error redirected to a capture and the console-mode query injected, for result texts holding the characters of the TS-1331 rows: when the query fails on a handle that counts as a terminal, the captured bytes hold the restore sequence exactly once per result text" — `acceptance.md:921-925`
  - "query fails while standard error is a terminal (`is_terminal()` true)" — `oxigent-cli.md:261`
  - "The app therefore records, for the run, whether any character it has written to standard output is a control character" — `oxigent-cli.md:224-225`
  - C001-DOD-037 drops "none for the other rows" from the query-failed case — `70-dod.md:85`
  - "restore writer" occurs in 10-spec only at `acceptance.md:922` and `70-dod.md:85`; it is a 20-plan term.
- **Why it matters:**
  - With standard error redirected, `is_terminal()` is false. If only the query is injected, the IF-004 rule writes nothing, and "exactly once" cannot hold.
  - TS-1331's count of 1 comes from the single write before exit. Check (4) names no write point.
  - The record is per run and stays set. If rows share one state, the count-0 rows write the sequence too.
  - Two implementers could build different tests.
- **Suggested fix (owner: test designer):** "(4) on Windows, for each TS-1331 row in a fresh run: the result text written through the app's standard-output path, standard error redirected to a capture, the console-mode query result and the terminal check of standard error both injected, then the write before exit: …". Name the writer by function, "the part of the CLI app that writes the restore sequence (C001-IF-004 'Terminal state')". In C001-DOD-037, add "and none for the other rows".
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the test designer; verified 2026-12-05 in the D-044 fix verification: check (4) runs each TS-1331 row in a fresh run, writes the result text through the app's standard-output path, injects both the console-mode query result and the terminal check ("the terminal check answering that standard error is a terminal"), names the write point ("the write before exit"), and names the writer by its function with C001-IF-004 "Terminal state" (`acceptance.md:928-933`); C001-DOD-037 adds "and none for the other rows" to the query-failed case (`70-dod.md:85`); outside this report, "restore writer" occurs in 10-spec only in P-01's verbatim option text (`questions-log.md:1134`)

### CR-105 — The TS-1331 note says ConPTY re-renders standard output, while the file's setup captures standard output apart from the terminal
- **Severity:** minor
- **Refs:** C001-TS-1331, C001-AC-1248.1
- **Evidence:**
  - "standard input and standard error are attached to a pseudo-terminal, and standard output is captured separately" — `acceptance.md:21-22`
  - "the ConPTY pseudo-console of Windows re-renders standard output, so U+0008, U+001F, U+007F and U+009F do not reach the harness" — `acceptance.md:899-900`
  - C001-TS-1332, which checks standard output "with U+001B unchanged" (`:909`), passes on Windows: "TS-1332 (3 platforms) … pass" — `20-plan/50-tasks/T-083-cli-terminal-module.md:16`
- **Why it matters:** Under the file's own setup, standard output never passes through the pseudo-console, so the first reason cannot hold as written. A reader cannot tell which of two things is true:
  - The Windows harness does not capture standard output separately while standard error is a terminal. Then the standard-output steps of C001-TS-1326 (`:818`) and C001-TS-1330 fail on Windows too.
  - Or the stated reason is wrong.
- **Suggested fix (owner: test designer, with the C001-T-083 measurement):**
  - Either keep only the standard-error reason: "the ConPTY pseudo-console interprets the restore sequence written to a terminal standard error instead of passing its bytes on, and no safe way exists to make standard error a terminal and capture its bytes (D-044)".
  - Or, if the harness cannot separate standard output on Windows, state this in the "With a terminal" bullet and handle the standard-output steps under CR-100.
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the test designer (first option); verified 2026-12-05 in the D-044 fix verification: the TS-1331 note keeps only the standard-error reason, "the ConPTY pseudo-console of Windows interprets the restore sequence written to a terminal standard error instead of passing its bytes on" (`acceptance.md:905-907`), which agrees with "standard output is captured separately" (`:21-22`). Limitation: the C001-T-083 report ("TS-1332 (3 platforms) … pass", `T-083-cli-terminal-module.md:16`) shows standard output captured separately while standard error is a file, not while it is a pseudo-terminal. No Windows scenario of the reviewed set now depends on the second case. A Windows run of C001-TS-1321 (a terminal and a parsed standard output), one candidate for the measurement agreed in Q-ctrlwindowsmeasure-01 (`questions-log.md:1167-1175`), would confirm it

### CR-106 — C001-COMP-015 does not list C001-REQ-1248 among the requirements it realizes
- **Severity:** minor
- **Refs:** C001-COMP-015, C001-REQ-1248
- **Evidence:**
  - "resets terminal state before prompts and at exit once standard output has received a control character" — `architecture.md:173`
  - The Realizes list runs "… C001-REQ-1246, C001-REQ-1247, C001-NFR-005 …" with no C001-REQ-1248 — `architecture.md:174`
  - The first runtime flow lists "terminal state restored when earlier standard output held a control character" in step 7, but its Realizes cell lists "C001-REQ-1244, C001-REQ-1246" and not C001-REQ-1248 — `architecture.md:191`
- **Why it matters:** D4: no component realizes C001-REQ-1248. The component view, and any task-to-component check built on it, has no owner for the rule that D-044 changes.
- **Suggested fix (owner: architect):** add C001-REQ-1248 to the Realizes list of C001-COMP-015 and to the Realizes cell of the "Query with tool use and permission prompt" flow.
- **Status:** resolved at the 2026-12-05 D-044 fix verification; fixed 2026-12-05 by the architect; verified 2026-12-05 in the D-044 fix verification: C001-REQ-1248 is in the Realizes list of C001-COMP-015 (`architecture.md:174`) and in the Realizes cell of the "Query with tool use and permission prompt" flow (`:191`)

### CR-107 — C001-DOD-037 says the restore sequence is captured before exit "whatever the exit status", while check (5) asks for three statuses
- **Severity:** minor
- **Refs:** C001-DOD-037, C001-TS-1332, C001-REQ-1248, C001-IF-004
- **Evidence:**
  - "with the mode set, the restore sequence is captured at each write point, before an approval or trust prompt, at each return to the input prompt and before exit whatever the exit status, and not at all when standard output received no such character (check 5)" — `10-spec/70-dod.md:85`
  - Check (5): "once before exit with status 0, with `<F>` and with 143" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:943`
  - "3. before the app exits, whatever its exit code." — `10-spec/50-interfaces/oxigent-cli.md:234`; the exit codes include "130 | Single-turn run interrupted with Ctrl+C" — `oxigent-cli.md:290`
- **Why it matters:**
  - On Windows, C001-DOD-037 is the only evidence item for the write points of C001-REQ-1248. It cites check (5) as its source but states a wider outcome than check (5) asks for.
  - An auditor can either accept a three-status test as proof of "whatever the exit status", which claims more than was tested, or reject it and ask for tests that the note does not name.
  - Status 130 can follow a control character on standard output. A JSON-lines run writes each message as it is produced, and the serialiser writes U+007F to U+009F as they are (`oxigent-cli.md:226-227, 301`).
- **Suggested fix (owner: test designer):** In C001-DOD-037, replace "before exit whatever the exit status" with "before exit with status 0, with the failed-run status and with 143". Or, if the Windows evidence should also cover the interrupt exit, add 130 to check (5) ("once before exit with status 0, with `<F>`, with 130 and with 143") and keep C001-DOD-037 in step.
- **Status:** resolved at the 2026-12-05 D-045 re-review; fixed 2026-12-05 by the test designer (second option, conductor's choice); verified 2026-12-05: check (5) reads "once before exit with status 0, with `<F>`, with 130 and with 143" (`acceptance.md:980`) and C001-DOD-037 "once before exit with status 0, with the failed-run exit status, with 130 and with 143" (`70-dod.md:85`); both name the same four statuses and neither says "whatever the exit status", so the DoD item no longer claims more than check (5) asks. Exit status 3 is in neither (observation in the D-045 section)

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| stories | S1–S3, S5, S6 | n/a: no story changed |
| stories | S4 At least one requirement per story | pass: C001-US-1204 and C001-US-1205 list C001-REQ-1248 (`stories.md:54, 64`); TR-01 at 74 of 74 |
| requirements | R1 Singular outcome | pass: C001-REQ-1248, 1244, 1004 and 1005 unchanged, one SHALL each |
| requirements | R2 Testable | pass: binary level on Unix, unit level on Windows (Q-ts1331windows-01); the gaps of the Windows evidence are CR-100 and CR-101 |
| requirements | R3 Unambiguous | pass: "restore sequence" and "control character that triggers it" defined (`acceptance.md:46-49`) |
| requirements | R4 Correct EARS pattern | pass: unchanged |
| requirements | R5 Implementation-free | pass: the requirements point to C001-IF-004 |
| requirements | R6 Complete | pass: IF-004 names the three console-mode outcomes and the state left unreset |
| requirements | R7 Consistent | CR-103 |
| requirements | R8 Feasible | pass: the Windows checks need no terminal and no console change |
| requirements | R9 Necessary | pass: each change answers D-044 |
| requirements | R10 Units and limits | n/a: no measurable value changed |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority | pass: Must, unchanged |
| NFRs | N1–N5 | n/a: no NFR is linked to the changed IDs |
| acceptance | A1 Every REQ has AC, every AC has TS | CR-101 (TR-02 and TR-03 at 459 of 459; the C001-REQ-1248 coverage row is still correct, check 5) |
| acceptance | A2 Observable and concrete | CR-100, CR-104, CR-105 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases | pass: C001-TS-1332 (standard error not a terminal); checks (1) and (3) (failed query, failed flush) |
| acceptance | A5 `n/a` justified | pass: the authorization cell of C001-REQ-1248 is unchanged and credible |
| domain, interfaces, architecture | D1 | n/a: no entity changed |
| domain, interfaces, architecture | D2 Lifecycles | CR-103 (state-machines §6, Rebuilding row) |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass: IF-004 "Terminal state" unchanged |
| domain, interfaces, architecture | D4 Components | CR-106 |
| domain, interfaces, architecture | D5 Decisions with alternatives | pass: Q-ts1331windows-01 with 2 options and 2 rejected candidates (`questions-log.md:1133-1136`) |
| DoD and index | O1 Every REQ and NFR covered | pass: C001-REQ-1248 is covered by C001-DOD-012 and C001-DOD-037; TR-05 at 100 % |
| DoD and index | O2 Evidence fits the statements | CR-102, CR-101 (C001-DOD-037) |
| DoD and index | O3 Global items | pass: unchanged |
| DoD and index | X1 Index is navigation only | pass: unchanged |
| plan | P1–P7 | n/a: 10-spec review; downstream items below |

### Why no further findings
- **Stories and requirements.** No story or requirement text changed. C001-REQ-1248 still points to IF-004 for the Windows condition. P-01's choice to drop Windows from TS-1331 is final and not re-argued.
- **Acceptance.**
  - The tag, the header line and the TS-1331 rows agree with the convention. Check (4) agrees with checks (1)–(3) on the two outcomes it names.
  - The note at `:804-807` was checked and not raised (check 6).
  - The gaps are CR-100, CR-101, CR-104 and CR-105.
- **Domain, interfaces, architecture.** IF-004 is unchanged and consistent with the checks. Architecture §6.1 makes no claim about the tests. The disagreements are CR-103 and CR-106.
- **DoD and index.** C001-DOD-037 keeps its evidence type and Covers cell. The index is unchanged.

### G2 readiness (this revision)
**Ready for re-approval** (fix verification, 2026-12-05): no blocker or major is open. This supersedes "G2 readiness (this revision)" of the D-038 to D-041 section.

- **Verified:** CR-100 to CR-106 (statuses in their entries). P-01 answered Q-restorewindows-01 in Round 41, and the test designer applied the answer.
- **Before re-approval (recommended):** CR-107 (test designer, minor): align the exit clause of C001-DOD-037 with check (5). It needs no decision from P-01.
- **Checks:** `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (459 REQ, 1012 TS); no new ID.
- **Defects:** D-044 stays open in `change.md` until C001-T-083 records its fix.
- No blocker or major is open among CR-76 to CR-107. Earlier findings keep their last recorded status.
- **Additions to the Downstream list below:** `60-test-plan.md` §5 also needs check (5). The alpha.6 CHANGELOG entry that Q-compactorder-01 asks for has no task or step in 20-plan: no 20-plan file names Q-compactorder-01.

**Downstream (20-plan, not reviewed; for the plan revision that also carries D-043):**
- `60-test-plan.md` §5: the `@unix` row lacks C001-TS-1331. The paragraph at `:263-267` names three outcomes; add check (4), and the mode-on outcome once CR-101 is fixed.
- C001-TC-085: environment `unix` for C001-TS-1331.
- C001-T-083: step 7 (`T-083-cli-terminal-module.md:57`) and Done-when "C001-TS-1331 and C001-TS-1332 pass against the binary on the three platforms" (`:67`).
- The Done-when items of C001-T-084, C001-T-086, C001-T-088 and C001-T-106, per the answer to CR-100.
- C001-ADR-011 "Consequences": could record that ConPTY does not pass terminal output bytes through (D-044).

**Observation outside the reviewed set (no finding).**
- C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 check for no raw control character on standard error, either with a terminal or with a captured pseudo-terminal, and they run on Windows.
- ConPTY writes escape sequences of its own when it renders. This is the critic's knowledge, not measured. ConPTY also drops or re-renders control characters (D-044).
- Their Windows legs may therefore hit the same limit in C001-T-087 and C001-T-106. A measurement of one of them with the C001-T-083 harness before those tasks start would settle it.

**Reviewed set of the D-044 re-review (2026-12-05).** The frontmatter now holds the set of the D-045 re-review, so this set is reproduced here: [C001-TS-1331, C001-TS-1332, C001-DOD-037, C001-AC-1248.1, C001-REQ-1248, C001-TS-1326, C001-TS-1327, C001-TS-1328, C001-TS-1329, C001-TS-1330, C001-TS-1333, C001-US-1204, C001-US-1205, C001-IF-004, C001-REQ-1244, C001-DOD-012, C001-COMP-015, C001-ADR-010, C001-ADR-011, C001-REQ-1004, C001-REQ-1005, C001-AC-1004.1, C001-AC-1005.1, C001-TS-1012, C001-TS-1015, C001-TS-1219, C001-REQ-1207, C001-AC-1207.1, C001-COMP-008, C001-IF-011, C001-REQ-0773, C001-REQ-0774, C001-AC-0773.1, C001-AC-0774.1, C001-TS-07545, C001-TS-07518, C001-AC-0728.1, C001-COMP-016]

## Revision re-review — D-038 to D-041 (2026-12-05)

**Scope.** Focused re-review of the 10-spec revision opened on 2026-12-05 (Gate log: "D-038, D-039, D-040, D-041 raised by C001-T-134: Git Bash session query format and /tmp source (IF-011 §8), case nesting parse time (IF-011 §4.1), TS-07518 rows naming a read-only command, unset subscript wording (IF-011 §4.2)"), decided by P-01 in Round 39 of the questions log (Q-mountparse-01, Q-casenesting-01, Q-ts07518rows-01, and the facts recorded there without a question). Basis: `git diff` of `10-spec/` against HEAD (7 files, +220/−56). P-01's answers are final; only their consequences are reviewed.

- Changes: C001-IF-011 §4.1 "Nesting bound" (the `case` bullet, "Exact kinds", the D-031 and D-040 code notes), §4.2 "Evaluating subcommands" item 3, §8 "Git Bash paths without a drive" items 3, 4 and 6 and its code note, §11 (bullet and rows D-038 to D-040); C001-TS-07518 rows 2–3 and note; C001-TS-07520 rows 18–19, note and test-first note; the placeholder note of C001-AC-0773.1; C001-TS-07537 rows 6–7 and note; the new C001-TS-07545; the coverage rows of C001-REQ-0749 and C001-REQ-0774, the coverage note and the answers paragraph of the acceptance file; glossary "Evaluating subcommand" and "Mount table (Git Bash)"; architecture §6.2 (Round 32 bullet, CR-81 bullet, Round 39 bullets); the `00-index.md` counts and questions-log Round 39.
- Linked IDs read for consistency: C001-REQ-0727, 0728, 0729, 0749, 0773, 0774 with C001-AC-0728.1, 0729.1, 0773.1, 0774.1; C001-TS-07542, 07543, 07544; C001-US-0704, C001-US-0705; C001-NFR-009 with C001-DOD-024, and C001-DOD-007; C001-COMP-005, C001-COMP-016; C001-IF-011 §5 items 2 to 5 and the §4.2 example table, §4.4 "Matching text of an evaluating construct", §9 "Bash suggestions" item 1 and "Rules that cannot be written", §8 "`~` in Bash words" items 3 to 5.
- For the status of CR-92 to CR-96: C001-REQ-0732, C001-AC-0732.1, C001-TS-0743, C001-TS-07509, glossary "Subcommand", the CR-82 bullet of architecture §6.2, C001-IF-011 §11.

The set is in the frontmatter; the set of the D-012 to D-036 re-review is reproduced at the end of its section. Not in the set: 20-plan (TR-08 for C001-TS-07545 fixed there in parallel; the trace shows 1012 of 1012), `change.md`, and earlier findings other than CR-92 to CR-96, which keep their last recorded status.

**Checks run.**
1. **Lint and trace.** `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings. `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 459 AC, 16 NFR, 135 tasks, 1012 TS mapped). Index counts equal the trace: TS 1012, C001-CAP-07 with 143 TS (`00-index.md:64, 107`).
2. **Mount-line rule (`permission-rules.md:1231-1247`).** Applied to: `C:/Program Files/Git / ntfs binary,noacl,auto 1 1` (7 fields; rest `C:/Program Files/Git /`; only its last space is followed by `/`); `C:/Program Files/Git/usr/bin /bin …` (one split); a `/tmp` line under a user name with a space (`C:/Users/A B/AppData/Local/Temp /tmp …`, one split); drive lines `C: /c …` (one split; kept or skipped, the drive form keeps the mapping of C001-REQ-0525); the example `C:/a /b /c ntfs binary 0 0` (two splits). Each line has one reading. Fixed fields are removed before the split and escapes decoded after it (`:1245-1247`), so `\040` never adds a split. The ambiguous case leads to item 6 (`:1276-1277`), followed by the glossary (`glossary-delta.md:73`), architecture §6.2 (`architecture.md:913-917`) and the `~` bullet ("no query output (previous bullet, item 6)", `permission-rules.md:1346`). P-01's option lists decoding before the split (`questions-log.md:1097`); the spec decodes after it, which changes only lines whose escaped text holds ` /` (they get the intended mapping instead of "no table") and keeps an escaping build unambiguous, so it is not raised.
3. **C001-TS-07545 (`acceptance.md:1930-1934`).** Row 1: one split. Row 2: `C:/Program\040Files/Git /`, one split, decoded afterwards. Row 3: `C:/oxi-m /my dir`, one split; `/my dir/x` maps to `C:/oxi-m/x`. Rows 4–5: `C:/oxi-a /b /c` has two splits, so item 6 applies; each target without a drive cannot be resolved and asks with an empty list (§9 "Excluded Bash calls"). Rows 1–3 are denied at step 1 of C001-REQ-0715; in rows 4–5 the callback denies, per the fixture phrase (`acceptance.md:16-17`).
4. **`/cygdrive` and `/tmp`.** Item 1 excludes only `/c/dir`, `/c` and the UNC form (`permission-rules.md:1205-1206`), so `/cygdrive/c/oxi-deny/<U>-out` maps through the root entry to `<G>/cygdrive/c/oxi-deny/<U>-out`: C001-TS-07537 row 6 is denied; row 7 matches no deny rule, lies outside the working directories and asks. C001-REQ-0774 names only `/c/dir` as the drive form (`requirements.md:371-372`), no change. The C001-AC-0773.1 note takes `<T>` from `cygpath -m /tmp`, so the tests hold whichever directory `/tmp` is mounted on. The `/tmp` statements themselves: CR-97.
5. **A `case` counts 8 (§4.1, `permission-rules.md:127-138, 164-167`).** 8 × 8 = 64 parses; 9 × 8 = 72 and 8 + 1 subshell = 65 do not; rows 18–19 follow (`acceptance.md:916-917`). The D-040 note "9 levels per step, is unparseable from its 8th step on" holds (7 × 9 = 63, 8 × 9 = 72). Timing: D-040's "levels" are steps (old count of 2 per step); 12 steps 0.36 s, 16 steps 3.1 s, a factor of about 1.7 per step, so 8 steps take about 0.04 s (Q-casenesting-01: "about 0.05 s"). A quoted substitution cannot hide nested `case` from the bound: brush-parser 0.5.0 reads a substitution body with its tokenizer only (`tokenizer.rs` › `consume_nested_expansion`), and the body is parsed with the grammar only when §4.2 parses it again, after the check that starts at its level (`permission-rules.md:120-126`). Row 8 keeps "10000" levels, not a multiple of 9; every count above 64 gives the same outcome, not raised. Consistent with architecture "Exact levels for the boundary kinds" (`architecture.md:849-852`) and C001-REQ-0729 (`requirements.md:268`).
6. **§4.2 item 3, "may evaluate" (`permission-rules.md:246-256`).** Test and outcomes unchanged: the §4.2 example table (`:285`) and the `Bash(unset *)` rows of CAP-07 (`acceptance.md:714, 744`) still expect the callback, row 744 with the exact rule. Glossary "can evaluate" (`glossary-delta.md:50`), architecture "may evaluate" (`architecture.md:923-925`). The example `a=(x); unset 'a[$(id)]'` shows why the condition cannot be decided before the command runs.
7. **C001-TS-07518 rows 2–3 (`acceptance.md:836-837`).** `make` is in no row of the §5 table, and every §9 example suggests `Bash(make)` for it (`permission-rules.md:1536`); `ls` with no operand is read-only. Row 2: the construct text follows the §4.4 row `for ((i = 0; i < 3; i++))` (`:424`) and comes first in text order; balanced parentheses keep it under §9 "Rules that cannot be written". Row 3: a command substitution is no evaluating expansion, so only `make` gets a rule.
8. **§11, architecture and coverage.** §11 gives D-038 to C001-REQ-0774, D-039 to C001-REQ-0727, D-040 to C001-REQ-0729, each with C001-T-134 (`permission-rules.md:1861-1863`); D-041 is about a scenario and rightly left out. Architecture Round 39 bullets match §4.1, §4.2, §8 (`architecture.md:910-931`). C001-TS-07545 is in the C001-REQ-0774 row (alternate, boundary, error) and the C001-REQ-0749 row (boundary) (`acceptance.md:2900, 2911`).

**Limitations.** Git for Windows / MSYS2 behaviour rests on the critic's knowledge, not a run (where `usertemp` takes its directory; whether the mount table is shared between running processes, CR-97). brush-parser 0.5.0 parse times not measured; only its tokenizer source was read in the local cargo registry. No cargo, build or test was run.

### Summary
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 3 |

- The changes for D-038 to D-041 follow P-01's answers in Round 39; the mount-line rule and the `case` count are unambiguous and testable.
- Three minor findings, none for P-01: CR-97 (architect and test designer), CR-98 and CR-99 (test designer).
- CR-92 to CR-96 are verified.

### CR-97 — The `/tmp` fact of D-038 is stated as a rule of Git for Windows in four places, on the evidence of one local run
- **Severity:** minor
- **Refs:** C001-IF-011, C001-REQ-0774, C001-AC-0773.1, C001-COMP-016
- **Evidence:**
  - "Git for Windows mounts `/tmp` with the option `usertemp` on the Windows user's temporary directory, which the `TMP` and `TEMP` of the started shell's environment do not change (D-038); the mapping takes every mount as the table gives it." — `10-spec/50-interfaces/permission-rules.md:1249-1251`
  - "maps `/` to `C:/Program Files/Git` and `/tmp` to `C:/Users/u/AppData/Local/Temp`, also when the session's environment sets `TMP` and `TEMP` to another directory (item 3)" — `permission-rules.md:1259-1261`
  - "`/tmp` is mounted on the Windows user's temporary directory (`usertemp`), whatever the session environment's `TMP` and `TEMP`" — `10-spec/60-architecture/architecture.md:920-922`
  - "Git for Windows mounts `/tmp` on the Windows user's temporary directory (mount option `usertemp`), which the TMP and TEMP variables of the started shell do not change, so `<T>` is that directory" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1700-1702`
  - Source is one run: "(bash 5.2.26 msys, local win-gb run of C001-T-134 step 1c)" — `change.md:53` (D-038)
- **Why it matters:** the MSYS2 runtime may build its mount table once and share it among the running processes of the same user and installation (critic's knowledge of the Cygwin runtime, not verified by a run); a shell started while another Git Bash runs may keep that process's `/tmp`, while one started alone may take its own `TMP`. D-038 does not say whether another Git Bash was running. No rule depends on the fact, but item 4 states a checkable claim no scenario checks, and architecture §6.2 presents it as a guarantee.
- **Suggested fix (owner: architect for C001-IF-011 and architecture §6.2; test designer for the C001-AC-0773.1 note):** §8 item 3: "In the run of C001-T-134 step 1c (D-038), Git for Windows' `/tmp` mount (option `usertemp`) named the Windows user's temporary directory although the started shell's `TMP` and `TEMP` named another directory. The mapping does not depend on where `/tmp` is mounted: it takes every mount as the table gives it." §8 item 4: drop "also when the session's environment sets `TMP` and `TEMP` to another directory (item 3)", or add "as observed in D-038". Architecture §6.2 and the C001-AC-0773.1 note: "as observed in D-038"; keep "the test neither sets TMP or TEMP nor reads them to choose `<T>`".
- **Status:** fixed 2026-12-05 by the architect (C001-IF-011 §8 items 3 and 4, `permission-rules.md:1249-1261`; architecture §6.2 D-038 bullet, `architecture.md:920-923`) and the test designer (C001-AC-0773.1 note, `acceptance.md:1700-1704`); questions-log Round 39 intro qualified by the conductor; verified 2026-12-05 in the D-044 re-review: the four places state the `/tmp` mount as observed in D-038's single run, item 4 no longer says the mapping holds whatever `TMP` and `TEMP` name, and item 3 says the mapping does not depend on where `/tmp` is mounted

### CR-98 — C001-TS-07545 has no row for a skipped mount line, nor for the `HOME` that an ambiguous line removes with the table
- **Severity:** minor
- **Refs:** C001-TS-07545, C001-AC-0774.1, C001-REQ-0774, C001-IF-011
- **Evidence:**
  - "**Fixed fields.** A line with fewer than six space-separated fields is skipped." — `permission-rules.md:1237`
  - "A line that no such split fits is skipped." — `permission-rules.md:1242`
  - "or a mount line that more than one split fits (item 3, D-038): the session has neither table nor `HOME` for the rest of the session" — `permission-rules.md:1276-1277`
  - "Given the Git Bash path option names a wrapper that answers the session query with the HOME record "/c/oxi-h", then the mount lines <lines>" — `acceptance.md:1922`; every line of the five rows starts with a drive path and has seven fields, and no row's command holds a `~` (`acceptance.md:1930-1934`).
- **Why it matters:** A4: the skip branch is the error case of the new parser and no row covers it; a parser that keeps `none /oxi-n ntfs binary 0 0` maps `/oxi-n/x` to the relative text `none/x`, and one that treats it as ambiguous leaves every session that lists it without a table. Item 6 drops `HOME` with the table; a parser that kept the `HOME` record would map `~/x` to `C:/oxi-h/x` and suggest a rule, while the spec expects an empty list.
- **Suggested fix (owner: test designer):** two rows in C001-TS-07545: lines `"C:/Program Files/Git / ntfs binary,noacl,auto 1 1"` and `"none /oxi-n ntfs binary 0 0"`, deny "Edit(//C:/Program Files/Git/oxi-n/**)", `echo hi > /oxi-n/x` → denied; the lines of rows 4–5, no rule, `echo hi > ~/x` → asks with no suggestion.
- **Status:** fixed 2026-12-05 by the test designer (C001-TS-07545 rows 6 and 7 and note, `acceptance.md:1936-1951`; C001-REQ-0773 error cell; C001-TC-113 data in 60-test-plan.md); verified 2026-12-05 in the D-044 re-review: row 6 (`none /oxi-n`, no drive or UNC path left of its only split, so the line is skipped and `/oxi-n/x` maps through the root entry and is denied) and row 7 (the ambiguous output of rows 4 and 5; `~/x` asks with no suggestion) follow C001-IF-011 §8 items 3 and 6 (`permission-rules.md:1240-1244, 1274-1278`); the C001-REQ-0773 error cell and the coverage note count row 7 (`acceptance.md:2906, 2966-2969`)

### CR-99 — The new note of C001-TS-07518 says that no suggestion names the substituted command, while rows 2 and 3 expect `Bash(make)`
- **Severity:** minor
- **Refs:** C001-TS-07518, C001-AC-0728.1
- **Evidence:**
  - "The substituted command of every row is outside the read-only set of C001-IF-011 §5, which would approve it without a rule, so that no suggestion names it (§9 item 1)" — `acceptance.md:843-845`
  - Rows 2 and 3 expect "Bash(make)" — `acceptance.md:836-837`
- **Why it matters:** read in order, "so that no suggestion names it" applies to the substituted command, the opposite of what the rows expect; the sentence is the record of D-041.
- **Suggested fix (owner: test designer):** "The substituted command of every row is outside the read-only set of C001-IF-011 §5. A read-only command there, such as `id`, would be approved at step 5 without a rule, and no suggestion would name it (§9 item 1; defect D-041; Q-ts07518rows-01, Round 39). `ls` is read-only and gets no rule."
- **Status:** fixed 2026-12-05 by the test designer (C001-TS-07518 note replaced with the suggested wording, `acceptance.md:843-846`); verified 2026-12-05 in the D-044 re-review: the note reads as suggested and agrees with rows 2 and 3, which expect `Bash(make)` (`acceptance.md:836-837`)

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| stories | S1–S3, S5, S6 | n/a: no story changed |
| stories | S4 At least one requirement per story | pass: TR-01 at 74 of 74; C001-US-0704 and 0705 keep their requirements |
| requirements | R1 Singular outcome | pass: C001-REQ-0727, 0729 and 0774 unchanged, one SHALL each |
| requirements | R2 Testable | pass: rows 18–19 of C001-TS-07520 and C001-TS-07545 make the new rules observable |
| requirements | R3 Unambiguous | pass: one reading of the mount-line rule and of the `case` count (checks 2, 5); glossary updated |
| requirements | R4 Correct EARS pattern | pass: unchanged |
| requirements | R5 Implementation-free | pass: the requirements point to C001-IF-011 |
| requirements | R6 Complete | pass: skip, ambiguity and unavailable output each lead to a named outcome (§8 items 3, 6) |
| requirements | R7 Consistent | pass: §4.1, §4.2, §8, §11, architecture §6.2 and glossary agree (checks 2–8) |
| requirements | R8 Feasible | pass: a count before the parse; 8 nested `case` about 0.04 s in debug (check 5) |
| requirements | R9 Necessary | pass: each change answers a defect of C001-T-134 |
| requirements | R10 Units and limits | pass: 64 levels, 8 per `case`, six fields, four fixed fields |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority | pass: unchanged |
| NFRs | N1–N4 | pass: C001-NFR-009 unchanged; TR-04 at 16 of 16 |
| NFRs | N5 Covered by a DoD item | pass: C001-DOD-024 |
| acceptance | A1 | pass: TR-02 and TR-03 at 459 of 459; C001-TS-07545 under C001-AC-0774.1 |
| acceptance | A2 Observable and concrete | CR-99 (the rows themselves pass) |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases | CR-98 |
| acceptance | A5 `n/a` justified | pass: no new `n/a` cell |
| domain, interfaces, architecture | D1 | pass: no entity changed; glossary terms updated |
| domain, interfaces, architecture | D2 | n/a: no lifecycle changed |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-97 (the parse rule and its error outcomes pass, check 2) |
| domain, interfaces, architecture | D4 | pass: C001-COMP-016 and C001-COMP-005 unchanged |
| domain, interfaces, architecture | D5 Decisions with alternatives | pass: Round 39 options and rejections in the log and architecture §6.2 |
| DoD and index | O1–O3, X1 | pass: TR-05 at 100 %; only counts and their date line changed in the index |
| plan | P1–P7 | n/a: 10-spec review |

### Why no further findings
- **Stories and NFRs.** No story changed. C001-NFR-009 is unchanged; the bound still prevents the stack overflow. The time concern of D-040 is handled by the count, tested by rows 18–19; no NFR states a time for the permission check.
- **Requirements.** C001-REQ-0727, 0729 and 0774 are unchanged; they point to §4.1, §4.2 and §8 without restating the changed details (checks 4–6).
- **Acceptance.** Every new or changed row was worked out against C001-IF-011 (checks 3, 4, 5, 7); row 8 of C001-TS-07520 still holds. Gaps: CR-98, CR-99.
- **Domain, interfaces, architecture.** The parse rule has one reading, the `case` count is exact, the D-039 wording leaves outcomes unchanged; §11, architecture and glossary agree. Not raised: "each … is replaced by the character it stands for" could decode `\134040` twice if done one escape at a time starting with `\134`; Git for Windows writes no escapes and a Windows path written with `/` holds no backslash. CR-97 is the one statement beyond its evidence.
- **DoD and index.** Counts equal the trace; C001-DOD-007 still covers C001-REQ-0701 to 0774.

### G2 readiness (this revision)
**Ready for the re-approval as far as 10-spec goes.** No blocker and no major is open among CR-76 to CR-99. This supersedes "Fix verification of CR-76 to CR-91 — G2 readiness".

- **Before the re-approval (recommended):** CR-97 to CR-99, small edits, none needs P-01.
- **Defects:** D-038 to D-041 stay open in `change.md` until `sdd defect close` records their fixes in C001-T-134.
- Earlier findings keep their last recorded status.

**Reviewed set of the D-038 to D-041 re-review (2026-12-05).** The frontmatter now holds the set of the D-044 re-review, so this set is reproduced here: [C001-IF-011, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0749, C001-REQ-0773, C001-REQ-0774, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0773.1, C001-AC-0774.1, C001-TS-07518, C001-TS-07520, C001-TS-07537, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545, C001-US-0704, C001-US-0705, C001-NFR-009, C001-DOD-007, C001-DOD-024, C001-COMP-005, C001-COMP-016, C001-REQ-0732, C001-AC-0732.1, C001-TS-0743, C001-TS-07509]

## Revision re-review — D-012, D-013, D-019 to D-036 (2026-12-04)

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-04 (Gate log: "D-012, D-013: Bash suggestions must approve calls that ask only because of a redirect/tee target or an assignment-prefixed subcommand (C001-REQ-0749)"). P-01's answers in Rounds 30 to 35 widened it to D-019 to D-036. The basis is `git diff 411265b -- 10-spec` (11 files, 3003 lines added, 200 removed). The set is in the frontmatter; the set of the D-016 to D-018 review is reproduced at the end of this section. It comprises:
- the changes:
  - C001-IF-011 §2 to §9 and the new §11;
  - C001-IF-001 §8 (the doc comment of `PermissionRequest::suggestions`);
  - C001-REQ-0726 to 0730, 0732 to 0738, 0742 and 0749, the new C001-REQ-0773, and their parity rows;
  - C001-US-0705;
  - the titles of C001-AC-0726.1, 0727.1, 0728.1, 0729.1, 0730.1, 0733.1, 0734.1, 0735.1, 0736.1, 0738.1, 0742.1 and 0749.1, and the new C001-AC-0773.1;
  - C001-TS-07508 to C001-TS-07542, C001-TS-0743, C001-TS-0756 and the coverage table;
  - C001-DOD-007, `40-domain/glossary-delta.md` (seven terms) and the `00-index.md` counts;
  - architecture §1, §2 (C001-COMP-004, 005, 012, 016), §6.1 and §6.2;
  - questions-log Rounds 29 to 35;
- the linked IDs, read for consistency:
  - C001-REQ-0525, 0703, 0706, 0715, 0717, 0723, 0731, 0740, 0741, 0768 and 0772;
  - C001-AC-0706.1 with C001-TS-0711 and 0712; C001-AC-0732.1;
  - the unchanged scenarios of the changed criteria: C001-TS-0726, 0735 to 0742, 0744 to 0747, 07505 and 07507;
  - C001-US-0704 and 0706; C001-NFR-009 with C001-DOD-024;
  - C001-IF-012 §9, state machine §3 and the C001-IF-011 row of `50-interfaces/README.md`.

Not in the set:
- 20-plan. The plan update follows; its leftovers are listed in check 6.
- `change.md`, which the CLI writes.
- Every earlier finding, which keeps its last recorded status. CR-46, CR-47 and CR-52 concern the same text and were not re-verified.

Known, not findings (brief):
- TR-08 for C001-TS-07508 to 07542 and TR-06 for C001-REQ-0773.
- The C001-REQ-0740 defect reference of D-026.

P-01's answers in Rounds 29 to 35 are taken as final; only their consequences are reviewed.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 36 errors, 0 warnings. 35 are TR-08 (C001-TS-07508 to 07542 are mapped to no test case) and 1 is TR-06 (C001-REQ-0773 is implemented by no task); all are known.
- `sdd trace 001`:
  - TR-01 to TR-05, TR-07 and TR-11 at 100 % (74 US, 458 REQ, 458 AC with scenarios, 16 NFR, 133 tasks);
  - TR-06 at 457 of 458; TR-08 at 974 of 1009; "open items: 4";
  - the index counts equal the trace: 458 REQ, 458 AC and 1009 TS; C001-CAP-07 with 73 REQ and 140 TS (`10-spec/00-index.md:64, 104-107`).
- `git diff 411265b` of `10-spec/`, and `git show 411265b:` of `permission-rules.md` for the approved text.
- The 37 new or changed scenarios, each checked against C001-IF-011 and the step order of C001-REQ-0715.
- No source code read, no shell or git command run.

**Limitations.**
- Shell and git behaviour rests on the critic's knowledge, not on a run:
  - bash and zsh `>&WORD` (CR-76);
  - git's discovery, which moves on past a `.git` directory that it rejects (`setup.c`, CR-84);
  - `git status` in a bare repository (CR-85);
  - Windows name normalisation, checked against Microsoft's documented path normalisation (one trailing period per segment; trailing periods and spaces of the last segment).
- How brush-parser 0.5.0 represents `>&WORD` was not checked.
- The Mermaid diagrams were read, not rendered.

### Summary (this revision)
| blocker | major | minor | info |
|---|---|---|---|
| 1 | 4 | 11 | 0 |

- **Blocker:**
  - CR-76: `>&WORD` is a write of standard output and standard error that §4.6 does not list, and "duplications are not file accesses" reads as covering it. A protected path can be written with no prompt in every mode (architect; test designer).
- **Major:**
  - CR-77: in `bypassPermissions`, C001-REQ-0706 approves a call that C001-REQ-0736, C001-REQ-0729 and §9 ("at step 2") send to the ask outcome. State machine §3 has no row for it, and no scenario covers it (spec writer, architect, test designer).
  - CR-78: C001-REQ-0773 bundles relative paths (D-026, read-path task), `~` (D-022) and the Git Bash mount table (D-021, path-resolution task). Its criterion tests only the last two (spec writer, test designer).
  - CR-79: the "one subscript test" applies to every command. Wildcard and bare `Bash` allow rules stop approving common awk, sed, jq, perl and `git commit` calls; the documented cost ("asks once") understates this. P-01 should decide the scope (architect; Q-subscripttest-01).
  - CR-80: the nesting bound is counted per parsed text. The stack depth it limits is 64 times the substitution nesting, which neither the bound nor its tests cover (architect, test designer).
- **Minor:**
  - CR-81: C001-TS-07520 rows 10, 12 and 14 need an exact count at 64 levels, while §4.1 allows the engine to count more (test designer, architect).
  - CR-82: a simple command of redirections only has an empty matching text for allow rules, so the suggested rule is `Bash()`, which §2 rejects (architect).
  - CR-83: deny and ask rules that name a redirection matched under the approved §4.4 and now match nothing, with no warning (architect).
  - CR-84: the repository walk stops at any `.git` entry; git moves on to the bare test when `.git` is a directory that it rejects (architect).
  - CR-85: C001-TS-07533's bare repository has no work tree, so `git status` never runs `core.fsmonitor`; row 8 of C001-TS-07532 needs an HTTP git remote behind the proxy (test designer).
  - CR-86: the partial-clone residual of §6.1 contradicts the absolute statement of C001-REQ-0735 and was accepted without P-01 (architect).
  - CR-87: no component realizes C001-REQ-0773, and the C001-IF-011 register row lacks it and C001-COMP-016 (architect).
  - CR-88: C001-DOD-007 names neither the new OS tags nor Git Bash (spec writer).
  - CR-89: C001-REQ-0732 ignores safe-list assignments that §4.3 keeps (spec writer).
  - CR-90: §11 says every task assignment comes from P-01 and omits two shared code points that order C001-T-133 against the path-resolution task (architect).
  - CR-91: two leftover passages: §5 item 1 refers to an "earlier rule" that no approved text holds, and the `suggestions` doc comment is incomplete (architect).
- **For P-01:** Q-dupredirect-01 (blocking) and Q-subscripttest-01 (material, not blocking).

### Brief-specific checks
1. **Requirements, C001-IF-011 and the scenarios.** Each expected outcome and rule list of the 37 scenarios follows from C001-IF-011 and the step order of C001-REQ-0715, with the exceptions of CR-77, CR-81 and CR-85. Cases checked one by one:
   - C001-TS-07515: the rule `Bash((( n > 1 )))` parses to the specifier `(( n > 1 ))` under §2; row 6 holds by the white-space rule of §4.4.
   - C001-TS-07518 row 2: the arithmetic `for` header comes before the `id` of its initializer (order of the command text).
   - C001-TS-07519 row 7: `FOO=*` does not match the empty text, and `FOO=bar` keeps its assignment.
   - C001-TS-07522: row 13 (the unquoted text does not start with `rm`) and row 14 (`-S` ends the stripping).
   - C001-TS-07530 row 3: the two target rules come in the order of the possible directories.
   - C001-TS-07532 row 5: the same-command write of `HEAD` is item 6 of the repository check.
   - C001-TS-07536: the names normalise as Windows normalises them.
   - C001-TS-07540: the Windows rows (`/dev`, `/proc`, a failed query, the drive form kept).
   - C001-TS-07511 Windows rows: they use the drive form, so they do not depend on D-021.
2. **EARS and singularity.**
   - C001-REQ-0728 has one SHALL and one outcome: the rule applies to the whole command. Its trigger "WHEN a deny or ask rule is a bare … rule" is a condition rather than an event, but it reads unambiguously.
   - C001-REQ-0734 has one outcome, exclusion from the set. Its list is long but each item names a testable property; its relation to C001-REQ-0732 is CR-89.
   - C001-REQ-0736 has one outcome, the strictest decision; its precedence over the mode is CR-77.
   - C001-REQ-0773 bundles three mechanisms that can fail independently: CR-78, by the calibration of CR-31 and CR-38.
   - C001-REQ-0749 is long but still has one outcome. Its exclusion "can be written under the rule grammar" is wider than §9's list (CR-82).
3. **Testability.**
   - **Real Git Bash:**
     - C001-TS-07537 to 07542 run in the Windows job with the pinned Git for Windows.
     - `<T>` and `<G>` come from `cygpath -m` in the session's environment, and a temporary directory with an 8.3 name is handled by the `cygpath -m -l` rule (`acceptance.md:1605-1610`).
     - The wrappers of C001-TS-07540 and 07542 go through the existing Git Bash path option (C001-REQ-0521); each must be a Windows executable that C001-REQ-0522 does not exclude.
   - **Notes for the test plan, not findings:**
     - The fixed names `oxi-d021` and `oxi-in.txt` lie in the runner's real temporary directory and are shared by C001-TS-07537, 07540, 07541 and 07542, so those tests need serialising or unique names.
     - C001-TS-07538 Windows row 3 relies on the `\\localhost\C$` share. If that share cannot be reached, the row still asks, but because the path lies outside the working directories, not because of the UNC rule.
   - **2 MiB stack:** a test can run the analysis on a thread with a 2 MiB stack, and the single-text kinds are covered. Their combination is not (CR-80), and the 64-level rows rely on an exact count (CR-81).
   - **C001-TS-07533:** CR-85.
4. **No change widens an approval**, apart from the deliberate exact rules of D-013 and D-027:
   - **D-019, redirections out of the matching text:**
     - On the allow side, `Bash(make)` now also approves `make 2>/dev/null` and `make >/dev/null 2>&1`. This is harmless: neither is a file access, and every file target is still checked.
     - On the deny and ask side, a rule whose specifier names a redirection loses its effect (CR-83).
   - **Read-only commands with a redirection:** the approved §5 listed "a redirection to a file (checked by §4.6 instead)" among the general exclusions (`411265b:…/permission-rules.md:138-139`). In effect nothing widens: the approved C001-TS-0747 row 1 (mode `acceptEdits`, `echo hi > out.txt`, runs silently, `acceptance.md:1393`) already needed this reading, and the target is still checked.
   - **`~` under the shell's `HOME`, and the mount table:** both change which file is checked to the file the shell opens. C001-TS-07538 row 3 approves a read inside the working directories.
   - Everything else is stricter: D-020, D-023 to D-036 and the dropped updates of Q-parenpath-02.
5. **§11 against the rationales: no contradiction.** Every "Code change in …" clause of C001-REQ-0726 to 0738, 0742, 0749 and 0773, and every code note of C001-IF-011, names the task of its §11 row:
   - C001-T-133: D-012, D-013, D-020 and the parenthesis drop;
   - the path-resolution task: D-019, D-021 to D-025, D-027, D-028, D-030 to D-032 and D-036;
   - the read-path task: D-026, D-029, D-033 to D-035.

   Who assigned the tasks, and the code the tasks share, is CR-90.
6. **Leftovers.**
   - In 10-spec, no text says "until D-012 is fixed", no interim exclusion remains, and no path-resolution item names C001-T-133 as its task. The quoted answers "fix in T-133" (`permission-rules.md:755, 1128`; `architecture.md:557, 580, 623`) are each followed by the split of Q-t133split-01.
   - For the plan update:
     - `20-plan/50-tasks/T-133-bash-suggestions-redirects-assignments.md:32` ("excludes these calls from C001-REQ-0749 "until D-012 is fixed"");
     - `20-plan/10-strategy.md:209` ("exclusion until D-012 is fixed").
   - The `change.md` summaries of D-019, D-021 and D-022 still say "fix in C001-T-133" (`change.md:34, 36, 37`). That file is written by the CLI, so the closing resolutions should name the task that actually fixes each defect.
   - Leftovers of another kind: CR-91.
7. **The seven choices that the architect took (Round 35 entry, `architecture.md:784-820`).**

   | Choice | Verdict |
   |---|---|
   | A `HEAD` entry marks a repository folder | The architect's to take: stricter, costs prompts only. The walk's stop at `.git` is CR-84 |
   | A write of `HEAD` in the same command | The architect's: stricter; complete for commands that run with no allow rule (item 6) |
   | The git directory must be protected | The architect's: stricter; costs prompts for `--separate-git-dir` clones |
   | Partial clone by text | Leaves a residual that contradicts C001-REQ-0735: close it, or P-01 accepts it (CR-86) |
   | `GIT_DIR` in the session environment | The architect's: stricter (item 1 also names `GIT_COMMON_DIR`) |
   | One subscript test | P-01 should decide: it reaches beyond "names with a subscript" at a material cost (CR-79, Q-subscripttest-01) |
   | Two texts for deny and ask rules | Follows from Q-denyrewrite-01; the architect's |

   The other choices of §6.2 taken in this revision (the D-012 and D-013 batch, D-022, D-023, D-026 and D-027) need no P-01 decision. §6.2 logs the D-023 rule "Constructs take the read-only set from the whole command" and its later replacement in order; that is acceptable for a log.

### CR-76 — `>&WORD` writes standard output and standard error to the file WORD, but C001-IF-011 §4.6 does not list it as a write and calls duplications no file access: `echo hi >&.git/hooks/pre-commit` can run with no prompt in every mode
- **Severity:** blocker
- **Refs:** C001-REQ-0736, C001-REQ-0741, C001-AC-0736.1, C001-IF-011
- **Evidence:**
  - "Each file operand of `<` (read), `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>` (write), `<>` (read and write), and each operand of `tee` (write) is checked as a Read call (read) or an Edit call (write)" — `10-spec/50-interfaces/permission-rules.md:469-470`
  - "`/dev/null`, `/dev/stdout`, `/dev/stderr` and file-descriptor duplications (`2>&1`) are not file accesses." — `:473-474`. The suggestion rule repeats the same list: "rule for a write (`>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>`, a `tee` operand)" — `:1337`
  - "- **Answer:** Keep going in this revision" — `10-spec/questions-log.md:978`
- **Why it matters:**
  - In bash and zsh, `>&WORD` written without a descriptor number, where WORD is neither digits nor `-`, means the same as `&>WORD`: standard output and standard error go to the file WORD (bash manual, "Duplicating File Descriptors").
  - §4.6 lists no such operator, and its duplication sentence reads as covering it. An engine that follows the text then checks no target in `echo hi >&.git/hooks/pre-commit`:
    - `echo hi` is read-only, so the command is approved with no prompt in modes `default`, `acceptEdits` and `dontAsk`, and the next commit runs the hook;
    - `cat a.txt >&secrets/k.txt` escapes the deny rule `Edit(/secrets/**)` the same way.
  - C001-REQ-0736 covers the case ("writes to a file through a redirection", `requirements.md:332`); the interface, the suggestion rule and the scenarios do not.
  - It is the same class as D-028, which P-01 took into this revision, and Q-revisionbound-01 keeps every gap found in it.
- **Suggested fix (owner: architect; test designer):**
  - In §4.6 and in item 2 of §9 "Bash suggestions", add `>&WORD` (no number before `>&`; WORD not all digits and not `-`) as a write of standard output and standard error, checked and suggested like `&>`.
  - State that a duplication is `[N]>&DIGITS`, `[N]<&DIGITS` or `-` (close), and that a WORD that is not literal cannot be resolved.
  - Add a code note and a §11 row for the path-resolution task, test first. How brush-parser 0.5.0 represents the form decides whether the code needs a fix.
  - Add scenario rows:
    - C001-TS-07534: in mode `acceptEdits`, `echo hi >&.git/hooks/pre-commit` asks with no suggestion, with the decision reason protected path;
    - C001-TS-07511: `make >&/tmp/x` gets `Bash(make)`, `Edit(//tmp/x)`;
    - C001-TS-0747: `echo hi >&2` runs silently.
  - Log the defect (Q-dupredirect-01).
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-77 — In `bypassPermissions`, C001-REQ-0706 approves a Bash call whose target cannot be determined or that nests past the bound, while C001-REQ-0736, C001-REQ-0729 and C001-IF-011 §9 send it to the ask outcome before the mode
- **Severity:** major
- **Refs:** C001-REQ-0706, C001-REQ-0736, C001-REQ-0729, C001-AC-0706.1, C001-TS-07535
- **Evidence:**
  - "WHILE the permission mode is `bypassPermissions`, WHEN no deny or ask rule matches a tool call, THE permission engine SHALL approve the call." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:71`
  - "… and the ask outcome for each such target whose file cannot be determined before the command runs (C001-IF-011 §4.6)." — `requirements.md:332`. Also: "(the target reaches the ask outcome at step 2 / whatever the rules)" — `10-spec/50-interfaces/permission-rules.md:1494-1495`
  - "Every permission mode treats such a target as it treats any other target that §4.6 cannot resolve." — `permission-rules.md:1110-1111`. Also: "| DenyRules | evaluate | Bash command unparseable | AskOutcome |" — `10-spec/40-domain/state-machines.md:157`
- **Why it matters:**
  - In mode `bypassPermissions`, consider `make > $OUT`, `echo hi > ~u/x`, a target at or below `/dev/tcp/`, a `>!` target, a Windows `/tmp/x` with no mount table, or a command nested 65 levels deep:
    - C001-REQ-0706 approves each, because no deny or ask rule matches;
    - C001-REQ-0736, C001-REQ-0729 and §9 send each to the callback, or deny it when no callback is registered (C001-REQ-0703).
  - The revision makes the step explicit ("at step 2") and adds the categories of D-021, D-022, D-026, D-031 and D-032. §8 item 6 is circular, and state machine §3 has a row only for an unparseable command.
  - No scenario combines bypass with such a call: C001-TS-0711, 0712 and C001-TS-07519 rows 4 and 5 have none, and C001-TS-07520 runs in mode `default` only.
  - The approved unparseable row (asks before the mode) shows the intended reading, so this is a wording fix, not an open decision.
- **Suggested fix (owner: spec writer for C001-REQ-0706; architect for state machine §3 and §8 item 6; test designer for the rows):**
  - In C001-REQ-0706, add "… and neither C001-REQ-0729 nor C001-REQ-0736 sends the call to the ask outcome".
  - In state machine §3, add an AskRules row for a target whose file cannot be determined.
  - Replace the last sentence of §8 item 6 with that step.
  - Add bypass rows: `echo x > /dev/tcp/example.com/80` asks (C001-TS-07535), and 65 nested subshells ask with no suggestion (C001-TS-07520).
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status"), by P-01's answer to Q-bypassunresolved-01 ("Bypass approves them, as built"), which narrows C001-REQ-0729 and C001-REQ-0736 instead of C001-REQ-0706

### CR-78 — C001-REQ-0773 bundles three mechanisms that can fail independently and are built by two tasks, and its acceptance criterion tests only two of them
- **Severity:** major
- **Refs:** C001-REQ-0773, C001-AC-0773.1, C001-REQ-0734, C001-REQ-0736, C001-AC-0734.1
- **Evidence:**
  - "SHALL check each file that the shell can open for that word, in which a relative path is taken against each directory the shell can be in …, a leading unquoted `~` … stands for the shell session's `HOME`, and, on Windows, an absolute Git Bash path without a drive stands for the Windows path that the session's Git Bash mount table gives for it." — `requirements.md:361`
  - "the code change is in the read-path task (C001-IF-011 §11)" and "The code change for D-021 and D-022 is in the path-resolution task split from C001-T-133" — `requirements.md:362`
  - "| C001-REQ-0773 | TS-07537, TS-07538 | TS-07538, TS-07539, TS-07541 | TS-07537, TS-07540 | …" — `acceptance.md:2709`. Also: "D-026 (§11: C001-REQ-0740) under C001-AC-0734.1, whose path operands" — `acceptance.md:2762`
- **Why it matters:**
  - **R1.** The possible directories (D-026), the session's `HOME` (D-022) and the mount table (D-021) can each be right while another is wrong, and two different tasks build them.
  - **Coverage.** C001-AC-0773.1 holds only `~` and Git Bash scenarios. The relative-path clause:
    - repeats C001-REQ-0734 ("against at least one directory the shell can be in") and C001-REQ-0736 ("a relative target being taken against each directory");
    - is tested only under C001-AC-0734.1, including the redirection-target rows (C001-TS-07528 rows 16 and 17, C001-TS-07529 row 5, C001-TS-07530 row 3), which belong to C001-REQ-0736.
  - **Plan.** A task that lists C001-REQ-0773 and C001-AC-0773.1 cannot verify that clause.
- **Suggested fix (owner: spec writer; test designer):**
  - Drop the relative-path clause from C001-REQ-0773; C001-REQ-0734 and 0736 already state it.
  - Split the rest into C001-REQ-0773 (`~` is the shell's `HOME`, D-022) and a new requirement for Git Bash paths without a drive (D-021), each with its own criterion.
  - Also map C001-TS-07528 rows 16 and 17, C001-TS-07529 row 5 and C001-TS-07530 row 3 in the C001-REQ-0736 row of the coverage table.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status"); follow-ups CR-92 and CR-96

### CR-79 — The test for a value with `[` then `$` applies to every command, beyond P-01's "names with a subscript": wildcard and bare `Bash` allow rules stop approving common awk, sed, jq and `git commit` calls
- **Severity:** major
- **Refs:** C001-REQ-0727, C001-REQ-0726, C001-TS-07515, C001-TS-07516, C001-IF-011
- **Evidence:**
  - "3. one of its words has a value that holds a `[` followed later by a `$` or a backquote, the / test of item 4 of "Evaluating constructs" above: a variable name with a subscript, which a / builtin that takes a name (`read`, `unset`, `declare`, `export`, `local`) or an arithmetic" — `permission-rules.md:197-199`
  - "Cost: under `Bash(sed *)`, / `sed -n '/[a-z]$/p' notes.txt` asks once with its exact rule" — `10-spec/60-architecture/architecture.md:813-814`
  - P-01's option: "item-2 forms, `let`, names with a subscript and commands holding an evaluating expansion match only an exact allow rule." — `questions-log.md:1001`
- **Why it matters:**
  - The test applies to any word of any command. These calls all become evaluating subcommands:
    - `awk '{ n[$1]++ }' f`;
    - `sed 's/[ ]*$//' f`;
    - `jq --arg v 1 '.[] | select(.k == $v)' d.json`;
    - `perl -ne 'print if /[a-z]$/' f`;
    - `git commit -m "fix [ci] $x"`.
  - As a result, `Bash(awk *)`, `Bash(jq *)`, `Bash(git commit *)` and a bare `Bash` allow rule no longer approve them (`permission-rules.md:55-57`):
    - in unattended runs with no callback they are denied (C001-REQ-0703);
    - in the CLI app, "allow always" saves only the exact text, so each new command of that kind asks again. The cost is not "once".
  - External programs evaluate no shell subscript. Only builtins that take a variable name do, and the other evaluating forms (`let`, `printf -v`, `test -v`, arithmetic) are already caught by items 1, 2 and 4.
  - Limiting item 3 to subcommands whose command name, after §4.3, is such a builtin loses none of the architect's examples, `declare -i 'x=1+a[$(id)]'` included. The builtins are `read`, `unset`, `declare`, `typeset`, `local`, `export`, `readonly`, `mapfile`, `readarray`, `getopts`, `wait`, and zsh's `vared` and `print -v`.
  - "Names with a subscript" reads as that narrower scope. The wider test is the architect's own choice ("One subscript test", `architecture.md:811`) and has a material effect on C001-REQ-0727 and on the parity row of C001-REQ-0726 and 0727.
- **Suggested fix (owner: architect; test designer):**
  - Ask P-01 (Q-subscripttest-01).
  - With the recommended option:
    - restrict item 3 to those builtins, and keep the `for` list test of construct item 4;
    - in C001-TS-07515, turn row 13 (`sed`) into a boundary row that runs silently;
    - in C001-TS-07516, replace row 7 (`sed`) with an `unset` or `declare` row;
    - correct the cost sentence in architecture §6.2.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-80 — The nesting bound is counted per parsed text, so the depth it limits is 64 times the substitution nesting, which neither the bound nor its tests cover
- **Severity:** major
- **Refs:** C001-REQ-0729, C001-NFR-009, C001-AC-0729.1, C001-TS-07520
- **Evidence:**
  - "The analysis never overflows the stack of the / thread that runs it, whatever the command text" — `permission-rules.md:95-96`
  - "levels deep, counted in each text that the analysis parses (the command text and each / substitution body that §4.2 parses again), is unparseable, without being parsed." — `:99-100`
  - "`permission/bash/adapter.rs` bounds only the nesting of substitutions (`MAX_DEPTH`); brush-parser / 0.5.0 bounds its tokenizer's nesting of expansions (32)" — `:108-109`
- **Why it matters:**
  - The count restarts in each text. A command whose k nested substitutions each hold 64 levels therefore passes the bound with 64 × k levels in all.
  - The walker parses a substitution body while the enclosing text is still being walked, so the enclosing frames stay on the stack. The depth reached is up to 64 × `MAX_DEPTH` (value not stated) or 64 × 32. D-024 adds more such texts: parameter-expansion operands and arithmetic expressions (`:257-258`).
  - The test-first list (`:110-113`) and C001-TS-07520 put all levels in one text; even the kind `$( ( … ) )` nests within one body.
  - The promise of `:95-96` is therefore not shown, and its failure aborts the host process, which no panic handler catches. The fallback "lowers the bound (not below 16)" is sized on single-text tests.
- **Suggested fix (owner: architect; test designer):**
  - Count cumulatively: a substitution body, and each text that D-024 parses again, starts at the level of the construct that holds it, so the bound of 64 covers the whole analysis.
  - Otherwise, state `MAX_DEPTH`, bound the product, and add a C001-TS-07520 row with 64 levels inside each of `MAX_DEPTH` nested substitutions, on a 2 MiB stack in a debug build.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-81 — C001-TS-07520 rows 10, 12 and 14 need an exact count at 64 levels, while C001-IF-011 §4.1 allows the engine to count more
- **Severity:** minor
- **Refs:** C001-TS-07520, C001-AC-0729.1, C001-REQ-0729
- **Evidence:**
  - "The engine may / count more levels than the shell sees, never fewer: an over-count only makes a command / unparseable." — `permission-rules.md:101-103`
  - "counts `(`, `{`, `[[` and the opening keywords as levels" — `:115`
  - "| "if true; then …; fi" | 64 | echo hi | none | the call runs silently |" — `acceptance.md:872` (also `:868`, `:870`)
- **Why it matters:** an engine that follows §4.1 may count `then` or `do` as opening keywords too. It then counts more than 64 levels for these rows, and they ask instead of running silently, so their expected outcome does not follow from the interface.
- **Suggested fix (owner: architect for the interface, test designer for the rows):** state in §4.1 that a subshell, a group and an `if … fi` each count exactly one level, with over-counting still allowed for the other kinds; or let rows 10, 12 and 14 accept either outcome. The first option keeps the boundary meaningful.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-82 — After D-019, a simple command of redirections only has an empty matching text for allow rules, and its suggested rule `Bash()` is one that §2 rejects, outside the cases of "Rules that cannot be written"
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0727, C001-IF-011
- **Evidence:**
  - "is made of the words / that §4.3 leaves for that purpose, from the first of them to the subcommand's last word" — `permission-rules.md:319-320`
  - "`Tool()` (empty specifier), an unbalanced `(`, text after the closing `)`, or a tool name that / does not match is a parse error" — `:43-44`
  - "because a path / or a Bash matching text that the rule would name holds a `(` or `)` that does not balance." — `:1297-1298`
- **Why it matters:**
  - `> out.txt`, `< in.txt >> log` and a here-document with no command are simple commands, and therefore subcommands (§4.2). They have no words, so their matching text for allow rules is empty; "Empty matching text" (`:373-376`) covers only the deny and ask side.
  - Such a subcommand is not read-only, because it has no command name. Item 1 of §9 then gives `Bash()`, which §2 rejects.
  - The general wording of C001-REQ-0749 ("can be written under the rule grammar") excludes the call, but §9 and the C001-T-133 code note describe parentheses only, and nothing says whether `Bash(*)` or a bare `Bash` allow rule approves it.
  - Under the approved §4.4, the text was the source text `> out.txt`.
- **Suggested fix (owner: architect):**
  - In §4.4 "Empty matching text", state what such a subcommand is for allow rules and the read-only set. Recommended: no subcommand at all, so that §4.6 alone decides by its targets.
  - Widen "Rules that cannot be written" to any rule whose text does not parse back to the same rule.
  - Add a row to C001-TS-0747 or C001-TS-07512.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status"); follow-ups CR-94 and CR-95

### CR-83 — Deny and ask rules that name a redirection matched under the approved §4.4 and now match nothing, without a warning
- **Severity:** minor
- **Refs:** C001-REQ-0728, C001-REQ-0723, C001-IF-011
- **Evidence:**
  - Approved: "The subcommand's source text after §4.3, with leading and trailing white space removed and every / run of unquoted white space reduced to one space; quotes and escapes are kept as written." — `411265b:10-spec/50-interfaces/permission-rules.md:110-111`
  - Now: "§4.6 checks their targets instead. A deny or ask rule therefore matches a / subcommand whatever redirections it carries." — `permission-rules.md:334-335`
- **Why it matters:**
  - Rules such as the deny rule `Bash(curl * > *)` or the ask rule `Bash(*2>&1*)` matched before. Now text 1 holds no redirection, and text 2 matches only a quoted `">"`. The calls they stopped are approved by the mode or an allow rule.
  - That widens approvals outside the D-013 and D-027 exceptions.
  - No warning tells the user: C001-REQ-0723 names only Write, Glob and Grep path rules and `param:value` allow rules.
- **Suggested fix (owner: architect; spec writer for the parity row):**
  - Warn with `permissions.rule_never_matches` for a Bash deny or ask specifier that holds an unquoted redirection operator. Otherwise, state the change in §4.4 and in the parity row of C001-REQ-0728, with the advice to write Edit and Read rules for targets.
  - Add a row to C001-TS-0732.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-84 — The repository walk stops at any `.git` entry, while git goes on to test the directory itself as a bare repository when `.git` is a directory that it rejects
- **Severity:** minor
- **Refs:** C001-REQ-0734, C001-REQ-0735, C001-TS-07532, C001-IF-011
- **Evidence:**
  - "when the directory is named `.git`, or holds an entry named `.git` (a directory, a file or a / link), the repository is found through a `.git` entry: the walk ends and items 4 and 5 apply;" — `permission-rules.md:645-646`
  - "This is git's own order, `.git` before the directory itself." — `:651`
  - "so a folder that git would not take costs a prompt, never an approval." — `:655-656`
- **Why it matters:**
  - Git uses `DIR/.git` only when it is a valid git directory or a `gitdir:` file. When `.git` is a directory that git rejects (for example empty, or without `HEAD`), git goes on to test `DIR` itself as a bare repository (`setup.c`, `setup_git_directory_gently_1`).
  - With an empty `x/.git/` present, a model in mode `acceptEdits` can write `x/HEAD`, `x/objects/…`, `x/refs/…` and `x/config`, none of them protected. `git -C x status` is then approved: the walk ends at `x/.git`, whose path holds a `.git` component, while git reads `x/config`.
  - The attack needs a `.git` directory that already exists and that git rejects; the model cannot create one without a prompt (§6). Hence minor, but the claims "git's own order" and "never an approval" do not hold for this case.
- **Suggested fix (owner: architect; test designer):**
  - In item 3, end the walk at a `.git` directory only when it holds a `HEAD` entry. Otherwise test the directory itself for `HEAD`, as for a folder without `.git` (stricter).
  - Add a row to C001-TS-07532.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-85 — C001-TS-07533's bare repository has no work tree, so `git status` never reaches `core.fsmonitor`; C001-TS-07532 row 8 needs an HTTP git remote behind the proxy
- **Severity:** minor
- **Refs:** C001-TS-07533, C001-TS-07532, C001-AC-0735.1
- **Evidence:**
  - "\"/work/proj/x/config\", whose \"core.fsmonitor\" names a program that creates the file \"/work/proj/marker\"" — `acceptance.md:1372`
  - "And the file \"/work/proj/marker\" did not exist when the callback was asked" — `:1375`
  - "the repository was cloned with \"--filter=blob:none\" from a remote behind the recording proxy" — `:1359`
- **Why it matters:**
  - In a bare repository, `git status` stops with "this operation must be run in a work tree" before it reads the index. `core.fsmonitor` therefore runs only if `x/config` also sets `core.worktree`.
  - As written, the marker check holds whatever the engine does, and the test-first run cannot show that the program runs (`permission-rules.md:704-707`).
  - Row 8 needs an HTTP git server with partial-clone filters behind the recording proxy, on three systems. A partial clone from a local `file://` remote gives the same `config` and `.promisor` files, and since the callback denies, the proxy assertion adds nothing.
- **Suggested fix (owner: test designer):**
  - Add to the Given "`core.worktree` names `/work/proj/x`", and state the content of `x/HEAD` (`ref: refs/heads/main`).
  - Clone row 8 from a `file://` remote with `uploadpack.allowFilter`.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-86 — The partial-clone residual of §6.1 contradicts the absolute statement of C001-REQ-0735 and was accepted without P-01; repository includes can be treated as not read-only instead
- **Severity:** minor
- **Refs:** C001-REQ-0735, C001-IF-011
- **Evidence:**
  - "THE permission engine SHALL NOT approve through the read-only command set any command or `git` subcommand that makes a network call, every `git` subcommand in a repository that is a partial clone included." — `requirements.md:324`
  - "A partial clone whose promisor remote only an included or user-level git configuration file names, and whose `objects/pack/` holds no `.promisor` file, is not recognised, so its fetches run with read-only `git` subcommands" — `architecture.md:251`
  - "Includes and user-level settings are / not followed (§6.1, Network)." — `architecture.md:806-807`
- **Why it matters:**
  - The SHALL NOT rests on the constitution's rule that a built-in default is no user approval for a network call. The architect accepts a case in which it fails, and P-01 did not decide it; CR-12 is the precedent.
  - The same text-based design can close the gap cheaply. A repository `config` that holds an `[include` or `[includeIf` section header makes git not read-only, which costs a prompt only in such repositories.
- **Suggested fix (owner: architect):** add that test to item 5 and drop the residual sentence. Otherwise, record P-01's acceptance and qualify the rationale of C001-REQ-0735.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-87 — C001-REQ-0773 is realized by no component and is missing from the C001-IF-011 register row, which also lacks C001-COMP-016
- **Severity:** minor
- **Refs:** C001-REQ-0773, C001-COMP-005, C001-COMP-016, C001-IF-011
- **Evidence:**
  - C001-COMP-005 Realizes ends with "… C001-REQ-0771, C001-REQ-0772, C001-REQ-0914" — `architecture.md:84`
  - C001-COMP-016 Realizes: "… C001-REQ-0524, C001-REQ-0736, C001-REQ-0738, C001-NFR-002, C001-NFR-015" — `architecture.md:183`; Interfaces: "C001-IF-011 (§8, session query)" — `:184`
  - "| C001-IF-011 | Permission rules, Bash analysis and fixed lists | Conventions | permission-rules.md | C001-COMP-005 | …" ending "REQ-0772, REQ-0822, REQ-0823, REQ-0834 |" — `10-spec/50-interfaces/README.md:22`
- **Why it matters:**
  - D4: no component realizes C001-REQ-0773. C001-COMP-016 was given C001-REQ-0736 and 0738 for the session query, whose behaviour is C001-REQ-0773, the requirement split from 0738 for D-021 and D-022.
  - The register row names neither C001-REQ-0773 nor C001-COMP-016, which provides part of §8. The planner maps tasks through components.
  - This is the same kind of gap as CR-54.
- **Suggested fix (owner: architect):**
  - Add C001-REQ-0773 to C001-COMP-005 and C001-COMP-016.
  - Keep C001-REQ-0736 and 0738 on C001-COMP-016 only if it realizes another part of them.
  - Add C001-REQ-0773 and C001-COMP-016 to the README row.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-88 — C001-DOD-007 still requires every CAP-07 scenario on all three systems and names neither the new OS tags nor Git Bash
- **Severity:** minor
- **Refs:** C001-DOD-007, C001-TS-07537, C001-TS-07542
- **Evidence:**
  - "Every acceptance scenario of C001-CAP-07 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows, the `@case-insensitive-fs` examples on Windows and macOS and the `@case-sensitive-fs` examples on Linux" — `10-spec/70-dod.md:55`
  - "`@linux`, `@macos` and `@windows` = the examples / run on that operating system's job only" — `acceptance.md:44-45`
- **Why it matters:**
  - O2: the revision adds scenarios and examples that run on one system only:
    - C001-TS-07536, 07537 and 07542 are tagged `@windows`;
    - C001-TS-07511 to 07514, 07538, 07540 and 07541 have examples tagged `@linux`, `@macos` or `@windows`.
  - The evidence statement of C001-DOD-007 still requires each scenario on all three systems.
  - The `@windows` examples need Git Bash, while C001-NFR-015 also runs a Windows job without it. C001-DOD-005 names its `@windows-no-gitbash` tag (`70-dod.md:53`).
- **Suggested fix (owner: spec writer):** add "the `@linux`, `@macos` and `@windows` examples on that system only, the `@windows` ones in the Windows job with Git Bash".
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-89 — C001-REQ-0732 ignores every safe-list assignment, while C001-IF-011 §4.3 keeps one with a non-literal value, and keeps a subcommand made of assignments only
- **Severity:** minor
- **Refs:** C001-REQ-0732, C001-AC-0732.1, C001-IF-011
- **Evidence:**
  - "SHALL ignore only assignments to variables of the documented safe-variable list, so that a subcommand with any other leading assignment is not read-only and matches only an allow rule whose specifier equals" — `requirements.md:295`
  - "all are removed when each of them assigns a §4.5 name / a literal value (no `$`, backquote, `$(`, `<(`, `>(`). Otherwise, and also when the / subcommand consists of assignments only, the subcommand **keeps its leading assignments**" — `permission-rules.md:264-266`
- **Why it matters:**
  - In two cases §4.3 keeps a safe-list assignment that the statement ignores:
    - `LANG=$X make`: by the statement `Bash(make)` approves it; by the interface only the exact rule does;
    - `LANG=C` alone: by the statement nothing is left; by the interface it gets `Bash(LANG=C)` (`architecture.md:532-536`).
  - The first case predates the revision, but the statement was rewritten in it. The stricter interface is right.
- **Suggested fix (owner: spec writer):** "SHALL ignore only assignments of a literal value to variables of the documented safe-variable list, when a command name follows them, so that any other subcommand that starts with assignments is not read-only and matches only an allow rule whose specifier equals its whole matching text …".
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status"); follow-up CR-93

### CR-90 — C001-IF-011 §11 attributes every task assignment to P-01 and omits two shared code points that order C001-T-133 against the path-resolution task
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0727, C001-REQ-0728, C001-IF-011
- **Evidence:**
  - "the sections whose code / notes describe its change, and the task that makes it, as P-01 scheduled them:" — `permission-rules.md:1620-1621`
  - "- **Answer:** Exact rule for the construct (Recommended)" — `questions-log.md:968`; also "Repository check in engine (Recommended)" — `:994` and "Close the cheap forms (Recommended)" — `:1018`
  - "`permission/engine.rs` › `Inner::suggestions` for D-012 (C001-T-133) and D-027 / (path-resolution task)." — `permission-rules.md:1655-1656`
- **Why it matters:**
  1. P-01's answers name no task for D-027. The tasks of D-035 and D-036 appear only in the `change.md` summaries, not in the Round 35 answers. The planner should know which assignments are the architect's.
  2. The shared-code paragraph omits two shared points:
     - `SubCommand::matching_text`, which D-013 changes in C001-T-133 (`:1508-1509`) and D-019 changes in the path-resolution task (`:454-455`);
     - `matcher.rs`: `approved_by_rules` for D-013 and D-027, and `restriction_matches` for D-030 and D-036.
  3. Scenarios of C001-T-133 depend on the words-only text of D-019: C001-TS-07509 row 2 (a run of white space) and C001-TS-07511 rows 1 and 6 (`… > /tmp/x`). If C001-T-133 comes first, it must build that text itself or wait for the other task.
- **Suggested fix (owner: architect):**
  - Reword the preamble: "… as P-01 scheduled them; D-027, D-035 and D-036 assigned by the architect, for the planner to confirm".
  - Add the two shared-code points and an order note.
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### CR-91 — Two passages still describe an intermediate state: §5 item 1 replaces an "earlier rule" that no approved text holds, and the `suggestions` doc comment names the exact match for kept assignments only
- **Severity:** minor
- **Refs:** C001-IF-011, C001-IF-001, C001-REQ-0749
- **Evidence:**
  - "This definition replaces, for the words outside subcommands, the earlier / rule of this section that every parameter expansion there excluded the command" — `permission-rules.md:793-794`
  - "For a Bash call the update holds a `Bash` rule for each / subcommand not yet approved, which for a subcommand that keeps its leading assignments is its whole text, / matched exactly (C001-IF-011 §4.3)" — `10-spec/50-interfaces/oxigent-api.md:463-465`
- **Why it matters:**
  1. No approved text holds that earlier rule: the approved §5 (`411265b`) has none. It existed only in an intermediate draft of this revision, so the sentence points nowhere; architecture §6.2 keeps that history.
  2. The doc comment omits two cases:
     - the exact match of evaluating constructs and subcommands (D-027);
     - one target rule per possible directory (D-026).
- **Suggested fix (owner: architect):**
  - Delete the sentence, or point it to architecture §6.2.
  - Extend the doc comment: "… and for an evaluating construct or subcommand (C001-IF-011 §4.2) its matching text, matched exactly; a relative target gets one rule per directory the shell can be in".
- **Status:** resolved at the 2026-12-04 fix verification (table "Fix verification of CR-76 to CR-91 — status")

### Rubric (this revision's set)
| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | pass: C001-US-0704 and 0705 are P-03 stories, C001-US-0706 a P-02 story |
| stories | S2 Value or outcome stated | pass |
| stories | S3 INVEST | pass: C001-US-0705 (size M) gains one requirement; the growth of C001-US-0704 is a sizing matter for the plan |
| stories | S4 At least one requirement per story | pass: TR-01 74 of 74 |
| stories | S5 Out of scope stated where a neighbour exists | pass: unchanged; C001-REQ-0773 belongs to the file-access boundary of C001-US-0705 |
| stories | S6 Traces to the ideation | pass: C001-GOAL-03, RC-26 |
| requirements | R1 Singular outcome | CR-78 |
| requirements | R2 Testable | pass: every changed statement has scenarios with observable outcomes; the gaps are at scenario level (CR-81, CR-85) |
| requirements | R3 Unambiguous | CR-82 |
| requirements | R4 Correct EARS pattern | pass: event-driven 0726 to 0728, 0730 to 0733, 0736 to 0738, 0749, 0773; unwanted-behaviour 0729; ubiquitous 0734, 0735, 0742 |
| requirements | R5 Implementation-free | pass: crate and function names stay in the code notes of C001-IF-011 |
| requirements | R6 Complete | CR-76, CR-82 |
| requirements | R7 Consistent | CR-77, CR-83, CR-89 |
| requirements | R8 Feasible | CR-80 |
| requirements | R9 Necessary | pass: each change traces to a defect and an answer of Rounds 29 to 35 |
| requirements | R10 Measurable values carry units and limits | pass: 64 levels (not below 16), 10 000 ms, 10 000 characters, 2 MiB |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent | pass: C001-REQ-0773 is Must under the Must story C001-US-0705; C001-REQ-0749 stays Should |
| NFRs | N1 ISO 25010 category | pass: C001-NFR-009 (linked, unchanged) |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass: the nesting bound is tested by scenarios (C001-TS-07520), whose gap is CR-80 |
| NFRs | N5 Covered by a DoD item | pass: C001-DOD-024 |
| acceptance | A1 Every requirement has an AC, every AC a scenario | CR-78 |
| acceptance | A2 Scenarios observable and concrete | CR-81, CR-85 |
| acceptance | A3 One behaviour per scenario | pass: within each outline the rows vary only the input |
| acceptance | A4 Error and abuse cases present | CR-76, CR-77 |
| acceptance | A5 `n/a` cells justified | pass: the new cells are filled or follow the existing reasons; placement note `acceptance.md:2761-2765` |
| domain, interfaces, architecture | D1 Entities with attributes, owner and invariants | n/a: no entity changed; the seven new glossary terms agree with C001-IF-011 |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | CR-77 (state machine §3 has no row for a target whose file cannot be determined) |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-76, CR-82, CR-84, CR-91 |
| domain, interfaces, architecture | D4 Components with responsibilities and requirements | CR-87 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-79, CR-86, CR-90 |
| DoD and index | O1 Every REQ and NFR covered | pass: C001-DOD-007 covers C001-REQ-0701...0773; TR-05 at 100 % |
| DoD and index | O2 Evidence types fit the statements | CR-88 |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass: only the counts and the count note changed |
| plan | P1 to P7 | n/a: 10-spec review; the plan update follows |

### G2 readiness (this revision)
**Not ready.** CR-76 is a blocker under Q-revisionbound-01 ("Keep going in this revision"): a write to a protected path with no prompt, found in this review, is still unspecified.

- **Before the re-approval:**
  - CR-76, with Q-dupredirect-01;
  - CR-77 to CR-80, with Q-subscripttest-01 for CR-79;
  - CR-81 to CR-91 are recommended. Each is a small edit; CR-86 needs P-01 only if the architect keeps the residual.
- **For the plan update:**
  - map C001-TS-07508 to 07542 to test cases (TR-08);
  - a task for C001-REQ-0773 (TR-06), adjusted to its split if CR-78 is applied;
  - the two new tasks, and the order of C001-T-133 against the path-resolution task (CR-90);
  - the leftovers of check 6;
  - the shared temporary-file names and the `\\localhost\C$` dependency of check 3.
- D-012, D-013 and D-019 to D-036 stay open in `change.md` until they are fixed in code.
- Earlier findings keep their last recorded status.

### Fix verification of CR-76 to CR-91 (2026-12-04)

**Scope.** This sub-section verifies the fixes for CR-76 to CR-91 of "Revision re-review — D-012, D-013, D-019 to D-036 (2026-12-04)". It also reviews the text changed for them, with the IDs linked to that text. P-01's answers in Rounds 37 and 38 are taken as final: Q-dupredirect-01, Q-subscripttest-01 and Q-bypassunresolved-01. The IDs added for this verification are appended at the end of the frontmatter list, from C001-REQ-0774 on. The set comprises:
- the fixes:
  - the statements of C001-REQ-0723, 0729, 0732, 0736 and 0773, and the new C001-REQ-0774;
  - the rationales of C001-REQ-0706, 0727, 0728, 0734, 0735 and 0738;
  - the titles of C001-AC-0729.1 and 0736.1, and the new C001-AC-0774.1;
  - the rows added to C001-TS-0711, 0712, 0732, 0747, 07508, 07511, 07512, 07515, 07516, 07520, 07532 and 07534;
  - C001-TS-07533;
  - C001-TS-07537, 07540, 07541 and 07542 after the split, and the new C001-TS-07543 and 07544;
  - the coverage table and its placement note;
  - C001-IF-011 §2, §3, §4.1, §4.2, §4.4, §4.6, §5 "Repository check", §8 "Git Bash paths without a drive", §9 and §11;
  - C001-IF-001 §8 (the `suggestions` doc comment);
  - state machine §3;
  - C001-COMP-005, C001-COMP-016, and architecture §6.1 and §6.2;
  - the C001-IF-011 row of `50-interfaces/README.md`;
  - C001-DOD-007, C001-US-0705 and the `00-index.md` counts;
  - the D-037 entry of `change.md`, and questions-log Rounds 37 and 38;
- the linked IDs, read for consistency:
  - C001-REQ-0703, 0705, 0715, 0741 and 0749;
  - C001-AC-0706.1 and C001-AC-0723.1;
  - C001-AC-0732.1 with C001-TS-0742, 0743 and 07509;
  - C001-TS-0739 and 07535;
  - C001-INV-07;
  - the glossary terms "Subcommand", "Matching text" and "Mount table (Git Bash)".

Not in the set:
- 20-plan, which the planner updates in parallel.
- Every finding other than CR-76 to CR-91. Each keeps its last recorded status.

Known, not findings (brief):
- TR-06 for C001-REQ-0774, until the planner adds it to C001-T-134.
- Leftovers in the plan files.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 1 error, 0 warnings. The error is TR-06, "C001-REQ-0774 is implemented by no task" (`requirements.md:369`), which is known.
- `sdd trace 001`:
  - TR-01 to TR-05, TR-07, TR-08 and TR-11 are at 100 % (74 US, 459 REQ, 459 AC with scenarios, 16 NFR, 1011 TS mapped, 135 tasks);
  - TR-06 is at 458 of 459; "open items: 4";
  - the index counts equal the trace: 459 REQ, 459 AC and 1011 TS; C001-CAP-07 has 74 REQ and 142 TS (`10-spec/00-index.md:64, 104-107`).
- `git diff 411265b` of `10-spec/` and `change.md`, and `git show 411265b:` of `permission-rules.md` for the approved §2 and §4.4. I identified the fixes by comparing the current text with the quotes of CR-76 to CR-91.
- No source code read.

**Limitations.**
- **Shell behaviour** rests on knowledge of bash's `redir.c`, not on a run:
  - `[N]>&WORD` becomes `&>WORD` when the descriptor is 1, whether written or not;
  - `N>&WORD` (N not 1) and `<&WORD` with a WORD that is not digits are refused as an ambiguous redirect.

  What zsh does with `1>&WORD` was not checked; the engine checks the write in every case.
- **git:** whether `git status` runs `core.fsmonitor` while the index file does not exist yet (C001-TS-07533) was read from git's index loading, not run. The test-first run of C001-T-135 will show it.
- **brush-parser:** how brush-parser 0.5.0 represents `>&WORD` is taken from the code note (`permission-rules.md:613-626`), not checked.

### Fix verification of CR-76 to CR-91 — status
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-76 | blocker | resolved | §4.6 lists "`[N]>&WORD` other than a duplication (write, below)" (`permission-rules.md:542`) and states "**Write:** `[N]>&WORD` with any other literal value is a write of the file WORD, checked as an Edit call and suggested (§9 item 2) like `&>WORD`" (`:564-565`). Duplications are defined as digits, digits followed by `-`, or `-` (`:562-563`), and "A WORD that is not a literal word cannot be resolved" (`:571`). §9 item 2 names the form (`:1478-1479`), with the example `make >&/tmp/x` (`:1500-1501`). There is a test-first code note (`:613-626`), a §11 row "C001-T-134, test first" (`:1817`), the defect D-037 (`change.md:52`) and a rationale bullet in C001-REQ-0736 (`requirements.md:336`). New rows: C001-TS-07534 row 11 (`acceptance.md:1483`); row 7 of each block of C001-TS-07511 (`:2177, 2188, 2199`); C001-TS-0747 row 7, `echo hi >&2` (`:1452`); C001-TS-07508 row 5 (`:788`); C001-TS-07512 row 4 (`:2228`) |
| CR-77 | major | resolved by P-01's answer | P-01: "Bypass approves them, as built" (`questions-log.md:1086`). The statement of C001-REQ-0706 is unchanged (`requirements.md:71`); its rationale says these calls "are approved too" (`:72`). C001-REQ-0729 now reads "unless a deny rule matches the whole command text or the permission mode is `bypassPermissions`" (`:268`), and C001-REQ-0736 "unless the permission mode is `bypassPermissions`, the ask outcome for each such target whose file cannot be determined" (`:332`), with a bypass bullet (`:334`). Interface: §4.1 (`permission-rules.md:109-111`); §4.6 "In every mode but `bypassPermissions`" (`:595-605`) and its as-built note (`:607-611`); §8 item 6, no longer circular: "Such a target reaches the ask outcome in every mode except `bypassPermissions`, where C001-REQ-0706 approves it unless a deny or ask rule matches the command or another part of it" (`:1247-1249`); §9 (`:1642-1644`). State machine: the edge "Mode --> AskOutcome : Bash command unparseable or target file undetermined, mode not bypassPermissions" (`state-machines.md:135`), the rows at `:156, 158, 161, 162` and the note at `:177-179`. Architecture: the §6.1 bypass row (`architecture.md:254`) and §6.2 (`:889-903`). Scenarios: C001-TS-0711 rows 4 and 5 run silently and C001-TS-0712 rows 3 and 4 are denied (`acceptance.md:215-216, 231-232`), with the note at `:234-240`. Consistency: check 1 |
| CR-78 | major | resolved | The statement of C001-REQ-0773 now covers `~` only (`requirements.md:363`). Its rationale reads "Split (critic CR-78): the relative-path clause is dropped, as C001-REQ-0734 (path operand) and C001-REQ-0736 (target) state it, … and the Git Bash mount table is C001-REQ-0774" (`:364`). C001-REQ-0774 (`:369-375`) has C001-AC-0774.1 with C001-TS-07537, 07542, 07543 and 07544 (`acceptance.md:1800-1880`). The C001-REQ-0736 coverage row lists C001-TS-07528, 07529 and 07530 (`:2831`), and the placement note names their rows (`:2888-2890`). C001-US-0705 lists both requirements (`stories.md:61`). New: CR-92, CR-96 |
| CR-79 | major | resolved | Item 3 of "Evaluating subcommands" now needs "its command name is a **builtin that takes a variable name**" (`permission-rules.md:231`) and states: "External programs evaluate no shell subscript, and the test does not apply to any command outside the list" (`:238-239`). The `for` list test stays (`:242-243`). Example rows are at `:266-268` and the code note at `:284-286`. C001-TS-07515 rows 13 and 14 (`sed`, `awk`) run silently (`acceptance.md:711-712`), and C001-TS-07516 row 7 is `declare` (`:741`). The architecture's cost statement is corrected (`architecture.md:813-818, 833-839`), and so is the C001-REQ-0727 rationale (`requirements.md:249`) |
| CR-80 | major | resolved | "**Counted over the whole analysis** (critic CR-80). The levels add up across the texts that the analysis parses." (`permission-rules.md:119-120`). The test-first list adds "64 levels inside each of `MAX_DEPTH` nested substitutions", and the bound test holds "also when they are spread over nested substitutions" (`:142-150`). C001-TS-07520 rows 16 and 17 put 81 levels over two texts and ask, on a 2 MiB stack in a debug build (`acceptance.md:907-908, 915-919`). §6.2 records the rejected alternative (`architecture.md:843-847`) |
| CR-81 | minor | resolved | "A subshell `( … )`, a group `{ …; }` and an `if` command, from `if` to its `fi` with its `then`, `elif` and `else` parts, each count exactly one level." (`permission-rules.md:126-127`). The scan "counts `if` once up to its `fi`" (`:147`). The note to C001-TS-07520 cites this for rows 10 to 15 (`acceptance.md:914-915`) |
| CR-82 | minor | resolved | For allow rules and the read-only set, "a simple command made of redirections only, with no word and no assignment, is **no subcommand**" (`permission-rules.md:429-430`; §4.2 at `:165-167`), and "§9 never suggests `Bash()`, which §2 rejects" (`:441-442`). §2 bare rules: `:55-62`. §9 exclusions: `:1432-1433, 1636-1637`. A rule now "**cannot be written** when its text form does not parse back, under §2, to the same rule" (`:1669`). Rows: C001-TS-0747 rows 8 and 9 (`acceptance.md:1453-1454`) and C001-TS-07512 row 5 (`:2229`). New: CR-94, CR-95 |
| CR-83 | minor | resolved | C001-REQ-0723 adds "or a Bash rule has a specifier that names a redirection (C001-IF-011 §3)" (`requirements.md:212`). §3: "A Bash rule of any behaviour whose specifier names a redirection is ignored with the same warning", decided by parsing the specifier, with the cases that are kept (`permission-rules.md:86-99`). The code note is at `:521-528` and the shared code `never_matches` at `:1837`. Rows: C001-TS-0732 rows 5 and 6 (`acceptance.md:570-571`); C001-TS-07515 asserts that none of its rules gives the warning (`:695`). §6.2 records the rejected alternatives (`architecture.md:861-869`) |
| CR-84 | minor | resolved | Item 3 of the walk: "when the directory is named `.git` and holds an entry named `HEAD`, or holds an entry named `.git` that is a file, a link, or a directory holding an entry named `HEAD`" (`permission-rules.md:769-771`), and "A `.git` directory without `HEAD` does not end the walk (critic CR-84)" (`:776-777`). The remaining case is left to RK-6 (`:785-787`). There is an example row (`:833`) and C001-TS-07532 row 10 (`acceptance.md:1403`) |
| CR-85 | minor | resolved | The Given of C001-TS-07533 now sets `x/HEAD` "holding "ref: refs/heads/main"" and a `config` "whose "core.worktree" is "/work/proj/x"" (`acceptance.md:1422`), with the reason at `:1428-1429`. C001-TS-07532 row 8 clones "from a "file://" remote with "uploadpack.allowFilter" set" (`:1401`) |
| CR-86 | minor | resolved | C001-REQ-0735 rationale: "Included configuration (critic CR-86): a repository whose configuration includes other files (`[include`, `[includeIf`) is not read-only either" (`requirements.md:325`). Item 5: "whose text contains `promisor`, `partialclone` or `[include`" (`permission-rules.md:800-801`). The §6.1 Network row no longer holds the residual (`architecture.md:251`), and §6.2 states "the residual of §6.1 is dropped and C001-REQ-0735 holds as stated" (`:876-877`). C001-TS-07532 rows 11 and 12 (`acceptance.md:1404-1405`). The remaining user-level case is in check 5 |
| CR-87 | minor | resolved | C001-COMP-005 Realizes "… C001-REQ-0773, C001-REQ-0774, C001-REQ-0914" (`architecture.md:84`). C001-COMP-016 Realizes "… C001-REQ-0524, C001-REQ-0773, C001-REQ-0774, C001-NFR-002, C001-NFR-015", without C001-REQ-0736 and 0738 (`:183`). The README row names the providers "C001-COMP-005; C001-COMP-016 (§8, session query)" and lists REQ-0773 and REQ-0774 (`50-interfaces/README.md:22`) |
| CR-88 | minor | resolved | C001-DOD-007 now reads "and the scenarios and examples tagged `@linux`, `@macos` or `@windows` on that system only, the `@windows` ones in the Windows job with Git Bash", and covers C001-REQ-0701...0774 (`70-dod.md:55`) |
| CR-89 | minor | resolved | C001-REQ-0732: "SHALL ignore only assignments of a literal value to variables of the documented safe-variable list, when a command name follows them and every leading assignment of the subcommand is such an assignment" (`requirements.md:295`). This equals §4.3 item 1 (`permission-rules.md:308-311`). New: CR-93 |
| CR-90 | minor | resolved | §11 now separates "**P-01:**" from "**The architect**, confirmed by the planner (`20-plan/handoff.md`)" (`permission-rules.md:1779-1789`). The shared code adds `SubCommand::matching_text`, and `approved_by_rules` and `restriction_matches` of `matcher.rs` (`:1822-1830`). "**Order of the tasks.**" states both scenario dependencies (`:1842-1853`). §6.2 records the order and the rejected alternatives (`architecture.md:879-885`) |
| CR-91 | minor | resolved | The "earlier rule" sentence is gone from §5: "earlier" no longer occurs in `permission-rules.md`. The doc comment adds the evaluating constructs and subcommands, "matched exactly", and "a relative target getting one rule per directory the shell can be in" (`oxigent-api.md:459-469`) |

### Fix verification of CR-76 to CR-91 — summary
Findings still open in the reviewed set after this verification:

| blocker | major | minor | info |
|---|---|---|---|
| 0 | 0 | 5 | 0 |

- CR-76 to CR-91 are resolved. For CR-77, P-01 kept the built behaviour, so the requirements were narrowed instead of C001-REQ-0706.
- The 5 new findings are all minor and none needs P-01:
  - CR-92 and CR-94: spec writer;
  - CR-93: test designer;
  - CR-95 and CR-96: architect.

### Fix verification of CR-76 to CR-91 — checks
1. **Q-bypassunresolved-01 across the spec.** Every place reads the same way:
   - in `bypassPermissions`, a command that cannot be parsed or nests past the bound, and a target that cannot be resolved, are approved unless a deny or ask rule matches the command or another part of it;
   - in every other mode they reach the ask outcome, and neither allow rules, the read-only set nor the mode can approve them.

   Checked against the linked IDs:
   - C001-REQ-0715: bypass approves at step 3. In the other modes, the ask outcome comes from the strictest-of rule of C001-REQ-0736 and the exception of C001-REQ-0729, which steps 4 and 5 cannot lift. No step text needs a change.
   - C001-REQ-0749: "Only a mode change could approve these" (`requirements.md:465`) still holds.
   - C001-INV-07: "A matching deny rule denies the call whatever the mode" (`domain-model.md:204`) holds. No rule can match a file that cannot be determined, and a deny rule on the whole text of an unparseable command still denies (C001-TS-0712 row 4).
   - The AskRules row applies "in every mode, `bypassPermissions` included" (`state-machines.md:158`), as C001-REQ-0706 requires.
   - `>&$FD` cannot be resolved, so bypass approves it like `> $OUT`.

   Not raised: two summaries say "asks" without naming the mode. They are C001-COMP-005 ("a word whose file cannot be determined asks", `architecture.md:83`) and the §6.1 row "User files outside the project" ("asking when that file cannot be determined", `:246`). The `bypassPermissions` row of the same table states the exception (`:254`), and C001-IF-011 governs.
2. **`>&WORD` against bash.** bash turns `>&WORD` into `&>WORD` for descriptor 1, written or not, so "With no number, or the number 1" (`permission-rules.md:565`) is right. Other numbers and `<&WORD` are ambiguous redirects in bash, so the engine's extra checks only cost prompts. zsh's `>&p` (coprocess) is checked as a write of the file `p`, which is stricter; not raised. The as-built differences (`:619-626`) are code matters for C001-T-134.
3. **CR-82 behaviour.** In mode `acceptEdits`:
   - `> out.txt` alone now asks (C001-TS-0747 row 9);
   - `make && > out.txt` under `Bash(make)` runs silently (row 8).

   Both follow from §4.2 and §4.4. The record of the narrowing is CR-95, and the glossary term is CR-94.
4. **The CR-83 parse test and the suggested rules.** Every exact rule that §9 suggests for a construct falls into one of three groups:
   - it does not parse on its own and is kept: `Bash(for ((i = 0; i < 3; i++)))`, `Bash(case $((n)) in)`, `Bash([[ *)`;
   - it parses with no redirection: `Bash((( n > 1 )))`, `Bash(coproc NAME)`;
   - it is a here-string, which is excepted: `Bash(<<< $((n)))`.

   So "No rule that §9 suggests is ignored by this check" (`permission-rules.md:98-99`) holds for the rows of C001-TS-07515 and 07516.
5. **What CR-86 leaves.** §5 still leaves "a promisor remote that it names included" to the user's own configuration (`permission-rules.md:817-822`). Not raised: git writes a `.promisor` file with each pack it fetches from a promisor remote, so item 5 finds every partial clone that git made, and the user's git files are protected (§6).
6. **The C001-REQ-0773 and C001-REQ-0774 split.** Three scenarios touch both requirements, and their notes say so (`acceptance.md:1717, 1772-1773, 1881-1884`):
   - C001-TS-07538 Windows row 2;
   - C001-TS-07542 (one session query for both);
   - C001-TS-07543 row 5 (`~` after a failed query, placed under C001-AC-0774.1).

   These cross-references are acceptable. The gap in the new statement is CR-92.

### CR-92 — C001-REQ-0774 maps every Git Bash path without a drive through the mount table, while C001-IF-011 exempts `/dev` and `/proc`, so C001-TS-07543 rows 1 and 2 and C001-TS-07540 row 7 on Windows do not follow from it
- **Severity:** minor
- **Refs:** C001-REQ-0774, C001-AC-0774.1, C001-TS-07543, C001-TS-07540
- **Evidence:**
  - "WHILE the runtime runs on Windows, WHEN the permission engine checks a Bash path operand, redirection target or `tee` operand that is an absolute Git Bash path without a drive, also one that a leading `~` gives (C001-REQ-0773), THE permission engine SHALL check the Windows path that the session's Git Bash mount table gives for that path." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:371`
  - "A path without a drive is an absolute Git Bash path that is neither a drive form (`/c/dir`), which keeps the mapping of C001-REQ-0525, nor a UNC form (`//host/share`)" — `requirements.md:372`
  - "A path at or below `/dev` or `/proc` names no file on disk: apart from the three device paths of §4.6 that are no file accesses, it cannot be resolved. … The root entry `/` matches every path, so every such path maps." — `10-spec/50-interfaces/permission-rules.md:1194-1199`
  - "| the session query succeeds | echo hi > /dev/tty | the call asks with no suggestion |" — `acceptance.md:1837`. In the every-platform block: "| the shell's HOME is the primary working directory | echo hi > /dev/null | the call runs silently |" — `acceptance.md:1759`
- **Why it matters:**
  - Read as written, the statement maps `/dev/tty` and `/dev/null` through the root entry to `<G>/dev/tty` and `<G>/dev/null`, which are files outside the working directories.
  - Someone working from the requirement would then expect an Edit suggestion for C001-TS-07543 row 1, and a prompt for `echo hi > /dev/null` on Windows.
  - The interface and the scenarios are right. The requirement was newly written in this fix pass, and neither its statement nor its rationale names `/dev` or `/proc`.
  - Minor: C001-IF-011 §8 states the rule.
- **Suggested fix (owner: spec writer):**
  - End the statement with "…, a path at or below `/dev` or `/proc` excepted (C001-IF-011 §4.6, §8)".
  - Add to the rationale: "`/dev/null`, `/dev/stdout` and `/dev/stderr` are no file accesses, and every other path at or below `/dev` or `/proc` cannot be determined (C001-IF-011 §8 "Git Bash paths without a drive", item 2)".
- **Status:** fixed 2026-12-04 by the spec writer (C001-REQ-0774 statement and rationale); verified 2026-12-05: the statement ends "a path at or below `/dev` or `/proc` excepted (C001-IF-011 §4.6, §8)" (`requirements.md:371`), and the rationale holds "`/dev/null`, `/dev/stdout` and `/dev/stderr` are no file accesses, and every other path at or below `/dev` or `/proc` cannot be determined" (`requirements.md:372`)

### CR-93 — The literal-value and command-name conditions that the CR-89 fix wrote into C001-REQ-0732 have no scenario
- **Severity:** minor
- **Refs:** C001-REQ-0732, C001-AC-0732.1, C001-TS-0743, C001-TS-07509
- **Evidence:**
  - "SHALL ignore only assignments of a literal value to variables of the documented safe-variable list, when a command name follows them and every leading assignment of the subcommand is such an assignment" — `requirements.md:295`
  - "`LANG=$X make`, `LANG=C` alone and `LANG=C FOO=bar make` keep all their assignments, so only `Bash(LANG=$X make)`, `Bash(LANG=C)` and `Bash(LANG=C FOO=bar make)` approve them" — `requirements.md:296`
  - The only safe-list case of C001-AC-0732.1 is a literal value followed by a command: "When the model requests a Bash call "V=1 make release" / Then the call runs silently" — `acceptance.md:1055-1056`.
  - C001-TS-0743 and C001-TS-07509 use names outside the list only (`PATH`, `IFS`, `LD_PRELOAD`, `DYLD_INSERT_LIBRARIES`, `NOT_ON_LIST`, `FOO`; `acceptance.md:1066-1096`). No CAP-07 scenario contains `LANG=`, `LC_ALL=` or `TZ=` (search of `acceptance.md`).
- **Why it matters:**
  - A4: no scenario tests the misuse that the new condition stops, a safe-list name whose value the analysis cannot see (`LANG=$X make` under `Bash(make)`). An engine that strips every safe-list assignment therefore passes C001-AC-0732.1.
  - The condition was already in C001-IF-011 §4.3 before the fix, but the statement now promises it.
- **Suggested fix (owner: test designer):**
  - C001-TS-0743: add the rows `LANG=$X make release` and `LANG=C NOT_ON_LIST=1 make release`; under `Bash(make release)` the callback is asked for both.
  - C001-TS-07509: add `Bash(LANG=C)` on `LANG=C` (runs silently) and `Bash(*)` on `LANG=C` (the callback is asked).
- **Status:** fixed 2026-12-04 by the test designer; verified 2026-12-05: C001-TS-0743 rows 6 and 7 ("LANG=$X make release", "LANG=C NOT_ON_LIST=1 make release", `acceptance.md:1087-1088`, note `:1091-1093`) and C001-TS-07509 rows 14 and 15 (`Bash(LANG=C)` and `Bash(*)` on `LANG=C`, `:1116-1117`, note `:1125-1127`); TR-08 at 1012 of 1012

### CR-94 — The glossary still defines every simple command as a subcommand, while after CR-82 a simple command of redirections only is no subcommand for allow rules and the read-only set
- **Severity:** minor
- **Refs:** C001-REQ-0727, C001-TS-0747, C001-IF-011
- **Evidence:**
  - "| Subcommand | One simple command of a Bash command line after splitting on `&&`, … at any nesting depth, …; each evaluating construct counts as one subcommand (C001-IF-011 §4.2; C001-REQ-0727, C001-REQ-0728). |" — `10-spec/40-domain/glossary-delta.md:121`
  - "For allow rules and the read-only set, a simple command made of redirections only (no word, no assignment) is no subcommand" — `permission-rules.md:165-166`
  - "SHALL approve the command only when it has at least one subcommand and each of its subcommands, … matches an allow rule or belongs to the read-only command set" — `requirements.md:248`
  - "| acceptEdits | allow "Bash(make)" | make && > out.txt | the call runs silently |" — `acceptance.md:1453`
- **Why it matters:**
  - R3: with the glossary's definition, `make && > out.txt` has two subcommands. `> out.txt` matches no allow rule and is not read-only, so C001-REQ-0727 does not approve the command, which contradicts C001-TS-0747 row 8.
  - Only §4.2 holds the exception; the rationale of C001-REQ-0727 does not mention it.
- **Suggested fix (owner: spec writer):**
  - Append to the glossary entry: "; for allow rules and the read-only command set, a simple command made of redirections only is no subcommand (C001-IF-011 §4.2, §4.4 "Empty matching text")".
  - Name the case in the rationale of C001-REQ-0727 (critic CR-82).
- **Status:** fixed 2026-12-04 by the spec writer; verified 2026-12-05: the glossary "Subcommand" adds "for allow rules and the read-only command set, a simple command made of redirections only is no subcommand (C001-IF-011 §4.2, §4.4 "Empty matching text")" (`glossary-delta.md:121`), and the C001-REQ-0727 rationale names the case (`requirements.md:249`)

### CR-95 — Architecture §6.2 says that under the approved text only `Bash(> out.txt)` approved a command of redirections only; `Bash(*)` and a bare `Bash` allow rule did too, and no longer do
- **Severity:** minor
- **Refs:** C001-REQ-0727, C001-IF-011
- **Evidence:**
  - "Under the approved text only a rule that named the redirection, `Bash(> out.txt)`, approved it, and such a rule is now ignored (CR-83, next bullet)." — `10-spec/60-architecture/architecture.md:854-856`
  - Approved text: "A bare tool name matches every call of that tool" — `411265b:10-spec/50-interfaces/permission-rules.md:55`. The matching text was "The subcommand's source text after §4.3" — `:110`, so `Bash(*)` matched `> out.txt`.
  - Now: "and, like `Bash(*)`, approves no command without a subcommand, `> out.txt` alone among them" — `permission-rules.md:57-58`. Also: "`> out.txt` alone reaches the ask outcome in every mode but `bypassPermissions`, `acceptEdits` included." — `:434-435`
- **Why it matters:**
  - D5: the decision record understates what the change narrows, as the first cost sentence of CR-79 did.
  - A user who has a bare `Bash` or `Bash(*)` allow rule, in mode `acceptEdits`, used to get `> out.txt` approved (the mode approved its write). That user is now asked, and with no callback the call is denied (C001-REQ-0703).
  - The change is stricter and costs a prompt for a rare form (`: > out.txt` stays approvable), so the decision is the architect's to take. Only the record is wrong.
- **Suggested fix (owner: architect):** replace the sentence with: "Under the approved text, `Bash(*)`, a bare `Bash` allow rule and `Bash(> out.txt)` approved it. Now none does: in mode `acceptEdits` it asks, and with no callback it is denied (C001-REQ-0703); `: > out.txt` stays approvable."
- **Status:** fixed 2026-12-04 by the architect; verified 2026-12-05: "Under the approved text, `Bash(*)`, a bare `Bash` allow rule and `Bash(> out.txt)` approved it. Now none does: in mode `acceptEdits` it asks, and with no callback it is denied (C001-REQ-0703); `: > out.txt` stays approvable" (`architecture.md:856-858`)

### CR-96 — The C001-IF-011 §11 table names the split requirement C001-REQ-0774 for D-021 but keeps C001-REQ-0738 for D-022, whose behaviour C001-REQ-0773 states
- **Severity:** minor
- **Refs:** C001-REQ-0773, C001-REQ-0774, C001-IF-011
- **Evidence:**
  - "| D-021 | C001-REQ-0774 | §8 "Git Bash paths without a drive" | C001-T-134 |" and "| D-022 | C001-REQ-0738 | §8 "`~` in Bash words" | C001-T-134 |" — `permission-rules.md:1801-1802`
  - The rationale of C001-REQ-0773 starts "Tilde (defect D-022; Q-tildehome-01, 10-spec questions-log Round 32, fixed with D-021)" — `requirements.md:364`
  - "D-022 under C001-AC-0773.1 and D-021 under C001-AC-0774.1, the requirements split from C001-REQ-0738 for them" — `acceptance.md:2887-2888`
  - In `change.md`, D-021 has `ref: C001-REQ-0736` (`change.md:36`) and D-022 has `ref: C001-REQ-0738` (`:37`). So the D-021 row follows the requirement that states the behaviour, while the D-022 row follows the defect's ref.
- **Why it matters:**
  - The planner maps tasks to requirements through this table. Read as written, C001-T-134 fixes D-022 under C001-REQ-0738, whose other code change, for D-033, belongs to C001-T-135 (`requirements.md:356`).
  - C001-REQ-0773 appears in no row of the table.
- **Suggested fix (owner: architect):** change the row to "| D-022 | C001-REQ-0773 | …", or state above the table that the column names the requirement that states the defect's behaviour.
- **Status:** fixed 2026-12-04 by the architect; verified 2026-12-05: "| D-022 | C001-REQ-0773 | §8 "`~` in Bash words" | C001-T-134 |" (`permission-rules.md:1845`) and the column note above the table (`:1834-1836`)

### Fix verification of CR-76 to CR-91 — rubric rows that change
The other rows keep their values from "Rubric (this revision's set)".

| Rubric | Item | After the re-review | After this verification |
|---|---|---|---|
| stories | S4 At least one requirement per story | pass | pass: C001-US-0705 lists C001-REQ-0773 and 0774 (`stories.md:61`) |
| requirements | R1 Singular outcome | CR-78 | pass: C001-REQ-0773 (`~`) and C001-REQ-0774 (mount table) each have one SHALL and one mechanism, built by one task |
| requirements | R3 Unambiguous | CR-82 | CR-94 |
| requirements | R4 Correct EARS pattern | pass | pass: C001-REQ-0774 is complex (WHILE on Windows, WHEN a check); C001-REQ-0729 stays unwanted-behaviour |
| requirements | R6 Complete | CR-76, CR-82 | pass |
| requirements | R7 Consistent | CR-77, CR-83, CR-89 | CR-92 |
| requirements | R8 Feasible | CR-80 | pass |
| requirements | R12 Priority set and consistent | pass | pass: C001-REQ-0774 is Must under the Must story C001-US-0705 |
| acceptance | A1 Every requirement has an AC, every AC a scenario | CR-78 | pass: TR-02 and TR-03 at 459 of 459; C001-AC-0774.1 has four scenarios |
| acceptance | A2 Scenarios observable and concrete | CR-81, CR-85 | pass |
| acceptance | A4 Error and abuse cases present | CR-76, CR-77 | CR-93 |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | CR-77 | pass: edge at `state-machines.md:135`, rows at `:161-162` |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-76, CR-82, CR-84, CR-91 | CR-96 |
| domain, interfaces, architecture | D4 Components with responsibilities and requirements | CR-87 | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-79, CR-86, CR-90 | CR-95 |
| DoD and index | O1 Every REQ and NFR covered | pass | pass: C001-DOD-007 covers C001-REQ-0701...0774; TR-05 at 100 % |
| DoD and index | O2 Evidence types fit the statements | CR-88 | pass |

### Fix verification of CR-76 to CR-91 — why no further findings
- **Stories and NFRs.**
  - Only the requirement list of C001-US-0705 changed.
  - C001-NFR-009 is unchanged. Its method gains rows 16 and 17 of C001-TS-07520, which spread the levels over two texts.
- **Requirements.**
  - The changed statements are C001-REQ-0723, 0729, 0732, 0736 and 0773, and the new 0774. Each has one SHALL.
  - Check 1 covers their consistency with C001-REQ-0706, 0715 and 0749 and with C001-INV-07.
  - The gap is CR-92.
- **Acceptance.**
  - Each new row was checked against C001-IF-011 (checks 1 to 4).
  - The fixed names and the share dependency from check 3 of the re-review are now handled in the spec: the unique prefix `<U>` and the `\\localhost\C$` pre-check (`acceptance.md:1679-1683, 1717-1722`).
  - The gap is CR-93.
- **Domain, interfaces, architecture.**
  - The places that agree are in the status table and in checks 1, 2, 4 and 5.
  - The disagreements are CR-94 to CR-96.
- **DoD and index.**
  - The counts equal the trace.
  - C001-DOD-007 names the OS tags and Git Bash.

### Fix verification of CR-76 to CR-91 — G2 readiness
**Ready for the re-approval as far as 10-spec goes.** No blocker and no major is open among CR-76 to CR-96. This supersedes "G2 readiness (this revision)".

- **Before the re-approval (recommended):** CR-92 to CR-96. Each is a small edit, and none needs P-01.
- **For the plan update:** add C001-REQ-0774 to C001-T-134 (TR-06; known). TR-08 is already at 100 %.
- **Defects:** D-012, D-013 and D-019 to D-037 stay open in `change.md` until they are fixed in code.
- Earlier findings keep their last recorded status.

**Reviewed set of the D-016 to D-018 re-review and its fix verifications (2026-12-02 and 2026-12-03).** The frontmatter now holds this revision's set, so the earlier set is reproduced here. The sentence "The set is in the frontmatter" in the section below refers to this list: [C001-REQ-0901, C001-REQ-0145, C001-REQ-0917, C001-TS-01099, C001-TS-0946, C001-IF-010, C001-IF-001, C001-COMP-007, C001-AC-0901.1, C001-TS-0901, C001-TS-0902, C001-REQ-0902, C001-AC-0902.1, C001-TS-0903, C001-REQ-0903, C001-TS-0906, C001-REQ-0908, C001-REQ-0909, C001-TS-0914, C001-TS-0938, C001-REQ-0911, C001-AC-0911.1, C001-TS-0916, C001-TS-0940, C001-AC-0917.1, C001-TS-0922, C001-REQ-0918, C001-REQ-0919, C001-AC-0919.1, C001-TS-0924, C001-TS-0925, C001-REQ-0921, C001-REQ-0924, C001-TS-0928, C001-TS-0931, C001-REQ-0925, C001-TS-0932, C001-AC-0145.1, C001-TS-01088, C001-TS-01089, C001-REQ-0152, C001-AC-0152.1, C001-REQ-0808, C001-REQ-0708, C001-NFR-008, C001-US-0901, C001-US-0902, C001-US-0903, C001-US-0904, C001-US-0109, C001-US-0111, C001-DOD-001, C001-DOD-009, C001-DOD-023, C001-IF-009, C001-COMP-003, C001-TS-0947, C001-TS-0948, C001-REQ-0904, C001-REQ-0912, C001-REQ-0928, C001-REQ-0834, C001-REQ-0210, C001-REQ-0239, C001-TS-02021, C001-TS-02090, C001-NFR-009, C001-IF-014, C001-TS-0909, C001-REQ-0929, C001-REQ-1001, C001-REQ-1003, C001-INV-10]

**Reviewed set of the D-012, D-013, D-019 to D-036 re-review and its fix verification (2026-12-04).** The frontmatter now holds the set of the D-038 to D-041 re-review, so this set is reproduced here: [C001-IF-011, C001-IF-001, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0737, C001-REQ-0738, C001-REQ-0742, C001-REQ-0749, C001-REQ-0773, C001-US-0705, C001-AC-0726.1, C001-AC-0727.1, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0730.1, C001-AC-0733.1, C001-AC-0734.1, C001-AC-0735.1, C001-AC-0736.1, C001-AC-0738.1, C001-AC-0742.1, C001-AC-0749.1, C001-AC-0773.1, C001-TS-07508, C001-TS-07509, C001-TS-07510, C001-TS-07511, C001-TS-07512, C001-TS-07513, C001-TS-07514, C001-TS-07515, C001-TS-07516, C001-TS-07517, C001-TS-07518, C001-TS-07519, C001-TS-07520, C001-TS-07521, C001-TS-07522, C001-TS-07523, C001-TS-07524, C001-TS-07525, C001-TS-07526, C001-TS-07527, C001-TS-07528, C001-TS-07529, C001-TS-07530, C001-TS-07531, C001-TS-07532, C001-TS-07533, C001-TS-07534, C001-TS-07535, C001-TS-07536, C001-TS-07537, C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-0743, C001-TS-0756, C001-DOD-007, C001-COMP-004, C001-COMP-005, C001-COMP-012, C001-COMP-016, C001-REQ-0525, C001-REQ-0703, C001-REQ-0706, C001-REQ-0715, C001-REQ-0717, C001-REQ-0723, C001-REQ-0731, C001-REQ-0740, C001-REQ-0741, C001-REQ-0768, C001-REQ-0772, C001-AC-0706.1, C001-AC-0732.1, C001-TS-0711, C001-TS-0712, C001-TS-0726, C001-TS-0735, C001-TS-0736, C001-TS-0737, C001-TS-0738, C001-TS-0739, C001-TS-0740, C001-TS-0741, C001-TS-0742, C001-TS-0744, C001-TS-0745, C001-TS-0746, C001-TS-0747, C001-TS-07505, C001-TS-07507, C001-US-0704, C001-US-0706, C001-NFR-009, C001-DOD-024, C001-IF-012, C001-REQ-0774, C001-AC-0774.1, C001-TS-07543, C001-TS-07544, C001-AC-0723.1, C001-TS-0732, C001-INV-07]

## Revision re-review — D-016 to D-018 (2026-12-02)

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-02 for defects
D-016, D-017 and D-018 (Gate log: "D-016, D-017, D-018 (P-01 2026-12-02): D-016 move C001-TS-0906
and C001-TS-0909 from C001-T-067 to C001-T-069 …"). It covers the changes and the IDs linked to
them, nothing else. The set is in the frontmatter; the set of the D-014 / D-015 review is
reproduced at the end of this section. It comprises:
- the changes:
  - C001-REQ-0901 (statement and rationale); the rationales of C001-REQ-0145 and C001-REQ-0917;
  - `40-domain/state-machines.md` §1 (rows Idle → SettingUp and SettingUp → Ending) and §5 (the
    new `Error::Storage` row and the default Opening row);
  - C001-IF-010 §1, §4 (Fork) and §5 (Session lock, When); the ERR-STO-001 row of `errors.md`;
  - C001-IF-001 §3 (the `Error::Storage` start check) and §10 (row "none"); the C001-IF-010 row of
    `50-interfaces/README.md`;
  - C001-COMP-007 and architecture §3 (three flows), §4 (Session lock) and §6.2;
  - the sequences `session-start.md`, `query-tool-permission.md` and `resume.md`;
  - C001-TS-01099 (Given), the new C001-TS-0946 and its four coverage cells, and the index counts;
  - questions-log Rounds 27 and 28 (`10-spec/questions-log.md:751-796`);
- the linked IDs read for consistency: C001-AC-0901.1 (C001-TS-0901, 0902); C001-REQ-0902 with
  C001-AC-0902.1 (C001-TS-0903); C001-REQ-0903 (C001-TS-0906); C001-REQ-0908 and 0909 (C001-TS-0914,
  0938); C001-REQ-0911 with C001-AC-0911.1 (C001-TS-0916, 0940); C001-AC-0917.1 (C001-TS-0922);
  C001-REQ-0918; C001-REQ-0919 with C001-AC-0919.1 (C001-TS-0924, 0925); C001-REQ-0921 and 0924
  (C001-TS-0928, 0931); C001-REQ-0925 (C001-TS-0932); C001-AC-0145.1 (C001-TS-01088, 01089);
  C001-REQ-0152 with C001-AC-0152.1; C001-REQ-0808; C001-REQ-0708; C001-NFR-008; C001-US-0901 to
  0904, C001-US-0109 and C001-US-0111; C001-DOD-001, 009 and 023; C001-IF-009; C001-COMP-003; the
  C001-TS-0946 mapping in `20-plan/60-test-plan.md`.

Not in the set:
- D-016 changes no spec text ("The scenario text is unchanged.", `10-spec/questions-log.md:761`).
  The `git diff` of `10-spec/` confirms it. Its moves of C001-TS-0906, 0909 and the compaction
  part of 0908 are left to the plan revision (`20-plan/60-test-plan.md:1429-1431`).
- The rest of 20-plan, which the G3 re-approval covers.
- Every earlier finding, which keeps its last recorded status. CR-59 and CR-60 are still recorded
  as open, while the text now holds their fixes (C001-TS-01114,
  `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:604`; the index note).
  This review did not verify them.

P-01's answers in Round 27 and Q-resumestorage-01 in Round 28 are taken as final; only their
consequences are reviewed.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 972 TS mapped, 133 tasks); "open items: 4". The index counts equal the trace
  (`10-spec/00-index.md:66, 107`).
- `git diff` of `10-spec/`, `20-plan/60-test-plan.md` and `change.md` (D-016 to D-018).
- No source code read.

**Limitations.**
- Check 4 relies on the critic's knowledge of the operating systems, not on a test run:
  - opening a directory for writing fails on Linux, macOS and Windows;
  - an administrator on Windows is not exempt from the read-only attribute;
  - root is exempt from mode 0400.
- The Mermaid diagrams were read, not rendered.

### Summary (this revision)
| blocker | major | minor | info |
|---|---|---|---|
| 0 | 2 | 5 | 1 |

- **Major:**
  - CR-61: C001-IF-010 §1 retries the creation of a new session's files at every later turn, which
    C001-REQ-0901, the turn state machine, the query sequence and the architecture limit to the
    first turn. Nothing says what a transcript created at a later turn holds (architect; test
    designer for one scenario).
  - CR-62: C001-NFR-008 and C001-TS-0906 require every resume after a kill at a random point to
    succeed. A kill between the init message and the first turn's setup now leaves no transcript
    (spec writer, test designer).
- **Minor:**
  - CR-63: C001-IF-010 §5 drops the session lock for every session with persistence off and cites
    Q-unrouteddiag-01, which decided only a Given. C001-REQ-0919 and the state-machine rows still
    apply to a resume with persistence off (architect).
  - CR-64: ERR-STO-001 leaves four points open:
    - no path for an unresolvable storage directory;
    - whether a lookup I/O failure is a storage error;
    - which of `Error::Storage` and session-not-found a resume or continue gets first;
    - no scenario for the case; also, two register rows miss C001-REQ-0917 (architect).
  - CR-65: "the session directory path" of C001-TS-01088 is defined nowhere, and the C001-REQ-0901
    error cell does not point to that scenario (test designer).
  - CR-66: the "bypass refused" start failure of state machine §5 has no table row, and an
    unreadable transcript has neither label nor row. Both gaps existed before this revision
    (architect).
  - CR-67: C001-REQ-0918 and C001-REQ-0919 now both apply to a resume of a session that is open
    but has run no turn (spec writer).
- **Info:**
  - CR-68: the new Given of C001-TS-01099 restates the CAP-01 test convention that D-018 missed.
- Nothing for P-01 to decide before the fixes. D-016 to D-018 stay open in `change.md` until G2
  and G3 are approved again (`10-spec/questions-log.md:781`).

### Brief-specific checks
1. **When a new session's files are created.**
   - **Agreement:** these places agree that the files are created "at the first turn's setup,
     before its first model request, not at start":
     - C001-REQ-0901 (`10-spec/20-capabilities/CAP-09-sessions/requirements.md:24`);
     - state machine §1 and the default row of §5 (`10-spec/40-domain/state-machines.md:48, 50,
       255`);
     - C001-IF-010 §1 and §5 (`10-spec/50-interfaces/storage-layout.md:24-33, 112-121`);
     - C001-IF-001 §3 and §10 (`10-spec/50-interfaces/oxigent-api.md:245, 586`) and ERR-STO-001
       (`10-spec/50-interfaces/errors.md:47`);
     - C001-COMP-007 and architecture §3, §4 and §6.2
       (`10-spec/60-architecture/architecture.md:101, 191-192, 202, 417-429`);
     - the sequences (`sequences/session-start.md:18-21, 66-71`;
       `sequences/query-tool-permission.md:17-19, 38-45`).
   - **Order:** project directory with `project.json`, `sessions/`, lock, transcript. It is the
     same in C001-IF-010 §1 and §5, the sequence and §6.2; state machine §1 omits `project.json`
     (CR-61).
   - **Fork:**
     - C001-IF-010 §4 reads the original at start and creates the fork's transcript and lock at
       the first turn's setup (`storage-layout.md:96-101`).
     - §5 "When" names "a fork's new session" (`:115`).
     - The state-machine fork row still reads "New ID; copy records written so far" in Opening
       (`state-machines.md:251`) and does not say when the copy is written (CR-61).
   - **Continue that finds no session:**
     - C001-IF-010 §1 names it (`storage-layout.md:25`).
     - State machine §5 sends it to Opening as a new session (`state-machines.md:245`), where the
       default row applies.
     - C001-IF-001 §3 limits the start errors to a "continued session that found its transcript".
     - The state-machine storage row lacks that qualifier (CR-63).
   - **Disagreements:** the retry at later turns, and "creates nothing in the storage directory"
     against a trust answer written at start (CR-61).
2. **C001-TS-01088 as written.** It passes when "the session directory path" is read as
   `projects/<key>/sessions/`:
   - The start resolves the storage directory and creates nothing, and the init message follows.
   - The first turn's setup creates `projects/<key>/` and `project.json`. It fails on `sessions/`,
     which a regular file occupies, and ends the turn with `error_during_execution`,
     `turn_setup_failed`, an errors list naming the path, and no request
     (`storage-layout.md:28-32`; C001-REQ-0145,
     `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:384`). That is the
     Then (`CAP-01-query-api-and-agent-loop/acceptance.md:1130-1131`).
   - The two other readings give no determinate result (CR-65).
   - C001-TS-01089, a failure after request 1, is unaffected.
3. **ERR-STO-001.**
   - **Same cases everywhere:**
     - the cases are an unresolvable storage directory at the start of a persisted session, and,
       for a resumed session or a continued one that found its transcript, not forked, a lock-file
       failure other than a held lock or a failed append of the interrupted-call result;
     - they are stated identically in `errors.md:47`, `oxigent-api.md:245`,
       `storage-layout.md:20-23, 34-42, 112-114`, the rationales of C001-REQ-0901 and 0917
       (`CAP-09-sessions/requirements.md:25, 165`), `state-machines.md:249`, `architecture.md:194,
       422-429`, `sequences/resume.md:13-15, 36-43, 54-59` and `sequences/session-start.md:66-70`.
   - **Lock release and the split from ERR-SES-002:**
     - The release of a lock already taken is stated in `storage-layout.md:37-38`,
       `state-machines.md:249` and `resume.md:57`, and C001-TS-0946 checks it.
     - The split from ERR-SES-002 ("for a reason other than a lock held elsewhere") is the same in
       every place.
   - **Open:** CR-64 (path, lookup, order, scenario, registers) and CR-63 (the "persisted"
     qualifier of the state-machine row).
4. **C001-TS-0946 on Linux, macOS and Windows.** It can be tested on all three; not a finding.
   - **Rows 1 and 2:** an empty directory sits at the lock path.
     - The lock file is opened with create ("open or create", `resume.md:36`, with the mode set
       through `OpenOptions`, `storage-layout.md:65-66`), which needs write access.
     - Opening a directory for writing fails on all three systems before `try_lock`, so the error
       is not `WouldBlock` and not session-in-use.
     - An open for reading only would lock the directory on Linux and macOS; the "open or create"
       wording excludes it.
   - **Rows 3 and 4:**
     - The read-only attribute refuses a write handle to every Windows user, administrators
       included; mode 0400 refuses it to a non-root user on Linux and macOS.
     - The transcript stays readable, so the failure falls on the append (`resume.md:54-59`).
     - The rows state "(test not run as root)". A run as root fails them instead of skipping them,
       which the test plan can handle; the CI runners of C001-DOD-009 run as a non-root user.
   - **The "after" column can be observed:**
     - The directory survives.
     - The test's own `try_lock`, taken while the failed stream is alive, is meaningful because
       locks are per open file (`storage-layout.md:110-111`).
   - **The other Thens can be observed:** the first and only item (`oxigent-api.md:233-235`),
     0 requests, the byte-identical copy and no new transcript.
   - **Coverage:** the four error cells
     (`CAP-09-sessions/acceptance.md:599, 603, 609, 611`) fit. In the C001-REQ-0919 row the
     scenario marks the boundary between session-in-use and a storage failure on the same file.
5. **The init message before the transcript.**
   - C001-REQ-0902 (`CAP-09-sessions/requirements.md:32`) still holds: the ID exists at start and is
     in the init message and every result, a `turn_setup_failed` result included.
   - No scenario reads the transcript between the init message and the first turn:
     - C001-TS-0901, 0903, 0914 and the first row of 0938 run a turn first;
     - so do `CAP-10-context-compaction/acceptance.md:201` and C001-TS-0808
       (`CAP-08-settings-and-workspace-trust/acceptance.md:168-169`).
   - The window does break two things: CR-62 (kill injection) and CR-67 (a resume of an open
     session that has run no turn).
   - A Client closed before its first turn leaves no file. That fits C001-US-0901, whose outcome
     is to continue or audit a conversation (`CAP-09-sessions/stories.md:18`).
6. **"Bypass refused" without a table row.** Minor, and it existed before this revision: CR-66,
   with the same gap for an unreadable transcript.
7. **C001-TS-01099 and the CAP-01 conventions.**
   - Consistent: the conventions set "Session persistence: off." for every scenario unless it says
     otherwise (`CAP-01-query-api-and-agent-loop/acceptance.md:14, 29`). The new Given restates
     that.
   - CR-68 (info) records that D-018 rested on the opposite reading.
8. **The C001-TS-0946 mapping in the test plan.** Consistent:
   - row C001-TC-070 (`20-plan/60-test-plan.md:178`);
   - the §12 paragraph and row (`:1427-1431, 1457`);
   - 972 and 955 scenarios (`:10, 34`); C001-M-07 at 972 (`:468`).
   - Open for the G3 revision, as the plan says: no task lists C001-TS-0946 in `verified_by`, and
     the D-016 moves are not made yet.

### CR-61 — C001-IF-010 §1 retries the creation of a new session's files at every later turn, which C001-REQ-0901, the turn state machine, the query sequence and the architecture limit to the first turn; the content of a transcript created at a later turn is undefined
- **Severity:** major
- **Refs:** C001-REQ-0901, C001-IF-010, C001-REQ-0903, C001-REQ-0145, C001-COMP-007, C001-TS-01088
- **Evidence:**
  - "The session stays open; the setup of each later turn tries again until the files exist." — `10-spec/50-interfaces/storage-layout.md:32-33`
  - "WHEN the setup of the first turn of a new session starts and transcript persistence is not switched off, THE runtime SHALL create, before that turn's first model request, a transcript in session storage …" — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:24`
  - "at the first turn of a new session with transcript persistence on, create the missing directories of its transcript path, take its session lock, then create its transcript" — `10-spec/40-domain/state-machines.md:48`
  - "opt first turn of a new persisted session" — `10-spec/60-architecture/sequences/query-tool-permission.md:38`; "at the first turn of a new persisted session, project directory, `sessions/`, session lock and transcript created" — `10-spec/60-architecture/architecture.md:191`
  - "WHEN the runtime completes a user message, an assistant message, a tool result or a compaction summary of a persisted session, THE runtime SHALL append it to the session transcript before it sends the next model request or ends the turn." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:40`
  - P-01's answer names the first turn only: "the transcript and its sessions directory are created at the first turn's setup, so a failure there is a turn_setup_failed result" — `10-spec/questions-log.md:768`. §6.2 records the lock as the architect's choice and no retry: "Taken by the architect in the same revision: a new session, a fork's new session included, takes its session lock in that step" — `10-spec/60-architecture/architecture.md:422-423`
  - Wording points of the same flow:
    - "`projects/<key>/` with `project.json` when they do not exist yet (§3), `sessions/`, the session lock (§5), then the transcript" — `storage-layout.md:28-29`, against the state-machine row above, which names no `project.json`;
    - "gets its session ID at start (C001-REQ-0902) but creates nothing in the storage directory there" — `storage-layout.md:26`, against "add path and trusted_at to trust.json (lock, atomic replace)" at start — `10-spec/60-architecture/sequences/session-start.md:48`;
    - "| Opening | start | fork | Idle | New ID; copy records written so far; original untouched, its lock not taken; …" — `state-machines.md:251`.
- **Why it matters:**
  - **Two readings at turn 2.** A Client session whose first turn fails here then sends turn 2.
    C001-IF-010 creates the files in turn 2's setup. The turn state machine, the transition table
    of the turn, does not, and C001-REQ-0901 speaks of "the first turn". An implementer who
    follows the state machine leaves turn 2 without a transcript, so its appends have no file; one
    who follows C001-IF-010 creates it.
  - **Undefined content.** When the files are created at turn N > 1, nothing says whether the
    transcript records the prompts of the earlier failed turns. C001-REQ-0903 asks to append them
    "before … ends the turn", which could not happen. A later resume restores whatever the
    transcript holds (C001-REQ-0912), so this content decides the history that a resumed session
    sends.
  - **Untested and unrecorded.** No scenario covers the retry, and it is neither P-01's answer nor a
    decision recorded in §6.2.
  - **Wording:**
    - "creates nothing in the storage directory" is wider than meant ("session storage", as
      `session-start.md:18` says, is right);
    - the fork row does not say that the copy is written at the first turn's setup, as
      C001-IF-010 §4 now does (`storage-layout.md:96-101`);
    - the sequence reloads the permission rules before it creates the files
      (`query-tool-permission.md:37-38`), and the state machine creates them first (Idle →
      SettingUp effect, `state-machines.md:48`, before the reload of `:52`).
  - Major: an interface rule that the requirement and the transition table contradict, with an
    undefined result that a resume reads.
- **Suggested fix:**
  - Keep the retry and state it in every place:
    - in the rationale of C001-REQ-0901: "the setup of each later turn tries again while the files
      do not exist";
    - in the state-machine §1 row: "at the first turn of a new persisted session, and at each later
      turn while its files do not exist, create `projects/<key>/` with `project.json` and
      `sessions/`, take its session lock, then create its transcript";
    - in the note of `query-tool-permission.md`;
    - in §6.2, as an architect decision with its alternative (every later turn fails without
      trying).
  - In C001-IF-010 §1, define the content of a late transcript. Either it starts with
    `session_start` and `system_prompt` and holds the records from that turn on, so the prompts of
    the earlier failed turns are not recorded; or those prompts are recorded first, in order. Pick
    one.
  - Add a scenario under C001-AC-0145.1 or C001-AC-0901.1: in a Client session `sessions/` is
    occupied by a regular file and turn 1 ends with `turn_setup_failed`; the test removes the file;
    turn 2 succeeds; the transcript holds exactly the records chosen above.
  - Wording fixes:
    - write "creates none of its session files there" in C001-IF-010 §1;
    - add `project.json` to the §1 row;
    - end the fork row's effect with "the copy is written at the first turn's setup (§1)";
    - state the order of the reload and the creation in one place.
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status"); follow-ups CR-69 and CR-70

### CR-62 — C001-NFR-008 and C001-TS-0906 require every resume after a kill at a random point to succeed, while a kill between the init message and the first turn's setup now leaves no transcript to resume
- **Severity:** major
- **Refs:** C001-NFR-008, C001-TS-0906, C001-REQ-0901, C001-REQ-0918, C001-DOD-023
- **Evidence:**
  - "The session ID exists from the start, so the init message reports it (C001-REQ-0902) before the transcript exists." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:25`
  - "IF the process is killed while a session runs, THEN THE runtime SHALL resume that session with every transcript record whose write completed before the kill, within the threshold." — `10-spec/30-nfr/nfr.md:104`; metric "share of kill-injection runs in which resuming the session succeeds without error" (`:105`); threshold "100 % of runs." (`:106`); method "the parent kills it … at a random point; the test then resumes the session" (`:107`)
  - "When the parent kills the child at a random point and then resumes the session, 200 times per platform" / "Then every resume succeeds without an error" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:76-77`; the child "reports to the parent each transcript record whose append has returned" (`:17-18`)
  - "IF the session ID of the resume option is not a UUID or matches no transcript in session storage, THEN THE SDK SHALL fail the query with a typed session-not-found error before the first model request." — `CAP-09-sessions/requirements.md:172`
  - Before the revision the step "new session ID, take session lock, append session_start" preceded the init message (removed, `git diff` of `sequences/session-start.md`). Now "session ID, no file created before the first turn's setup" precedes it (`10-spec/60-architecture/sequences/session-start.md:71-74`).
  - "The kill-injection test of C001-NFR-008 resumes the session with every completed record in 200 of 200 runs per platform on Linux, macOS and Windows" — `10-spec/70-dod.md:71`
- **Why it matters:**
  - **The new window.** The session runs from its init message on. A kill after that message and
    before the first turn's setup leaves no transcript:
    - a parent that took the ID from the init message gets session-not-found
      (C001-REQ-0918);
    - a parent that waits for a reported record has no ID to resume.
    - Either way "every resume succeeds without an error" is not met.
  - **Effect on the test.** A correct implementation then fails the 100 % threshold and
    C001-DOD-023 whenever a seeded random point falls in this window. The test plan keeps a
    failing seed as a regression case (`20-plan/60-test-plan.md:253`). C001-TS-0906 runs a
    5-turn Client session, where the window lasts until the first `send`.
  - **New with this revision.** Before it, the ID became known with the init message, after
    `session_start` was on disk.
  - Major: an NFR whose method a correct implementation can fail (N4).
- **Suggested fix:**
  - In the Method of C001-NFR-008, and in a note below C001-TS-0906 (its text stays unchanged, as
    Q-sessionscenarios-01 says), limit the kill point to after the child has reported its first
    completed transcript record.
  - Add: "A session killed before its first turn's setup has no transcript; its resume fails with
    session-not-found (C001-REQ-0918), and no record was written to lose."
  - Alternatively keep the full range and count that outcome as a pass in the metric.
  - The method changes, not the threshold; P-01 sees it at the re-approval.
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status")

### CR-63 — Persistence off and the session lock: C001-IF-010 §5 drops the lock for every session with persistence off, citing a question that decided only a Given, while C001-REQ-0919 and the state-machine rows still apply to a resume with persistence off
- **Severity:** minor
- **Refs:** C001-IF-010, C001-REQ-0919, C001-REQ-0925, C001-TS-01099, C001-IF-001
- **Evidence:**
  - "A session whose persistence is off has no lock file (Q-unrouteddiag-01)." — `10-spec/50-interfaces/storage-layout.md:106-107`
  - Q-unrouteddiag-01: "**Answer:** D-018: C001-TS-01099's Given gains "session persistence is off"." and "Add "session persistence is off" to the Given of C001-TS-01099. The Then is unchanged." — `10-spec/questions-log.md:778, 780`
  - "IF a query resumes, without forking, a session that another query holds open in a process that is still running, THEN THE SDK SHALL fail the query with a typed session-in-use error before the first model request." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:180`
  - "WHERE transcript persistence is switched off for a query, THE runtime SHALL NOT create or append to any transcript file." — `CAP-09-sessions/requirements.md:248`; "| `persist_session(false)` | No transcript; temporary spill directory deleted at the end |" — `10-spec/50-interfaces/oxigent-api.md:587`; no `build()` check rejects `persist_session(false)` with `resume` (`oxigent-api.md:209-231`)
  - "| Opening | start | resume without fork and the session lock is held | Failed | `Error::SessionInUse` (C001-REQ-0919) |" and "| Opening | start | storage directory not resolvable; or resume or continue without fork, and the session lock file cannot be opened, created or locked …" — `10-spec/40-domain/state-machines.md:248-249`
  - These differ from "Storage failure at the start of a persisted session" — `10-spec/50-interfaces/errors.md:47` — and "persisted session, no `storage_dir` option and no home directory; resumed session, or continued session that found its transcript, neither forked" — `oxigent-api.md:245`.
- **Why it matters:**
  - **A resume with persistence off.** It is allowed and appends nothing (C001-REQ-0925).
    - Under C001-IF-010 §5 it takes no lock, so it never detects a holder.
    - C001-REQ-0919 still requires session-in-use, and state machine §5 still takes the lock for
      it.
    - The sentence was written for a new session (C001-TS-01099) but reads as covering every
      session.
    - The citation suggests that P-01 decided it.
  - **The state-machine storage row** lacks "persisted" and, for continue, "that found its
    transcript". As written, it fails a start with persistence off and no home directory, which
    `errors.md` and C001-IF-001 §3 do not do, and it gives a continue that found nothing a lock
    at start.
  - Minor: an option combination that no scenario uses.
- **Suggested fix:**
  - Write "A new session whose persistence is off creates no lock file (C001-REQ-0925)".
  - State that a resume with persistence off takes the lock like a persisted one. The lock file is
    no transcript file, so C001-REQ-0925 allows it, and C001-REQ-0919 keeps its statement.
  - In the state-machine storage row write "persisted session whose storage directory is not
    resolvable; or a persisted resume, or a persisted continue that found its transcript, without
    fork, …".
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status")

### CR-64 — ERR-STO-001: an unresolvable storage directory has no path for the message, the I/O failures of the lookup and the resume order are left open, and no scenario checks the case
- **Severity:** minor
- **Refs:** C001-IF-001, C001-IF-010, C001-REQ-0901, C001-REQ-0808, C001-REQ-0917, C001-REQ-0918
- **Evidence:**
  - "the storage directory cannot be resolved (no `storage_dir` option and no home directory)" with the message "`cannot use <path>: <io error>` (`<path>`: the storage directory, the lock file or the transcript)" — `10-spec/50-interfaces/errors.md:47`
  - "Storage { path: PathBuf, source: std::io::Error }," — `10-spec/50-interfaces/oxigent-api.md:691`
  - "A resumed session, or a continued session that found a transcript, neither forked, keeps its start steps: the lookup of §4, the session lock of §5 and the transcript append of the interrupted-call result (C001-REQ-0917) run at start. An I/O failure in these steps fails the start with `Error::Storage` (ERR-STO-001) naming the file, …" — `10-spec/50-interfaces/storage-layout.md:34-37`. The list after the colon (`:38-40`), `errors.md:47`, `oxigent-api.md:245` and `state-machines.md:249` name only the lock and the append.
  - "| Resolving | start | `resume` ID not a UUID or no transcript in any project | Failed | `Error::SessionNotFound` (C001-REQ-0918, C001-REQ-0920) |" — `10-spec/40-domain/state-machines.md:244`, a row before the Opening row "storage directory not resolvable" (`:249`). The lookup is the first step of a resume (`10-spec/60-architecture/sequences/resume.md:30-35`).
  - A search of `10-spec/` for "no home" and "home directory missing" finds only `errors.md`, `oxigent-api.md`, `storage-layout.md` and `session-start.md`; no acceptance file has a scenario for the case.
  - The C001-IF-010 register row lists "REQ-0145, …, REQ-0901, REQ-0904, …, REQ-0918, REQ-0919, …" without C001-REQ-0917 (`10-spec/50-interfaces/README.md:21`), and so does the C001-IF-001 row (`:12`). Both interfaces now cite C001-REQ-0917 (`storage-layout.md:36`, `oxigent-api.md:245`).
- **Why it matters:**
  - **No path and no I/O error.** With no home directory there is neither a storage-directory
    path nor an I/O error. The variant needs both and the message names `<path>`, so each
    implementation invents its own text for the one start error that a new session can still
    get.
  - **The lookup.** "An I/O failure in these steps" includes the lookup. An unreadable
    `projects/` directory is `Error::Storage` by C001-IF-010 §1 and session-not-found by every
    list.
  - **The order.** A resume or a continue with no storage directory meets the Resolving row first
    and gets session-not-found. C001-IF-001 §3 gives `Error::Storage` to every persisted session
    in that case.
  - **No scenario.** None checks the message.
  - **Registers.** The rows miss a cited requirement, as CR-54 found for another row.
  - Minor: a rare start condition. The main resume cases agree in every place (check 3).
- **Suggested fix:**
  - In `errors.md`, give the text for an unresolvable directory, for example `cannot use
    ~/.oxigent: no home directory`, with `path` the unexpanded default and `source` an `io::Error`
    of kind `NotFound`.
  - In C001-IF-010 §1, either drop "the lookup of §4" from the steps whose I/O failure is
    `Error::Storage`, or add the lookup to `errors.md`, C001-IF-001 §3 and the state-machine row.
  - Say that the storage directory is resolved before the lookup, so that a resume or a continue
    without one fails with `Error::Storage`, and move that guard to a Resolving row.
  - Add a module-level scenario (`@unit`, as CAP-02 and CAP-06 define it) for the unresolvable
    directory, or a coverage note saying why none runs at the boundary.
  - Add C001-REQ-0917 to the C001-IF-001 and C001-IF-010 register rows.
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status"); follow-up CR-72

### CR-65 — C001-TS-01088 passes under one reading of "the session directory path", which is defined nowhere, and the C001-REQ-0901 error cell does not point to it
- **Severity:** minor
- **Refs:** C001-TS-01088, C001-AC-0145.1, C001-REQ-0901, C001-AC-0901.1, C001-IF-010
- **Evidence:**
  - "Given session persistence is on and the session directory path is occupied by a regular file" / "And its errors list names the session directory path and the mock model client received no request" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1128, 1131`. "Session directory" is in no glossary entry and no interface (search of `10-spec/`).
  - "Credential: an API key set in the options. Working directory: an existing empty temporary directory. Session persistence: off." — `CAP-01-query-api-and-agent-loop/acceptance.md:28-29`; the conventions set no storage directory.
  - "When it names another path, the runtime tries `<key>-1`, `<key>-2`, … and uses the first directory whose `project.json` matches or that does not exist." — `10-spec/50-interfaces/storage-layout.md:77-79`
  - "| C001-REQ-0901 | TS-0901 | n/a | n/a | n/a | n/a | TS-0902 | n/a |" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:592`; "**error:** the requirement defines no failure of its own" — `:627`. The rationale now says "A failure to create the transcript or a directory of its path is a failure before the turn's first model request, which C001-REQ-0145 reports with terminal reason `turn_setup_failed` (C001-TS-01088)" — `CAP-09-sessions/requirements.md:25`
  - "C001-TS-01088 stays as written." — `10-spec/questions-log.md:771`
- **Why it matters:**
  - **Three readings.**
    - Read as `projects/<key>/sessions/`, the scenario passes (check 2).
    - Read as `projects/<key>/`, a regular file there may count as a collision and move the
      session to `<key>-1`, so the turn succeeds.
    - Read as the storage directory, the settings loaded at start meet the file first, and
      whether that fails the start is not stated.
    - A test written from the scenario alone can pick a reading that a correct implementation
      fails.
  - **Location.** The conventions set no storage directory, so the scenario does not say where
    its files go with persistence on.
  - **Coverage cell.** The C001-REQ-0901 error cell says the requirement has no failure, while its
    rationale names one and its scenario.
  - Minor: P-01 kept the scenario text, and a note settles it.
- **Suggested fix:**
  - Below C001-TS-01088, outside the gherkin block so that the scenario stays as written: "The
    session directory is `projects/<key>/sessions/` of C001-IF-010 §2, under a temporary storage
    directory set with the storage-directory option."
  - In the C001-REQ-0901 coverage row, write "TS-01088 (C001-REQ-0145)" in the error cell, or give
    the n/a the reason "a creation failure is reported by C001-REQ-0145 (TS-01088)".
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status")

### CR-66 — Session state machine §5: the diagram's "bypass refused" start failure has no table row, and a transcript that cannot be read has neither a label nor a row
- **Severity:** minor
- **Refs:** C001-REQ-0708, C001-IF-001, C001-REQ-0911, C001-NFR-009, C001-COMP-003
- **Evidence:**
  - "Opening --> Failed : session in use, recorded directory missing, missing credential, invalid ANTHROPIC_BASE_URL, bypass refused, storage error" — `10-spec/40-domain/state-machines.md:226`. The Opening → Failed rows are `:248-250, 253-254`; none gives `Error::BypassNotAllowed`.
  - "| `bypassPermissions` with effective user ID 0 | `Error::BypassNotAllowed`, ERR-PERM-002 | C001-REQ-0708 |" — `10-spec/50-interfaces/oxigent-api.md:246`, among the checks that "run when the session starts" (`:233-235`)
  - "| ERR-SES-004 | Transcript of the session to resume or fork cannot be read (`TranscriptUnreadable`) | …" — `10-spec/50-interfaces/errors.md:46`. It is in neither the diagram (`state-machines.md:224-226`), the table, nor the start checks of C001-IF-001 §3 (`oxigent-api.md:237-246`).
- **Why it matters:**
  - D2 asks for a complete transition table. A reader who works from the table misses one start
    failure that the diagram and C001-IF-001 §3 name, and one that only `errors.md` names.
  - Both gaps existed before this revision; the revision added the storage row next to them. The
    behaviour is specified in C001-REQ-0708, C001-IF-001 §3 and `errors.md`, so nothing is
    undecided.
  - Minor.
- **Suggested fix:**
  - Add the row "| Opening | start | permission mode `bypassPermissions` and effective user ID 0 |
    Failed | `Error::BypassNotAllowed { RunningAsRoot }`, ERR-PERM-002 (C001-REQ-0708) |".
  - Add "transcript unreadable" to the Opening → Failed label.
  - Add the row "| Opening | start | resume, continue or fork; the transcript cannot be read |
    Failed | `Error::TranscriptUnreadable`, ERR-SES-004 (C001-REQ-0911, C001-NFR-009) |" and the
    same check to C001-IF-001 §3.
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status"); the start failure of C001-REQ-0239 is CR-71

### CR-67 — C001-REQ-0918 and C001-REQ-0919 now both apply to a resume of a session that is open but has run no turn
- **Severity:** minor
- **Refs:** C001-REQ-0918, C001-REQ-0919, C001-REQ-0924, C001-REQ-0901, C001-IF-010
- **Evidence:**
  - "IF the session ID of the resume option is not a UUID or matches no transcript in session storage, THEN THE SDK SHALL fail the query with a typed session-not-found error before the first model request." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:172`
  - "IF a query resumes, without forking, a session that another query holds open in a process that is still running, THEN THE SDK SHALL fail the query with a typed session-in-use error before the first model request." — `:180`
  - "WHEN a query forks a session that another query or process holds open, THE runtime SHALL fork it from the transcript records written up to that moment." — `:238`
  - "The session ID exists from the start, so the init message reports it (C001-REQ-0902) before the transcript exists." — `:25`
  - "no other query can resume or continue the session before its transcript exists, so a lock taken at start would protect nothing" — `10-spec/50-interfaces/storage-layout.md:117-119`
  - "| ERR-SES-001 | … | `session <id> not found` / `no session to continue in <dir>` | Check the ID or start a new session |" — `10-spec/50-interfaces/errors.md:43`
- **Why it matters:**
  - **Two requirements, two errors.** A Client that has received its init message holds its
    session open; until its first turn's setup the ID matches no transcript.
    - A resume of that ID meets both statements: C001-REQ-0918 gives session-not-found,
      C001-REQ-0919 session-in-use.
    - The state machine settles it by order (Resolving before Opening,
      `state-machines.md:244, 248`), and C001-IF-010 §5 intends that order, but neither
      requirement says so.
    - A fork of it (C001-REQ-0924) has zero records and also fails as not found.
  - **The message.** The application gets "session <id> not found" for an ID that a live session
    reported, with the fix "Check the ID".
  - **New with this revision.** Before it, the transcript existed before the init message, so
    only C001-REQ-0919 applied.
  - Minor: rare; both outcomes are typed errors before any request, and nothing is lost.
- **Suggested fix:**
  - Add to the rationales of C001-REQ-0919 and C001-REQ-0924: "A session that has not yet run the
    setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown
    (C001-REQ-0918; C001-IF-010 §5)."
  - Optionally add to the ERR-SES-001 fix: "or wait until the session has run its first turn".
- **Status:** resolved at the 2026-12-03 fix verification (table "Fix verification of CR-61 to CR-68 — status")

### CR-68 — C001-TS-01099's new Given restates the CAP-01 test convention, which D-018 and Q-unrouteddiag-01 read as "on by default"
- **Severity:** info
- **Refs:** C001-TS-01099, C001-AC-0152.1, C001-REQ-0152, C001-DOD-001
- **Evidence:**
  - "**Test conventions** (apply to every scenario unless the scenario says otherwise):" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:14`; "Session persistence: off." — `:29`
  - "And session persistence is off" — `:1261`
  - D-018: "its Given leaves session persistence at its default (on, C001-REQ-0901)" — `change.md:33`; Q-unrouteddiag-01: "given that session persistence is on by default" — `10-spec/questions-log.md:774`
- **Why it matters:**
  - The Given agrees with the convention (check 7), so the change is harmless, and P-01 asked for
    it.
  - The defect shows that the test of C001-T-067 ran a CAP-01 scenario with persistence on,
    against the convention. Other CAP-01 scenarios rely on the same convention. A lone explicit
    Given can suggest that they run with persistence on.
  - Info: no spec defect.
- **Suggested fix:**
  - None needed in the spec.
  - At the plan revision, make the CAP-01 test harness of C001-T-067 default to persistence off,
    as the conventions say.
  - Optionally end the new Given with "(as the test conventions set)".
- **Status:** open; no spec change needed, carried to the 20-plan revision (2026-12-03 fix verification)

### Rubric (D-016 to D-018 set)
The rows apply to the reviewed set only. No story changed; the story rows apply to the linked
stories. The plan and ideation-readiness rubrics do not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-61 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-61, CR-64 |
| requirements | R7 Consistent | CR-62, CR-63, CR-67 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | CR-62 |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-65 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-61, CR-64 |
| acceptance | A5 `n/a` cells justified | CR-65 |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no entity or invariant changed (`40-domain/domain-model.md` is not in the diff) |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | CR-61, CR-63, CR-66 |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-63, CR-64 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-61 |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S4:** TR-01 is at 100 %. C001-US-0901 lists C001-REQ-0901 to 0907, and C001-US-0903 lists
  C001-REQ-0917 to 0919 (`CAP-09-sessions/stories.md:23, 43`).
- **R1, R4, R10, R12:** C001-REQ-0901 has one SHALL and one outcome: a transcript with the missing
  directories of its path, verified together. It keeps the event-driven form of its earlier
  statement and the named UUID format, and it is Must like C001-US-0901 (`stories.md:20`). The
  statements of C001-REQ-0145 and 0917 are unchanged; their rationales only add references.
- **R2:** the new timing is observable. C001-TS-01088 shows the failure as a result with no request,
  which creation at start could not give; C001-TS-0901 and 0902 show the file.
- **R5, R8, R9:** the statement names a transcript and its directories, not a component. The order
  uses only files of C001-IF-010 §2. The change cites Q-transcriptcreate-01 and
  Q-resumestorage-01.
- **N1 to N3, N5:** C001-NFR-008 is unchanged: reliability / recoverability, a share of runs,
  100 %, C001-DOD-023 (`30-nfr/nfr.md:103-110`).
- **A1, A3:** TR-02 and TR-03 are at 100 %, and each row of C001-TS-0946 checks one start failure.
- **D4:** C001-COMP-007 states the new timing (`architecture.md:101`) and realizes C001-REQ-0901,
  0917 and C001-NFR-008.
- **O1 to O3, X1:**
  - TR-05 is at 100 %.
  - C001-DOD-009 asks for a test report on three platforms (`70-dod.md:57`), which fits
    C001-TS-0946 (check 4); C001-DOD-001 covers C001-TS-01088 and 01099.
  - The index counts equal the trace and are dated from this revision (`00-index.md:66, 93, 107`).

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-61, CR-64, CR-66 |
| Consistency | CR-61, CR-63, CR-64, CR-66, CR-67, CR-68 |
| Ambiguity | CR-61, CR-65 |
| Testability | CR-62, CR-65 |
| Traceability | CR-64 |

### Why no further findings
- **Stories.** No story text changed (`git diff`). C001-US-0901's "every session saved" still holds
  for a session that runs a turn; a session closed before its first turn has no conversation to
  continue or audit. C001-US-0109 and C001-US-0111 keep C001-REQ-0145 and C001-REQ-0152.
- **Requirements.**
  - C001-REQ-0901 read against C001-REQ-0902, 0903, 0908, 0909, 0911, 0921, 0924 and 0925 gives
    only the conflicts of CR-61, CR-63 and CR-67.
  - The rationale of C001-REQ-0917 matches C001-IF-010 §1 and the resume sequence.
  - The rationale of C001-REQ-0145 now lists both setup failures that the state machine names.
- **NFRs.** Only C001-NFR-008 is linked. Its category, metric, threshold and DoD item stand; its
  method is CR-62.
- **Acceptance.**
  - C001-TS-0946 is concrete and can be tested on three platforms (check 4), and its four
    coverage cells fit.
  - The new Given of C001-TS-01099 is consistent (check 7).
  - The scenarios that read a new transcript all run a turn first (check 5).
  - The gaps are CR-61, CR-64 and CR-65.
- **Domain, interfaces, architecture.** Checks 1 and 3 list the places that agree; the
  disagreements are CR-61, CR-63, CR-64 and CR-66. The sequences match C001-IF-010, and the
  register row of C001-IF-010 gained C001-REQ-0145 and 0901.
- **DoD and index.** The index counts equal `sdd trace 001`. C001-DOD-009 and 001 cover the changed
  scenarios. C001-DOD-023 is affected only through CR-62.

### G2 readiness (D-016 to D-018)
**Not ready for the re-approval until CR-61 and CR-62 are fixed.** No blocker is open; these two
majors are.

- **Before the re-approval:**
  - CR-61: the architect (C001-IF-010 §1, state machine §1 and §5, the rationale of C001-REQ-0901,
    the sequence note, §6.2) and the test designer (one scenario).
  - CR-62: the spec writer (the method of C001-NFR-008) and the test designer (a note under
    C001-TS-0906).
  - CR-63 to CR-67 are small edits for the same pass; CR-68 needs no spec change.
  - None needs a question to P-01.
- **At the re-approval, P-01 sees:**
  - a new session creates nothing in session storage until its first turn's setup; a session
    closed before that leaves no transcript, and its ID cannot be resumed (CR-62, CR-67);
  - a failure to create these files is a `turn_setup_failed` result, while the start I/O failures
    of a resumed or continued session are `Error::Storage` (Q-transcriptcreate-01,
    Q-resumestorage-01);
  - the narrowed kill-injection method of C001-NFR-008 (CR-62), and the retry and content rule of
    CR-61 once settled.
- **For the plan revision:**
  - the D-016 moves;
  - C001-TS-0946 in the `verified_by` of C001-T-069;
  - the CAP-01 harness default of persistence off (CR-68).
- D-016 to D-018 stay open in `change.md` until G2 and G3 are approved again.
- Earlier findings keep their last recorded status; this review did not re-check them.

### Fix verification of CR-61 to CR-68 (2026-12-03)

**Scope.** This sub-section verifies the fixes for CR-61 to CR-68 and reviews the text changed or
added for them, with the IDs linked to that text. The IDs added for this verification are appended
at the end of the frontmatter list, from C001-TS-0947 on; the earlier IDs of the list are
unchanged. The set comprises:
- the fixes:
  - C001-IF-010 §1, §4 and §5;
  - state machine §1: the rows Idle → SettingUp, SettingUp → Ending and SettingUp → Requesting;
  - state machine §5: the diagram labels, the Resolving storage row, and the Opening rows for
    storage, transcript unreadable, bypass refused, fork, and resume or continue;
  - in the architecture: C001-COMP-007, §3 (three flows), §4 (session lock) and §6.2 (four
    architect decisions);
  - the sequences `query-tool-permission.md`, `session-start.md` and `resume.md`;
  - the ERR-STO-001 row of `errors.md`;
  - C001-IF-001 §3 (two rows) and §10 (row "none");
  - the register rows of C001-IF-001 and C001-IF-010;
  - the rationales of C001-REQ-0901, 0145, 0917, 0919 and 0924, and the Method of C001-NFR-008;
  - the notes below C001-TS-0906 and C001-TS-01088;
  - the new C001-TS-0947 and C001-TS-0948 and the `@unit` convention of C001-CAP-09;
  - the coverage cells of C001-REQ-0901, 0908, 0911, 0917 and 0919, with their notes;
  - the index counts;
- the linked IDs read for consistency:
  - C001-REQ-0904 (`turn_end`), 0912, 0928 and 0834;
  - C001-REQ-0210 and C001-REQ-0239, with C001-TS-02021 and 02090 (the other setup and start
    failures);
  - C001-NFR-009 and C001-IF-009 (unreadable transcripts), and C001-IF-014 §2;
  - C001-DOD-009 and 023, and the `70-dod.md` preamble;
  - the C001-TS-0947 and C001-TS-0948 mapping in `20-plan/60-test-plan.md`.

Not in the set:
- The rest of 20-plan, which the G3 re-approval covers. The D-016 moves and the `verified_by` of the
  new scenarios wait for that revision, as the plan says (`20-plan/60-test-plan.md:1427-1439`).
- Every finding other than CR-61 to CR-68. Each keeps its last recorded status, CR-59 and CR-60
  included.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 974 TS mapped, 133 tasks); "open items: 4".
- `git diff` of `10-spec/` and `20-plan/60-test-plan.md`. The revision and its fixes are not
  committed separately, so I identified the fixes by comparing the text with the quotes of CR-61
  to CR-68.
- I read source code only as supporting evidence for as-built statements:
  - `crates/oxigent-core/src/session/mod.rs`: turn setup, record flush and `turn_end`;
  - `crates/oxigent-core/src/store/transcript.rs`: transcript creation;
  - `crates/oxigent-core/src/store/key.rs`: the project directory;
  - `crates/oxigent-core/src/store/dir.rs`: the storage directory.

**Limitations.**
- The Mermaid diagrams were read, not rendered.
- The behaviour of `std::env::home_dir` in check 3 comes from the critic's knowledge of the Rust
  standard library documentation (Rust 1.85 and later), not from a test run.

### Fix verification of CR-61 to CR-68 — status
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-61 | major | resolved | (a) The retry, the suggested option, is stated in every place: "The session stays open, and the setup of each later turn tries again while its files do not exist" (`10-spec/50-interfaces/storage-layout.md:37-38`); "at the first turn of a new persisted session, and at each later turn while its files do not exist" (`10-spec/40-domain/state-machines.md:48`); the rationale of C001-REQ-0901 (`10-spec/20-capabilities/CAP-09-sessions/requirements.md:25`); `sequences/query-tool-permission.md:17-21, 40`; C001-COMP-007, §3 and §4 (`10-spec/60-architecture/architecture.md:101, 191, 202`). (b) §6.2 records the retry as an architect decision with its rejected alternative, and the content rule with its own (`architecture.md:433-445`). (c) The content is defined: "its `session_start` record, for a fork the copied records (§4), then the records of that turn and of the turns after it" (`storage-layout.md:40-44`), with the effect "the turn's user message is added neither to the history nor to the transcript" (`state-machines.md:50`). (d) C001-TS-0947 checks the retry and the content (`CAP-09-sessions/acceptance.md:49-61`) and appears in the alternate and error cells (`:636`). (e) Wording: "creates none of its session files there" (`storage-layout.md:30`); `project.json` is in the §1 row; the fork row ends "the copy is written at the first turn's setup (§1)" (`state-machines.md:254`); the reload comes before the files in `state-machines.md:48`, `storage-layout.md:31`, `query-tool-permission.md:39-40` and `architecture.md:435`. Built code: check 1. New: CR-69, CR-70 |
| CR-62 | major | resolved | The Method now reads "at a random point after the child has reported its first completed transcript record", and adds "A session killed before its first turn's setup has no transcript; its resume fails with session-not-found (C001-REQ-0918), and no record was written to lose." (`10-spec/30-nfr/nfr.md:107`). The threshold is unchanged (`:106`). The note below C001-TS-0906 sits outside the gherkin block: "the random point falls after the child has reported its first completed transcript record, as the Method of C001-NFR-008 … states" (`CAP-09-sessions/acceptance.md:122-124`). C001-DOD-023 (`10-spec/70-dod.md:71`) needs no change: its runs are those of the Method |
| CR-63 | minor | resolved | "A new session whose persistence is off creates no lock file (C001-REQ-0925). A resumed session, or a continued session that found its transcript, takes the lock whether its persistence is on or off" (`storage-layout.md:125-128`). The citation of Q-unrouteddiag-01 is gone. In the state machine: the Resolving storage row reads "persisted session, new, resumed, continued or forked" (`state-machines.md:244`); the Opening storage row reads "persistence on or off: the session lock file …; or, persisted, the interrupted-call result …" (`:250`); the resume or continue row reads "Take lock, persistence on or off" (`:255`). The same holds in `errors.md:47`, `oxigent-api.md:246` and `architecture.md:202, 450-452`. C001-REQ-0919 keeps its statement |
| CR-64 | minor | resolved | (a) Message text: "storage directory not resolvable: `cannot use ~/.oxigent: no home directory` (`path`: the unexpanded default `~/.oxigent` on every platform; `source`: an `io::Error` of kind `NotFound`)" (`10-spec/50-interfaces/errors.md:47`); the same in `storage-layout.md:22-25` and `state-machines.md:244`. (b) Lookup: it is dropped from the `Error::Storage` steps ("An I/O failure in these two steps", "An I/O failure of the lookup is no storage error (§4)", `storage-layout.md:48, 53`), and §4 counts a lookup failure as no match (`:103-108`); the same in `errors.md:47`, `state-machines.md:245` and `sequences/resume.md:38`. (c) Order: the storage directory is resolved "before the settings load and the session lookup" (`storage-layout.md:20-21`), and the Resolving row comes first (`state-machines.md:244`); the same in `oxigent-api.md:246`, `sequences/session-start.md:18-19, 41-45`, `sequences/resume.md:31-35` and `architecture.md:192, 194, 446-449`. (d) C001-TS-0948, tagged `@unit`, with its note (`CAP-09-sessions/acceptance.md:64-85`), the `@unit` convention (`:23-25`) and the coverage note (`:686-687`). (e) C001-REQ-0917 is in both register rows (`10-spec/50-interfaces/README.md:12, 21`). New: CR-72 |
| CR-65 | minor | resolved | A note outside the gherkin block: "The session directory is `projects/<key>/sessions/` of C001-IF-010 §2, under a temporary storage directory set with the storage-directory option." (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1133-1134`). The error cell reads "TS-01088 (C001-REQ-0145), TS-0947, TS-0948" (`CAP-09-sessions/acceptance.md:636`), and the n/a reason points to it (`:673-676`) |
| CR-66 | minor | resolved | New row: "permission mode `bypassPermissions` would take effect and the process runs with effective user ID 0 (Linux, macOS) \| Failed \| `Error::BypassNotAllowed` with reason `RunningAsRoot`, ERR-PERM-002" (`state-machines.md:252`), worded as C001-REQ-0708 (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:86`). New row: "resume, continue that found its transcript, or fork; the transcript cannot be read, or holds an invalid line other than a cut last line or a record of an unknown kind" (`state-machines.md:251`), which is C001-IF-009's reader rule (`10-spec/50-interfaces/transcript-record.schema.json:5`). "transcript unreadable" is in the label (`state-machines.md:226`), and C001-IF-001 §3 has the row (`oxigent-api.md:245`). New: CR-71 |
| CR-67 | minor | resolved | "A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown (C001-REQ-0918; C001-IF-010 §5)." is in the rationales of C001-REQ-0919 and C001-REQ-0924 (`CAP-09-sessions/requirements.md:181, 239`). The optional ERR-SES-001 fix text was not taken and is not needed |
| CR-68 | info | open; carried to the 20-plan revision | No spec change, as the finding suggested. The CAP-01 harness default of C001-T-067 belongs to the 20-plan revision |

### Fix verification of CR-61 to CR-68 — summary
Open in the reviewed set after this verification:

| blocker | major | minor | info |
|---|---|---|---|
| 0 | 0 | 4 | 1 |

- CR-61 to CR-67 are resolved. CR-68 (info) needs no spec change and moves to the 20-plan
  revision.
- New, all minor: CR-69 (architect, spec writer), CR-70 (architect), CR-71 (architect) and CR-72
  (spec writer).
- Nothing for P-01 to decide before the re-approval.

### Fix verification of CR-61 to CR-68 — brief-specific checks
1. **CR-61 against the built code.** The new content rule matches the built code for the cases
   that CR-61 is about.
   - **Retry:** each turn's setup calls `transcript.open()` after the turn-start hook. The
     transcript counts as created only once that call succeeds
     (`crates/oxigent-core/src/session/mod.rs:475-483`;
     `crates/oxigent-core/src/store/transcript.rs:132-145`), so a later turn tries again.
   - **History:** when the hook (key helper, settings reload) or the creation fails, the turn skips
     the code that saves the prompt and adds it to the history (`session/mod.rs:484-511`).
   - **Order:** the hook runs before the creation, as "after the turn-start settings reload" says
     (`storage-layout.md:31`).
   - **`turn_end`:** the built code writes none while no transcript exists
     (`session/mod.rs:916-921`), which C001-TS-0947 expects. C001-REQ-0904 and the Ending row do
     not say so (CR-69).
   - **Not matched:** the rule now also covers a failed append of the prompt before the first
     request, and there the built code keeps the prompt in the history
     (`session/mod.rs:507-511, 583-586`; CR-70).
2. **C001-TS-0947 as written.** It can be tested on Linux, macOS and Windows.
   - **Setup:** the test creates `projects/<key>/` and a regular file at `sessions/`. A project
     directory without `project.json` is no collision: the collision rule applies "When it names
     another path" (`storage-layout.md:90-92`), and §1 creates `project.json` "when they do not
     exist yet" (`:33`). The built code claims such a directory
     (`crates/oxigent-core/src/store/key.rs:90-121`), so turn 1 fails at `sessions/` as the Given
     needs.
   - **Thens:** all observable: one transcript named by the init message's ID, its record list, no
     "first" in any record, and 1 request without "first" (`CAP-09-sessions/acceptance.md:56-60`).
     The record list fits the creation step, which writes `session_start` and `system_prompt`
     (`sequences/session-start.md:19-22`; `sequences/query-tool-permission.md:42`).
   - **Not shown:** it fails at `sessions/`, before the lock, so no scenario shows the state after
     a failure that comes once the lock is taken (CR-69).
3. **C001-TS-0948 and its note.**
   - **The note:** accurate for the CI runners of C001-DOD-009. `std::env::home_dir` reads `HOME`
     and then the user database on Linux and macOS, and `USERPROFILE` and then the profile
     directory on Windows. Only a user ID with no user-database entry reaches the case, and no CI
     runner has one.
   - **The outcome text:** it agrees with `errors.md:47` and with the built resolver,
     `io::Error::new(io::ErrorKind::NotFound, "no home directory")`
     (`crates/oxigent-core/src/store/dir.rs:22-28`).
   - **The seam:** the built resolver calls `std::env::home_dir` directly, so the injected resolver
     of the Given is a seam that the plan revision has to provide. This is not a spec finding:
     the `@unit` scenarios of CAP-02 and CAP-06 name their seams the same way.
   - **The convention:** `@unit` is defined as in CAP-02 (`CAP-09-sessions/acceptance.md:23-25`).
     The `70-dod.md` preamble does not name C001-CAP-09 (CR-72).
4. **ERR-STO-001 after the fixes.** These places now give the same cases, the same order and the
   same lookup exclusion:
   - `errors.md:47` and `oxigent-api.md:246`;
   - `storage-layout.md:20-27, 45-55, 103-108, 133-143`;
   - `state-machines.md:244, 245, 250`;
   - `sequences/session-start.md:41-45` and `sequences/resume.md:31-35, 38, 42-49, 61-65`;
   - `architecture.md:192, 194, 446-449`.

   The CLI exit code of the start failure (3, `sequences/session-start.md:44`) matches the
   "storage failure" row of C001-IF-004 (`10-spec/50-interfaces/oxigent-cli.md:289`).
5. **Index counts.**
   - TS 974 and CAP-09 48 (`10-spec/00-index.md:66, 107`) equal `sdd trace 001` and the 48
     scenario headings of the CAP-09 acceptance file.
   - The note dates the counts from this fix pass (`:93`).
   - The other counts are unchanged and equal the trace.
6. **Test-plan mapping of C001-TS-0947 and C001-TS-0948.** Consistent:
   - C001-TC-068 lists both, with C001-TS-0948 at module level (`20-plan/60-test-plan.md:176`);
   - the unit row says that C001-TS-0948 adds no test case (`:28`);
   - the §12 paragraph and row (`:1433-1439, 1466`);
   - 974 and 957 scenarios (`:10, 34`), and C001-M-07 at 974 (`:468`).

   Left for the G3 revision:
   - No task lists the two scenarios in `verified_by`.
   - The resume variant of C001-TS-0948 runs the start of a resume, which C001-T-069 builds. Its
     place in C001-T-067's test case holds only if C001-T-067 resolves the storage directory
     before any resume step.
   - The kill points of C001-TC-096 ("seeded random points", `:253`) must follow the narrowed
     Method.

### CR-69 — The retry leaves two states undefined: the `turn_end` record of a turn that has no transcript, and a session lock taken before a failed transcript creation
- **Severity:** minor
- **Refs:** C001-REQ-0904, C001-IF-010, C001-TS-0947, C001-REQ-0901, C001-REQ-0145
- **Evidence:**
  - "WHEN a turn of a persisted session ends, THE runtime SHALL record in the transcript the primary working directory, the model, the permission mode and the cumulative usage and cost totals of the session." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:48`; "| Ending | — | — | Idle | Error tool result for every unanswered call (C001-REQ-0138); transcript `turn_end` record (C001-REQ-0904); …" — `10-spec/40-domain/state-machines.md:74`
  - "then the records of that turn and of the turns after it. A turn that ends with `turn_setup_failed` adds its user message neither to the history nor to the transcript (C001-SPEC-STATES §1), so nothing of the earlier turns is recorded." — `10-spec/50-interfaces/storage-layout.md:42-44`; "And that transcript starts with its `session_start` record, followed only by the records of turn 2" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:58`
  - "`projects/<key>/` with `project.json` when they do not exist yet (§3), `sessions/`, the session lock (§5), then the transcript" — `storage-layout.md:33-34`; "The session stays open, and the setup of each later turn tries again while its files do not exist" — `:37-38`; "A failure to create or lock the file there ends the turn with `turn_setup_failed`, as a transcript failure does (§1)." — `:142-143`; "Locks are per open file, so two queries of one process also exclude each other." — `:131-132`
  - At start, by contrast: "a lock already taken is released (Q-resumestorage-01)" — `storage-layout.md:49-50`
  - As built (supporting evidence): `flush_records` and `save_turn_end` return `Ok(())` while the transcript has no path (`crates/oxigent-core/src/session/mod.rs:899-907, 916-921`).
- **Why it matters:**
  - **`turn_end`.** C001-REQ-0904 fires at the end of turn 1 of C001-TS-0947: the session is
    persisted, but its transcript does not exist yet. An implementer who follows the statement has
    two choices, and both are wrong:
    - keep the record and write it once the transcript exists, which C001-TS-0947 refuses;
    - treat the impossible write as a second failure of the turn, whose description can replace
      or join the path that C001-TS-01088 expects in the errors list.

    The built code needed explicit guards to do neither. The spec says so only through "nothing of
    the earlier turns is recorded".
  - **Lock after a failed creation.** When the lock is taken and the transcript then cannot be
    created, nothing says whether the session keeps the lock.
    - Suppose it keeps the lock, and a later setup opens the lock file again to "take its session
      lock". The second open file finds the lock held, so every later turn fails with
      `turn_setup_failed`.
    - That is the outcome §6.2 rejects (`10-spec/60-architecture/architecture.md:436-439`).
    - C001-TS-0947 fails at `sessions/`, before the lock, so no scenario shows this case.
  - Minor: both cases are rare, and a careful implementation avoids them.
- **Suggested fix:**
  - In the rationale of C001-REQ-0904 and in the effect of the Ending → Idle row, add: "when the
    session's transcript exists; a turn whose setup could not create it records nothing
    (C001-IF-010 §1)".
  - In C001-IF-010 §5 "When", choose one:
    - "a failure after the lock is taken releases it, and a later setup takes it again", as at
      start (Q-resumestorage-01);
    - "the session keeps the lock, and a later setup creates only the files that are missing".
  - Optionally, add a row to C001-TS-0947 with a directory at the transcript path, so that the lock
    is taken and the transcript is not created.
- **Status:** resolved at the 2026-12-03 fix verification of CR-69 to CR-72 (table "Fix verification of CR-69 to CR-72 — status"); follow-up CR-73

### CR-70 — The rule that a `turn_setup_failed` turn keeps its prompt out of the history now covers a failed append of that prompt, which the built session keeps in the history
- **Severity:** minor
- **Refs:** C001-REQ-0145, C001-REQ-0903, C001-REQ-0912, C001-IF-010, C001-COMP-003
- **Evidence:**
  - "| SettingUp | key helper failed 3 times, files of a new session not created, or another failure before the first request | — | Ending | subtype `error_during_execution`, terminal `turn_setup_failed`; the turn's user message is added neither to the history nor to the transcript (…) |" — `10-spec/40-domain/state-machines.md:50`
  - "A turn that ends with `turn_setup_failed` adds its user message neither to the history nor to the transcript (C001-SPEC-STATES §1)" — `10-spec/50-interfaces/storage-layout.md:43-44`; the same rule is in §6.2, `10-spec/60-architecture/architecture.md:441-443`
  - The prompt is appended after the setup and before the first request: "C001_COMP_003->>C001_COMP_007: append message record (origin prompt)" — `10-spec/60-architecture/sequences/query-tool-permission.md:48`. A failure of that append comes before the first request, so C001-REQ-0145 gives it `turn_setup_failed` (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:384`).
  - As built (supporting evidence): the turn saves the prompt and adds it to the history (`crates/oxigent-core/src/session/mod.rs:507-511`). A failed flush before the first request then ends the turn through `write_failure`, which gives `turn_setup_failed` when no request was sent (`:583-586, 1042-1044`). The prompt stays in the history.
- **Why it matters:**
  - **Spec and code differ for this case.** The built code follows the rule for the failures that
    CR-61 is about (check 1), but not here. As written, the spec asks C001-T-067 to take the prompt
    out of the history after a failed append. No task or decision records that code change.
  - **If the code stays as built:** the next request sends a prompt that the transcript lacks, so
    a resume restores a different history. That is the reverse of what §6.2's rejected
    alternative avoids (`architecture.md:444-445`).
  - Minor: a failed append before the first request is rare.
- **Suggested fix:** choose one:
  - keep the rule, which keeps the history and the transcript equal, and list the code change for
    C001-T-067 in the 20-plan revision;
  - or limit the row and C001-IF-010 §1 to the failures that happen before the prompt is added
    (key helper, turn-start reload, files of a new session), and state what a failed append of
    the prompt leaves in the history.
- **Status:** resolved at the 2026-12-03 fix verification of CR-69 to CR-72 (table "Fix verification of CR-69 to CR-72 — status"; rule kept, code change carried to the 20-plan revision); follow-up CR-74

### CR-71 — Start failures are still listed differently: the proxy-value start failure has no row in state machine §5 or C001-IF-001 §3, the §2 list omits three, and ERR-SES-004 omits continue
- **Severity:** minor
- **Refs:** C001-REQ-0239, C001-IF-001, C001-REQ-0911, C001-NFR-009, C001-COMP-003
- **Evidence:**
  - "Start failures (invalid prompt, missing credential, unknown or in-use session, bypass refused, invalid ANTHROPIC_BASE_URL, unsupported proxy value of C001-IF-014 §2) are its first and only item." — `10-spec/50-interfaces/oxigent-api.md:36-38`
  - "IF `HTTP_PROXY`, `HTTPS_PROXY`, `http_proxy` or `https_proxy` holds a non-empty value that is not an absolute URL with the scheme `http` or `https`, … when a query or `Client` session starts, THEN THE SDK SHALL fail the start with the proxy-value configuration error of C001-IF-014 §2 …" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:73`; ERR-CFG-021: "At session start it is a start failure (C001-IF-001 §2; the CLI app reports it as ERR-CLI-003)" — `10-spec/50-interfaces/errors.md:37`
  - "Opening --> Failed : session in use, transcript unreadable, recorded directory missing, missing credential, invalid ANTHROPIC_BASE_URL, bypass refused, storage error" — `10-spec/40-domain/state-machines.md:226`. No Opening → Failed row (`:249-253, 256-257`) and no start check of C001-IF-001 §3 (`oxigent-api.md:233-247`) gives the proxy-value failure.
  - "| ERR-SES-004 | Transcript of the session to resume or fork cannot be read (`TranscriptUnreadable`) |" — `errors.md:46`. The new rows say otherwise: "resume, continue that found its transcript, or fork; the transcript cannot be read …" — `state-machines.md:251` — and "transcript of the session to resume, continue or fork cannot be read" — `oxigent-api.md:245`
- **Why it matters:**
  - **Proxy start failure.** D2 asks for a complete transition table. The CR-66 fix added two
    missing start failures. A reader who works from §5 or from C001-IF-001 §3 still misses the
    proxy-value failure that C001-REQ-0239 requires at start.
  - **The §2 list** reads as closed and omits the storage error, the unreadable transcript and the
    missing recorded directory.
  - **The catalogue row** says that a continue never gets ERR-SES-004, which the new rows give it.
  - Minor: the behaviour is specified in C001-REQ-0239, C001-IF-014 §2 and C001-IF-009, so nothing
    is undecided. The proxy gap predates this revision; the ERR-SES-004 gap comes with the fix.
- **Suggested fix:**
  - Add the row "| Opening | start | a non-empty `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` or
    `http_proxy` of the merged environment is not an absolute http or https URL with a host |
    Failed | `Error::Config` `UnsupportedProxyValue`, ERR-CFG-021, before any model request
    (C001-REQ-0239; C001-IF-014 §2) |".
  - Add "invalid proxy value" to the Opening → Failed label, and the same check to C001-IF-001 §3.
  - In the §2 comment, refer to §3 instead of listing the failures: "Start failures
    (C001-IF-001 §3) are its first and only item".
  - In ERR-SES-004, write "resume, continue or fork".
- **Status:** resolved at the 2026-12-03 fix verification of CR-69 to CR-72 (table "Fix verification of CR-69 to CR-72 — status"); follow-up CR-75

### CR-72 — The 70-dod preamble does not name C001-CAP-09 among the capabilities with `@unit` scenarios
- **Severity:** minor
- **Refs:** C001-DOD-009, C001-TS-0948
- **Evidence:**
  - "Scenarios tagged `@unit` (C001-CAP-02, C001-CAP-06) count under their capability's item as unit tests." — `10-spec/70-dod.md:18-19`
  - "`@unit` = the scenario runs as a unit test of the internal function it names, because no end-to-end run reaches the behaviour (the note below the scenario says why), as in C001-CAP-02 and C001-CAP-06." — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:23-25`; the tag `@unit` above C001-TS-0948 — `:65-66`
  - "| C001-DOD-009 | Every acceptance scenario of C001-CAP-09 that is not tagged `@oracle` passes as an automated test in CI on Linux, macOS and Windows |" — `70-dod.md:57`. `70-dod.md` is not in the `git diff`.
- **Why it matters:**
  - The CR-58 fix made this preamble the place that names the capabilities whose `@unit` scenarios
    count as unit tests (CR-58 row of the "Fix verification of CR-56 to CR-58 — status" table).
  - The list stops at CAP-02 and CAP-06, so a reader of the DoD cannot tell that C001-TS-0948
    counts for C001-DOD-009 as a unit test.
  - Minor.
- **Suggested fix:** Write "(C001-CAP-02, C001-CAP-06, C001-CAP-09)".
- **Status:** resolved at the 2026-12-03 fix verification of CR-69 to CR-72 (table "Fix verification of CR-69 to CR-72 — status")

### Fix verification of CR-61 to CR-68 — rubric
The rows apply to the set of this verification only. The plan and ideation-readiness rubrics do not
apply to this phase. The third column repeats the table "Rubric (D-016 to D-018 set)" above.

| Rubric | Item | D-016 to D-018 review | After this verification |
|---|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision | n/a: no story changed |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision | n/a: no story changed |
| stories | S3 INVEST | n/a: no story changed in the revision | n/a: no story changed |
| stories | S4 Every story has ≥ 1 requirement | pass | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision | n/a: no story changed |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision | n/a: no story changed |
| requirements | R1 Singular outcome | pass | pass |
| requirements | R2 Testable | pass | pass |
| requirements | R3 Unambiguous | CR-61 | pass |
| requirements | R4 Correct EARS pattern | pass | pass |
| requirements | R5 Implementation-free | pass | pass |
| requirements | R6 Complete | CR-61, CR-64 | CR-69 |
| requirements | R7 Consistent | CR-62, CR-63, CR-67 | CR-69 |
| requirements | R8 Feasible | pass | pass |
| requirements | R9 Necessary | pass | pass |
| requirements | R10 Measurable values carry units and limits | pass | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass | pass |
| NFRs | N1 ISO 25010 category | pass | pass |
| NFRs | N2 Metric with unit | pass | pass |
| NFRs | N3 Threshold set | pass | pass |
| NFRs | N4 Feasible method and environment | CR-62 | pass |
| NFRs | N5 Covered by a DoD item | pass | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass | pass |
| acceptance | A2 Scenarios observable and concrete | CR-65 | pass |
| acceptance | A3 One behaviour per scenario | pass | pass |
| acceptance | A4 Error and abuse cases present | CR-61, CR-64 | CR-69 |
| acceptance | A5 `n/a` cells justified | CR-65 | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no entity or invariant changed | n/a: no entity or invariant changed (`40-domain/domain-model.md` is not in the diff) |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | CR-61, CR-63, CR-66 | CR-69, CR-71 |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-63, CR-64 | CR-71 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-61 | CR-70 |
| DoD and index | O1 Every REQ and NFR covered | pass | pass |
| DoD and index | O2 Evidence types fit the statements | pass | CR-72 |
| DoD and index | O3 Global items referenced | pass | pass |
| DoD and index | X1 Index is navigation only | pass | pass |

Notes on the rows marked pass:
- **R1, R4, R10, R12:** no statement changed in the fixes, only rationales, one NFR method and
  notes.
- **R3:** at turn 2 the retry has one reading in every place (CR-61 row of the status table).
- **R2, R8:** C001-TS-0947 and C001-TS-0948 decide the retry and the storage-directory rule. The
  built code already retries (check 1).
- **N4:** a correct implementation can now meet the 100 % threshold: the kill point follows the
  first reported record.
- **A1, A3:** TR-02 and TR-03 are at 100 %. C001-TS-0947 checks one rule, the late creation with its
  content. C001-TS-0948 checks one rule, the storage directory at start, in three variants.
- **A2, A5:** C001-TS-01088's path is now defined, and the error cell points to it. The new
  scenarios give values ("first", "second", "two", a fixed UUID, the exact message text).
- **D4:** C001-COMP-007 states the retry (`architecture.md:101`).
- **O1, O3, X1:** TR-05 is at 100 %; check 5.

Spec dimensions of the findings of this verification:

| Dimension | Findings |
|---|---|
| Completeness | CR-69, CR-71 |
| Consistency | CR-69, CR-70, CR-71, CR-72 |
| Testability | CR-69 |
| Traceability | CR-72 |

### Fix verification of CR-61 to CR-68 — why no further findings
- **Stories.** No story text changed (`git diff`). C001-US-0901's outcome holds for a session that
  runs a turn, and the retry keeps a session usable after a passing storage failure.
- **Requirements.** No statement changed.
  - I read the changed rationales of C001-REQ-0901, 0145, 0917, 0919 and 0924 against
    C001-REQ-0902, 0903, 0904, 0908, 0909, 0911, 0912, 0918, 0925 and 0928. The only conflicts
    are CR-69 and CR-70.
  - The sentence "A session that has not yet run the setup of its first turn has no transcript"
    (`CAP-09-sessions/requirements.md:181, 239`) names only the window before the first setup.
    `nfr.md:107` words it "A session killed before its first turn's setup has no transcript".
  - A session whose file creation failed has no transcript either. It gets the same outcome from
    C001-REQ-0918, and the narrowed kill point excludes it. The meaning is unambiguous, so not
    raised.
- **NFRs.**
  - C001-NFR-008: category, metric, threshold and DoD item are unchanged, and a correct
    implementation can now pass its method.
  - C001-NFR-009, cited by the new transcript-unreadable rows, matches C001-IF-009's reader rule.
- **Acceptance.**
  - C001-TS-0947 and C001-TS-0948 are concrete and observable (checks 2 and 3), each checks one
    rule, and the coverage cells and notes fit.
  - C001-TS-02021 and C001-TS-02090 check no history after a setup failure, so the new history
    rule contradicts no scenario.
  - The one gap is the case after the lock is taken (CR-69).
- **Domain, interfaces, architecture.**
  - The places that agree are in the status table and check 4; the disagreements are CR-69 to
    CR-71.
  - C001-IF-010 now cites C001-REQ-0902 in §1, and has long cited C001-REQ-0763 and C001-REQ-0921.
    Its register row lists none of the three, so the rows do not list every citation.
  - CR-64 asked only for C001-REQ-0917, so this is not raised.
- **DoD and index.**
  - The counts equal the trace (check 5).
  - C001-DOD-009 covers C001-TS-0947 and C001-TS-0948, and C001-DOD-023 holds with the narrowed
    method.
  - The one gap is the preamble (CR-72).

### Fix verification of CR-61 to CR-68 — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-61 to CR-72. This supersedes "G2 readiness (D-016 to D-018)" above.

- **Before the re-approval:**
  - CR-69 to CR-72 are small edits for the same pass.
  - Architect: C001-IF-010 §5, state machine §1 and §5, C001-IF-001 §2 and §3, and `errors.md`.
  - Spec writer: the rationale of C001-REQ-0904 and the `70-dod.md` preamble.
  - For CR-70 the architect chooses between keeping the rule (a code change for the plan) and
    narrowing it.
  - None needs P-01.
- **At the re-approval, P-01 sees:**
  - A new session creates nothing in session storage until a turn's setup succeeds in creating its
    files. A failed setup ends the turn with `turn_setup_failed`, keeps the session open and
    leaves that turn's prompt out of the history; later turns try again (§6.2).
  - A session closed or killed before its files exist leaves no transcript and cannot be resumed
    or forked.
  - The kill-injection method of C001-NFR-008 starts after the first reported record; the
    threshold is unchanged.
  - `Error::Storage` at start covers:
    - an unresolvable storage directory, now also for a resume or a continue, before the lookup;
    - for a resumed or continued session, lock-file failures and a failed append of the
      interrupted-call result (Q-resumestorage-01).
  - A resume with persistence off still takes the session lock.
- **For the plan revision:**
  - the D-016 moves;
  - C001-TS-0946, 0947 and 0948 in `verified_by`;
  - the home-resolver seam and the task of C001-TS-0948's resume variant, and the kill points of
    C001-TC-096 (check 6);
  - the CAP-01 harness default (CR-68);
  - the code change of CR-70 if the rule is kept.
- D-016 to D-018 stay open in `change.md` until G2 and G3 are approved again.
- Earlier findings other than CR-61 to CR-68 keep their last recorded status; this verification
  did not re-check them.

### Fix verification of CR-69 to CR-72 (2026-12-03)

**Scope.** This sub-section verifies the fixes for CR-69 to CR-72 and reviews the text changed for
them, with the IDs linked to that text. The IDs added for it are appended at the end of the
frontmatter list, from C001-TS-0909 on. The set comprises:
- the fixes:
  - C001-IF-010 §1 ("Files of a new session", "Transcript created at a later turn") and §5 ("When", "After a failed setup");
  - state machine §1, rows Idle → SettingUp, SettingUp → Ending, SettingUp → Requesting and Ending → Idle;
  - state machine §5, the label and the proxy row;
  - in the architecture: C001-COMP-007, §3 (query flow), §4 (session lock) and §6.2 (two decisions);
  - `sequences/query-tool-permission.md`;
  - C001-IF-001 §2 (`Query` comment) and §3 (proxy row);
  - ERR-SES-004;
  - the rationales of C001-REQ-0901 and C001-REQ-0904;
  - the `70-dod.md` preamble;
- the linked IDs read for consistency:
  - C001-REQ-0145, 0210, 0239, 0903, 0908, 0911, 0912, 0918, 0919, 0924 and 0929;
  - C001-REQ-1001 and 1003 (compaction at turn start);
  - C001-TS-0909, 0924, 0947 and 0948;
  - C001-IF-009, C001-IF-014 §2, C001-INV-10, C001-NFR-008, C001-NFR-009 and C001-DOD-009.

Not in the set:
- 20-plan, which the G3 revision covers.
- Every finding other than CR-69 to CR-72. Each keeps its last recorded status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC, 16 NFR, 974 TS
  mapped, 133 tasks); "open items: 4". No scenario was added, so the index counts stand.
- `git diff` of `10-spec/`. I identified the fixes by comparing the text with the quotes of CR-69 to CR-72.
- I read source code only as supporting evidence: `crates/oxigent-core/src/session/mod.rs`,
  `store/transcript.rs` and `store/lock.rs`.

### Fix verification of CR-69 to CR-72 — status
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-69 | minor | resolved | (a) `turn_end`: "transcript `turn_end` record (C001-REQ-0904) when the session's transcript exists; a turn whose setup could not create it records nothing (C001-IF-010 §1)" (`state-machines.md:74`); the same clause is in the rationale of C001-REQ-0904 (`CAP-09-sessions/requirements.md:49`). (b) When the transcript exists: "while its transcript does not exist, that is until its `session_start` record is written" (`storage-layout.md:38-39`); the same wording is in C001-REQ-0901's rationale (`requirements.md:25`), C001-COMP-007 (`architecture.md:101`) and `state-machines.md:48`. (c) Lock: "It takes only the steps that have not succeeded: a session lock already taken stays held and its file is not opened again (§5)" (`storage-layout.md:39-41`); "After a failed setup" (`:152-159`); "take its session lock unless the session already holds it" (`state-machines.md:48`); the §4 data view (`architecture.md:202`); the sequence (`query-tool-permission.md:44-46`). (d) §6.2 records the decision and its rejected alternative, release and retake (`architecture.md:456-464`). The optional scenario row was not taken. New: CR-73 |
| CR-70 | minor | resolved (rule kept) | "record of the turn's user message not appended" is a SettingUp → Ending event (`state-machines.md:50`). The Requesting row reads "Append the record of the turn's user message (persisted session, C001-REQ-0903), then add the message to the history, then send agent-loop request" (`:52`). C001-IF-010 §1: "The rule covers every `turn_setup_failed` turn, also one of a session whose transcript exists and whose prompt record cannot be appended before the first request" (`storage-layout.md:48-51`). §6.2 records the decision with the rejected narrowing (`architecture.md:465-474`). Also: flow step 2 (`:191`) and `query-tool-permission.md:17-23, 50-55`. The code change for C001-T-067 goes to the plan revision. New: CR-74 |
| CR-71 | minor | resolved | The label now ends "… invalid ANTHROPIC_BASE_URL, invalid proxy value, bypass refused, storage error" (`state-machines.md:226`). The new row `:258` matches C001-IF-014 §2 (`messages-api-usage.md:47-63`): check order, the variable "as it is set", never the value, whatever the scheme and the opt-in. The C001-IF-001 §3 row (`oxigent-api.md:240`) matches the `UnsupportedProxyValue` comment (`:746-747`). The §2 comment reads "Start failures (C001-IF-001 §3) are its first and only item." (`:36-37`). ERR-SES-004 reads "resume, continue or fork" (`errors.md:46`), now equal to `state-machines.md:251` and `oxigent-api.md:245`. New: CR-75, about a row that predates the fixes |
| CR-72 | minor | resolved | "Scenarios tagged `@unit` (C001-CAP-02, C001-CAP-06, C001-CAP-09)" (`70-dod.md:18`) |

### Fix verification of CR-69 to CR-72 — summary
Open in the reviewed set after this verification:

| blocker | major | minor | info |
|---|---|---|---|
| 0 | 0 | 3 | 1 |

- CR-69 to CR-72 are resolved. CR-68 (info) stays carried to the 20-plan revision.
- New, all minor and all for the architect: CR-73, CR-74 and CR-75. None needs P-01.

### Fix verification of CR-69 to CR-72 — checks
1. **When the transcript exists, and the leftover file.**
   - "Written" reads as "the write reported success": the leftover may hold a complete `session_start` line and still be "not yet the transcript" (`storage-layout.md:41-43`).
   - The built code counts the transcript as created only after that write (`store/transcript.rs:143, 162-165`). Only one reading is possible, so not raised.
   - The `system_prompt` record that the sequences write with `session_start` (`query-tool-permission.md:44`) is "built at the first request" (`transcript-record.schema.json:41`). C001-TS-0947 counts it among turn 2's records (`CAP-09-sessions/acceptance.md:58`).
   - Removing the leftover rewrites no transcript (C001-INV-10, `domain-model.md:136-138`): the file is not a transcript yet.
2. **CR-70 order against the other setup failures.**
   - Every other `turn_setup_failed` cause is a SettingUp → Ending event, so it comes before the append, which is the effect of SettingUp → Requesting.
   - The built turn-start hook runs the key helper and the reload with the proxy re-check before the prompt is saved (`session/mod.rs:108-115, 475-511`). The code change is only the order of `:507-511` against the flush of `:584-586`.
   - The turn-start Compacting row (`state-machines.md:51`) has no prompt step. C001-REQ-0903 requires the record "before it sends the next model request" (`requirements.md:40`), and on that path the next request is the summary request. A failed append there is still before the turn's first model request. Not raised.
3. **CR-69 against the built code.**
   - The session code takes no session lock yet. `SessionLock` exists (`store/lock.rs:49-80`), and C001-T-068 owns the locks.
   - `create_new(true)` (`store/transcript.rs:157-161`) refuses a file left at the transcript's path, so replacing it is a code change.
   - Both changes go to the plan revision.
4. **CR-71 pointers.** ERR-CFG-021 (`errors.md:37`) and C001-IF-014 §2 (`messages-api-usage.md:63`) still cite "C001-IF-001 §2" for start failures. The §2 comment now leads to §3, so the reader still reaches the list. Not raised.

### CR-73 — A file left at the transcript's path outlives its session, and no text says what the session lookup does with it
- **Severity:** minor
- **Refs:** C001-IF-010, C001-REQ-0918, C001-REQ-0908, C001-REQ-0919, C001-REQ-0929
- **Evidence:**
  - "A file that the failed setup left at the transcript's path (empty, or holding only its cut or complete `session_start` line) is not yet the transcript: the later setup removes it and creates the transcript." — `10-spec/50-interfaces/storage-layout.md:41-43`
  - The lookup matches by file name: "Then `projects/*/sessions/<id>.jsonl` is searched" — `:106`. A continue takes "the file with the latest modification time" — `:108-109`.
  - "no other query can resume or continue the session before its transcript exists" — `:147-148`. The fix itself says the opposite: "the held lock makes a resume or a continue that finds a file left at the transcript's path fail with `Error::SessionInUse`" — `:158-159`. So does §6.2: "a released lock would leave a file at the transcript's path unlocked while its session is open, so a continue from the same directory could take the session" — `10-spec/60-architecture/architecture.md:462-463`.
  - "A session that has not yet run the setup of its first turn has no transcript, so a resume or fork of its ID fails as unknown" — `CAP-09-sessions/requirements.md:181, 239`
  - Readers skip "a final line without \n", and only "any other invalid line" makes a transcript unreadable. `session_start` is the "First record of every transcript" and gives the working directory when there is no `turn_end` — `transcript-record.schema.json:5, 17, 26`
- **Why it matters:**
  - Only a later setup removes the file. A `query()` session runs one turn (`state-machines.md:14`). A `Client` can be closed, cancelled or killed before a later turn. In both cases the file stays.
  - After that, a resume of the ID finds the file, although the rationales say it fails as unknown. A continue in that directory picks the file as the newest, over the user's previous session.
  - The restore is then undefined. An empty or cut-only file has no invalid line, so it is not ERR-SES-004. It also has no `session_start` record, so there is no recorded working directory (C001-REQ-0929).
  - `:147-148` no longer holds.
  - Minor: this needs a write failure after the file was created (a full disk still accepts the empty file) or a kill during the setup.
- **Suggested fix:** In C001-IF-010 §4, choose one:
  - (recommended) A file whose first line is not a complete `session_start` record, an empty file included, is no transcript. A resume counts it as no match (`Error::SessionNotFound`, as the rationales say), and a continue skips it. Then reword `:147-148`, `:158-159` and `architecture.md:462-463`.
  - Or such a file fails the start with `Error::TranscriptUnreadable` (ERR-SES-004), and `:147-148` says so.
- **Status:** open

### CR-74 — A failed append can leave a cut line that the next turn's records bury, which makes the transcript unreadable
- **Severity:** minor
- **Refs:** C001-IF-010, C001-IF-009, C001-REQ-0903, C001-REQ-0912, C001-TS-0909
- **Evidence:**
  - "The rule covers every `turn_setup_failed` turn, also one of a session whose transcript exists and whose prompt record cannot be appended before the first request: the prompt joins the history only once its record is written" — `storage-layout.md:48-51`. "History and transcript therefore stay equal, and a resume restores the history that later requests send (C001-REQ-0912)." — `architecture.md:468-469`
  - §6.2 names the passing cause the retry is for: "(a full disk, a regular file the user then removes)" — `architecture.md:437`
  - "each with one write call followed by a flush … Readers skip a final line without \n (a write cut by a kill, C001-NFR-008) and records of an unknown kind; any other invalid line makes the transcript unreadable (ERR-SES-004)" — `transcript-record.schema.json:5`
  - Cut lines are handled only for the `session_start` line (`storage-layout.md:41-43`) and for a kill before a resume (C001-TS-0909, `CAP-09-sessions/acceptance.md:149-155`).
  - As built (supporting evidence): `append_blocking` writes each record after whatever the file ends with (`crates/oxigent-core/src/store/transcript.rs:197-204`).
- **Why it matters:**
  - A full disk can accept part of a record. The turn then ends with `turn_setup_failed`, and the session stays open, which is the point of the rule.
  - When space returns, the next turn appends its records after the cut line, which is then no longer the last line.
  - From then on, every resume or fork of the session fails with ERR-SES-004. So the guarantee of `architecture.md:468-469` fails in the very case the retry was made for.
  - A failed append after the first request (response, tool results, `turn_end`) has the same effect. That part predates this revision; the CR-70 fix states the guarantee for the prompt record.
  - Minor: a partial write is rarer than a failed one.
- **Suggested fix:**
  - In C001-IF-010 §1 or C001-IF-009, state that a failed append leaves no cut line before the next record: before its next append, the session store removes a final line without `\n`. A cut line is no record, so C001-INV-10 still holds. This is the handling that C001-TS-0909 requires of a resumed session.
  - Optionally, a scenario: a cut prompt record, then a successful turn, then a resume that restores that turn.
- **Status:** open

### CR-75 — State machine §5 gives session-in-use only to a resume, while C001-IF-010 §5 also gives it to a continue
- **Severity:** minor
- **Refs:** C001-REQ-0919, C001-TS-0924, C001-IF-010, C001-IF-001
- **Evidence:**
  - "| Opening | start | resume without fork and the session lock is held | Failed | `Error::SessionInUse` (C001-REQ-0919) |" — `10-spec/40-domain/state-machines.md:249`
  - "A resumed session, or a continued session that found a transcript, takes the lock at start, before any model request, so session-in-use fails the start (C001-IF-001 §3)" — `storage-layout.md:140-141`. The CR-69 fix repeats it: "a resume or a continue … fail with `Error::SessionInUse`" — `:158-159`
  - The neighbouring rows name the continue: "resume, or continue that found its transcript, without fork" — `state-machines.md:250`; "resume, continue that found its transcript, or fork" — `:251`; "resume or continue | Idle | Take lock" — `:255`
- **Why it matters:**
  - D2 asks for a complete transition table. A reader who works from §5 finds no failure for a continue whose session is held, although `:255` makes the continue take the lock.
  - CR-71 completed the other start rows. This row predates the revision.
  - C001-REQ-0919 and C001-TS-0924 name only the resume. The continue case therefore rests on C001-IF-010 §5 and on the general row of C001-IF-001 §3 (`oxigent-api.md:244`).
  - Minor.
- **Suggested fix:** Change the guard of `:249` to "resume, or continue that found its transcript, without fork, and the session lock is held", and the effect to "`Error::SessionInUse` (C001-REQ-0919; C001-IF-010 §5)".
- **Status:** open

### Fix verification of CR-69 to CR-72 — rubric rows that change
The other rows keep their values from "Fix verification of CR-61 to CR-68 — rubric".

| Rubric | Item | After the CR-61 to CR-68 verification | After this verification |
|---|---|---|---|
| requirements | R6 Complete | CR-69 | CR-73 |
| requirements | R7 Consistent | CR-69 | CR-73, CR-74 |
| acceptance | A4 Error and abuse cases present | CR-69 | CR-74 |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | CR-69, CR-71 | CR-75 |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-71 | CR-73 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-70 | pass: §6.2 records both decisions with their rejected alternatives (`architecture.md:456-474`) |
| DoD and index | O2 Evidence types fit the statements | CR-72 | pass: CR-72 status row |

### Fix verification of CR-69 to CR-72 — why no further findings
- **Stories and NFRs.** No story or NFR text changed. C001-NFR-008's narrowed kill point excludes a kill during the setup, so CR-73 does not touch its method.
- **Requirements.** No statement changed.
  - The new rationale clauses of C001-REQ-0901 and C001-REQ-0904 contradict none of C001-REQ-0145, 0903, 0912, 0918 or 0929.
  - The gaps are CR-73 and CR-74.
- **Acceptance.**
  - C001-TS-0947 still holds: turn 1 fails at `sessions/`, so no `turn_end`, lock or leftover file is involved.
  - C001-TS-02021 and C001-TS-02090 check no history.
  - The kept lock and the replaced file have no scenario. CR-69 made that row optional; the plan's test cases can cover it.
- **Domain, interfaces, architecture.** The places that agree are in the status table and checks 1 to 4. The disagreements are CR-73 to CR-75.
- **DoD and index.** The counts equal the trace, and the preamble now names C001-CAP-09.

### Fix verification of CR-69 to CR-72 — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-61 to CR-75. This supersedes "Fix verification of CR-61 to CR-68 — G2 readiness".

- **Before the re-approval (recommended, not blocking):**
  - CR-73 to CR-75 are small edits for the architect: C001-IF-010 §1, §4 and §5, §6.2, and state machine §5.
  - None needs P-01.
- **At the re-approval, P-01 sees** everything in the superseded readiness, plus:
  - a session lock taken before a failed setup stays held until the session ends;
  - a turn's prompt joins the history only once its record is written, so a failed append also ends the turn with `turn_setup_failed`.
- **For the plan revision:**
  - the D-016 moves;
  - C001-TS-0946, 0947 and 0948 in `verified_by`;
  - the home-resolver seam and the task of C001-TS-0948's resume variant;
  - the kill points of C001-TC-096;
  - the CAP-01 harness default (CR-68);
  - code changes in C001-T-067:
    - prompt record before history (CR-70; `session/mod.rs:507-511`);
    - replacing a file left at the transcript's path (`store/transcript.rs:157-161`);
    - the outcomes of CR-73 and CR-74 once settled;
  - a new session's lock taken at the setup and kept after a failed setup (C001-T-068 or C001-T-067), with test cases for the kept lock and the replaced file.
- D-016 to D-018 stay open in `change.md` until G2 and G3 are approved again.
- Earlier findings other than CR-61 to CR-72 keep their last recorded status.

**Reviewed set of the D-014 / D-015 re-review and its fix verification (2026-12-02).** The
frontmatter now holds this revision's set, so the earlier set is reproduced here. The sentences
"The set is in the frontmatter" and "appended at the end of the frontmatter list" in the section
below refer to this list: [C001-IF-003, C001-TS-02096, C001-TS-01111, C001-AC-0118.1,
C001-REQ-0118, C001-REQ-0123, C001-AC-0123.1, C001-TS-01044, C001-TS-01045, C001-IF-002,
C001-IF-014, C001-REQ-0219, C001-AC-0219.1, C001-TS-02036, C001-TS-02037, C001-TS-02095,
C001-IF-015, C001-US-0104, C001-US-0105, C001-US-0204, C001-DOD-001, C001-DOD-002, C001-DOD-006,
C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-TS-01112, C001-TS-01113, C001-REQ-0117,
C001-REQ-0125, C001-REQ-0126, C001-TS-01047, C001-TS-02040, C001-TS-02072]

## Revision re-review — D-014 and D-015 (2026-12-02)

**Fix verification.** The same day's verification of the fixes for CR-56 to CR-58, and of the IDs
added since, is the sub-section "Fix verification of CR-56 to CR-58 (2026-12-02)" at the end of
this section. It resolves CR-56 to CR-58, adds the minors CR-59 and CR-60 and supersedes "G2
readiness (D-014 and D-015)".

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-02 for defects
D-014 and D-015 (Gate log: "D-014, D-015 (P-01 2026-12-02): D-014 add ping to the
StreamEventMessage event.type enum of message.schema.json (C001-IF-003), …"). It covers the two
changes and the IDs linked to them, nothing else. The set is in the frontmatter; the set of the
earlier 2026-12-02 review is reproduced at the end of this section. It comprises:
- the changes:
  - C001-IF-003: `ping` added to the `StreamEventMessage.event.type` enum
    (`10-spec/50-interfaces/message.schema.json:512`);
  - C001-TS-02096: now a module-level scenario on request assembly against a test model table,
    without the `@mock-http` tag
    (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:759-764`);
  - questions-log Round 25 (Q-pingevent-01, Q-ts02096level-01; `10-spec/questions-log.md:711-733`);
- the linked IDs read for consistency:
  - for D-014: C001-TS-01111 with C001-AC-0118.1 and C001-REQ-0118; C001-REQ-0123 with
    C001-AC-0123.1 (C001-TS-01044, 01045); C001-IF-014 §1, §5 and §7; C001-IF-002 §1 and the
    `StreamEventMessage` of §3; C001-US-0104 and 0105; C001-DOD-001; C001-COMP-001, 002 and 003;
  - for D-015: C001-REQ-0219 with C001-AC-0219.1, C001-TS-02036, 02037 and 02095 and its
    coverage row; C001-IF-015 (`thinking.disabled`, `effort`); C001-IF-014 §3; the glossary entry
    "Model table" and domain model §2.13; C001-US-0204; C001-DOD-002, C001-DOD-006 and the 70-dod
    preamble (the `@unit` convention).

Not in the set:
- 20-plan: C001-T-125 (the copy of the schema into `schemas/v1/`), C001-T-127 and
  `60-test-plan.md`, which the G3 re-approval covers;
- every earlier finding, which keeps its last recorded status.

P-01's decisions in Round 25 (Q-pingevent-01, Q-ts02096level-01) are taken as final; only their
consequences are reviewed.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 968 TS mapped, 133 tasks); "open items: 4". The revision adds and removes no ID, and the
  index counts (`10-spec/00-index.md:104-107`) still equal the trace.
- `git diff` of `10-spec/`.
- Read as supporting evidence for as-built statements only:
  `crates/oxigent-core/src/session/mod.rs` (stream-event forwarding),
  `crates/oxigent-model/src/http.rs` (`to_item`) and `crates/oxigent-model/src/request.rs`
  (`assemble`, `Assembled`, `UnsupportedParameter`).

**Limitations.**
- That the Messages API may add stream event types, and that clients should handle unknown ones,
  is taken from the streaming documentation as the critic knows it; it was not re-checked online
  (CR-57).
- The JSON Schema was read, not validated by a tool.
- `schemas/v1/message.schema.json` still ends the enum at `message_stop` (`:511`). Copying the
  revised schema is C001-T-125's step (Q-pingevent-01), so this is not a spec finding.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 0 | 3 |

- **Minor:**
  - CR-56: the schema now accepts `ping`, but its descriptions still say that version 1 lists the
    values the SDK produces and point to C001-REQ-0123 (architect).
  - CR-57: C001-IF-014 §5 emits "every received event except `ping`", while the `error` event
    becomes a failure and the closed enum rejects an event type that the API adds later
    (architect; P-01 for Q-streamevent-01, not blocking).
  - CR-58: C001-TS-02096 runs below the system boundary without the `@unit` tag, the note and the
    coverage note that the CR-29 fix set as the convention, and its test table is not tied to
    C001-IF-015 (test designer; spec writer for the DoD preamble).
- D-014 and D-015 are resolved by the text. They stay open in `change.md` until G2 and G3 are
  approved again (Round 25).

After the fix verification of the same day, CR-56 to CR-58 are resolved and two new minors are
open (CR-59, CR-60; "Fix verification of CR-56 to CR-58 — summary").

### Brief-specific checks
1. **D-014: a schema that accepts `ping` while the runtime never emits it.** Consistent in
   substance; it needs a note (CR-56).
   - What the runtime emits stays inside the enum: §5 emits every received event except `ping`
     (`10-spec/50-interfaces/messages-api-usage.md:136-137`), C001-REQ-0123 lists six types, and
     the enum holds those six and `ping` (`message.schema.json:505-513`).
   - A schema is the validity contract of the JSON form, not the list of what one producer emits.
     The form also carries messages that an application or a test builds and round-trips
     (C001-REQ-0118; C001-TS-01111 builds this one by hand), so a value that the runtime never
     produces harms no consumer.
   - C001-TS-01111 now passes as written: the stream-event message requires `type`, `uuid`,
     `session_id`, `event` and `parent_tool_use_id` (`message.schema.json:494`), allows only
     `null` for the last (`:517`) and no other field (`:519`); `{"type":"ping"}` meets the enum.
   - The same comparison shows two older gaps between §5 and the enum: the `error` event and the
     event types that the API adds later (CR-57).
2. **D-015: C001-TS-02096.**
   - Testable: the inputs and the three outputs are fixed, and request assembly takes the table as
     an input. As built, `assemble(table, parts)` returns the request and the left-out parameters,
     whose code is "model.unsupported_parameter" (`crates/oxigent-model/src/request.rs:102,
     136-141, 183`).
   - Consistent with C001-REQ-0219: disabled thinking counts as unsupported only when "the request
     carries the effort level `xhigh` or `max`", and the rationale says "An effort level that this
     requirement leaves out is not carried by the request, so it does not count against disabled
     thinking." (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:216-217`).
   - Consistent with C001-IF-015: `max` is not among the entry's effort levels, so the effort is
     left out, and `up_to_effort_high` then sends disabled thinking: "left out with that warning
     when the request carries the effort xhigh or max (the effort itself is sent), and sent
     otherwise" (`10-spec/50-interfaces/model-table.schema.json:45`). The parenthesis describes a
     supported effort level; it does not contradict the scenario.
   - Coverage row: still right. TS-02096 sits in the boundary column of C001-REQ-0219, next to
     TS-02037 and TS-02095, which run at the system boundary
     (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:1279`), so the row does
     not rest on the module-level scenario. The column note that CAP-06 gives such a scenario is
     missing: CR-58.
   - As P-01 decided, no end-to-end run checks this combination any more. The emission of a
     left-out parameter as a diagnostic stays shown at the boundary by TS-02036 and TS-02095.
3. **Round 25 against the text.**
   - Q-pingevent-01: `ping` is in the enum (`message.schema.json:512`); C001-TS-01111 is unchanged
     (no diff in CAP-01 acceptance). P-01's "probably T-125" is recorded as "C001-T-125" in the
     extracted instruction (`10-spec/questions-log.md:722`); the plan revision confirms it.
   - Q-ts02096level-01: no `@mock-http` tag and no `query()` (`acceptance.md:759-764`). The task
     and test-plan parts are 20-plan.
4. **DoD.** C001-DOD-002 still covers TS-02096, which runs as "an automated test in CI on Linux,
   macOS and Windows" (`10-spec/70-dod.md:50`). C001-DOD-001 covers C001-TS-01111.

### CR-56 — The message schema now accepts the stream event `ping`, while its descriptions still say that version 1 lists the values the SDK produces
- **Severity:** minor
- **Refs:** C001-IF-003, C001-IF-014, C001-REQ-0123, C001-TS-01111
- **Evidence:**
  - "Version 1 lists the values the SDK produces in CHG-001; Rust consumers also tolerate unknown types, subtypes, fields and values (C001-REQ-0117)." — `10-spec/50-interfaces/message.schema.json:5`
  - "Raw Messages API stream event, passed through unchanged (C001-REQ-0123)." — `10-spec/50-interfaces/message.schema.json:500`
  - `"message_stop",` and `"ping"` — `10-spec/50-interfaces/message.schema.json:511-512`
  - "with partial messages on, every received event except `ping` is emitted as a stream event in order (C001-REQ-0123)." — `10-spec/50-interfaces/messages-api-usage.md:136-137`
  - C001-REQ-0123 emits "each raw Messages API stream event of a model response (`message_start`, `content_block_start`, `content_block_delta` with text, input-JSON and thinking deltas, `content_block_stop`, `message_delta`, `message_stop`)" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`
  - "| stream-event  | parent_tool_use_id | the event {"type":"ping"}     | holds "event": {"type":"ping"}      |" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:464`
  - As built (supporting evidence): `if self.spec.partial_messages && event.event != "ping" {` — `crates/oxigent-core/src/session/mod.rs:752`
- **Why it matters:**
  - The widening itself is sound (check 1): the runtime still emits only values that the enum
    holds.
  - The schema's two descriptions now say otherwise. The top-level sentence says that version 1
    lists the values the SDK produces, and the event description cites C001-REQ-0123, which lists
    six types. The schema is the published contract of the CLI JSON-lines and json formats and of
    transcripts (`message.schema.json:5`), so a reader of the schema alone expects `ping` records
    that no run writes, and nothing leads to §5 or to D-014.
  - Minor: documentation only; no behaviour changes.
- **Suggested fix:**
  - Add to the `event` description: "`ping` is valid in the JSON form, so that a message built by
    an application or a test validates (C001-TS-01111), but the runtime never emits it
    (C001-IF-014 §5; Q-pingevent-01, D-014)."
  - End the top-level sentence with "… the values the SDK produces in CHG-001, and the stream event
    type `ping` (D-014)".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### CR-57 — C001-IF-014 §5 emits "every received event except `ping`", while the `error` event becomes a failure and the closed enum rejects event types that the API adds later
- **Severity:** minor
- **Refs:** C001-IF-014, C001-IF-003, C001-REQ-0123, C001-REQ-0117, C001-AC-0123.1, C001-IF-002
- **Evidence:**
  - "- Events `message_start`, `content_block_start`, `content_block_delta` (`text_delta`, `input_json_delta`, `thinking_delta`, `signature_delta`), `content_block_stop`, `message_delta`, `message_stop`, `ping`, `error`." — `10-spec/50-interfaces/messages-api-usage.md:132-134`
  - "every received event except `ping` is emitted as a stream event in order (C001-REQ-0123)" — `10-spec/50-interfaces/messages-api-usage.md:136-137`
  - "| SSE `error` event before any assistant message of the response was emitted | yes, as its `error.type` (for example `overloaded_error` as 529) | |" — `10-spec/50-interfaces/messages-api-usage.md:164`
  - The `event.type` enum holds the six types of C001-REQ-0123 and `ping`, and no `error` — `10-spec/50-interfaces/message.schema.json:505-513`
  - For content blocks the same schema accepts later types: "A content block type the Messages API added after this schema version (ContentBlock::Unknown)." — `10-spec/50-interfaces/message.schema.json:274`
  - "A message the runtime produces itself carries no unknown field, so it validates against C001-IF-003." — `10-spec/50-interfaces/oxigent-protocol-api.md:48-49`
  - As built (supporting evidence): `to_item` turns an event named `error` into `ModelFailure::StreamError` and passes every other event on (`crates/oxigent-model/src/http.rs:381-398`); the session forwards every event except `ping` (`crates/oxigent-core/src/session/mod.rs:752-758`).
- **Why it matters:**
  - (a) Read literally, §5 emits the `error` event as a stream-event message, which the schema
    rejects. §7, the list of C001-REQ-0123 and the code make it a failure instead. A tester who
    works from §5 writes a scenario that a correct implementation fails.
  - (b) An event type that the API adds later (the streaming documentation announces such
    additions; not re-checked online) is forwarded by §5 and by the code, and the message then
    fails the closed enum: against the statement that a message the runtime produces validates
    against C001-IF-003, and unlike the schema's rule for content blocks. C001-REQ-0123 lists six
    types, so another reading drops the event. The two readings differ at the boundary: a
    stream-event message or none.
  - D-014 makes the enum look complete, which hides (b).
  - Minor: (a) is a wording fix that §7 settles for a careful reader; (b) shows only when the API
    adds an event type.
- **Suggested fix:**
  - In §5, write "every received event except `ping` and `error` (§7)".
  - For (b), put Q-streamevent-01 to P-01 (questions block of this review). With the recommended
    answer, make `event.type` a string whose description names the seven known types, as
    `StopReason` does (`message.schema.json:102-105`), and say in §5 and in the rationale of
    C001-REQ-0123 that other event types are forwarded unchanged. With the other answer, say in §5
    that they are dropped, and change the forwarding.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### CR-58 — C001-TS-02096 now runs below the system boundary without the `@unit` tag, note and coverage note that the CR-29 fix set as the convention, and its test table is not tied to C001-IF-015
- **Severity:** minor
- **Refs:** C001-TS-02096, C001-AC-0219.1, C001-REQ-0219, C001-IF-015, C001-DOD-002, C001-TS-0682
- **Evidence:**
  - "Scenario: C001-TS-02096 — An effort level left out does not count against disabled thinking", "Given a test model table, not the release table, whose entry for the model in use has thinking.disabled "up_to_effort_high" and the effort levels ["low", "medium", "high"], the thinking mode disabled and the effort option "max"", "When the test assembles the request for that model against the test table" and "And request assembly reports one warning with the code "model.unsupported_parameter" naming the effort parameter and none naming the thinking parameter" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:759-764`. The scenario has no tag and no note.
  - "**Test conventions** (apply to every scenario unless the scenario says otherwise):" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:14`. The conventions define `@mock-http`, `@mock-model`, `@oracle` and `@unix` (`:16-34`), and nothing for a scenario below the system boundary.
  - "`@unit` = the scenario runs as a unit test of the internal function it names, because no end-to-end run reaches the behaviour (the note below the scenario says why)." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:44-45`; "Below the system boundary (critic CR-29): an end-to-end run cannot reach this path" — `:1185`; "TS-0682 (`@unit`) appears in the C001-REQ-0634 row as a check below the system boundary; the boundary outcome of that requirement is TS-0683." — `:1422-1423`
  - "Scenarios tagged `@unit` (C001-CAP-06) count under their capability's item as unit tests." — `10-spec/70-dod.md:18-19`
  - "Release data compiled into oxigent-model (RK-10)" — `10-spec/50-interfaces/model-table.schema.json:5`; glossary "Model table": "Release data compiled into `oxigent-model`" — `10-spec/40-domain/glossary-delta.md:69`
  - "THEN THE SDK SHALL leave that parameter out of the request and emit a warning diagnostic that names it." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:216`
- **Why it matters:**
  - Like C001-TS-0682, the scenario exercises a function of an implementation crate because no
    end-to-end run reaches the case (D-015). Unlike it, nothing marks it so. A reader cannot tell
    from the scenario that it never runs through `query()`, nor that "warning" means the entry that
    request assembly returns, not the diagnostic that C001-REQ-0219 emits.
  - "A test model table" is defined nowhere: C001-IF-015 and the glossary know only the release
    data. Whether the test table must be valid against C001-IF-015 (`version` 1, the three aliases,
    the required fields of each entry) is left to the test, so a test can use an entry that the
    release format could not hold.
  - The coverage row stays right (check 2), but unlike CAP-06 the coverage table does not say that
    one of the row's scenarios runs below the boundary.
  - Minor: the scenario is testable and its outcome is consistent with C001-REQ-0219 and
    C001-IF-015 (check 2); P-01 chose its level.
- **Suggested fix:**
  - Tag C001-TS-02096 `@unit` and name in its When the request assembly of C001-COMP-002; define
    the tag in the CAP-02 test conventions as CAP-06 does, and widen the DoD preamble's "`@unit`
    (C001-CAP-06)" to C001-CAP-02.
  - Add a note below the scenario: no release model has this entry and `query()` takes no other
    table (D-015, Q-ts02096level-01); the diagnostic emission of a left-out parameter is shown at
    the boundary by TS-02036 and TS-02095.
  - In the Given, write "a model table valid against C001-IF-015 that the test builds in place of
    the release table".
  - Add under the coverage table: "TS-02096 (`@unit`) appears in the C001-REQ-0219 row as a check
    below the system boundary."
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification of CR-56 to CR-58 — status")

### Rubric (D-014 and D-015 set)
The rows apply to the reviewed set only. No story, requirement, NFR or DoD item changed; their rows
apply to the linked IDs read for consistency. The plan and ideation-readiness rubrics do not apply
to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-57 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-57 |
| requirements | R7 Consistent | CR-57 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | n/a: no NFR in the set |
| NFRs | N2 Metric with unit | n/a: no NFR in the set |
| NFRs | N3 Threshold set | n/a: no NFR in the set |
| NFRs | N4 Feasible method and environment | n/a: no NFR in the set |
| NFRs | N5 Covered by a DoD item | n/a: no NFR in the set |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-58 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | pass |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle in the set |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-56, CR-57 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S4:** TR-01 is at 100 %; C001-US-0104, 0105 and 0204 list C001-REQ-0118, 0123 and 0219
  (`CAP-01-query-api-and-agent-loop/stories.md:52, 62`; `CAP-02-model-client-and-auth/stories.md:52`).
- **R1, R4, R12:** C001-REQ-0118 (ubiquitous), 0123 (optional-feature) and 0219
  (unwanted-behaviour) are unchanged, with one SHALL each and the priorities of their stories.
- **R2:** C001-REQ-0219 stays observable at the boundary through TS-02036, TS-02037 and TS-02095;
  TS-02096 adds the module-level case.
- **R5, R8 to R10:** no statement changed; TS-02096 names its effort levels and its rule value.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; TS-02096 checks one rule; the `n/a` cells of the
  C001-REQ-0219 row keep their reasons.
- **A4:** the unsupported-parameter cases of C001-REQ-0219 are TS-02036 and TS-02095.
- **D1:** domain model §2.13 holds the disabled-thinking rule and the effort levels that TS-02096
  uses.
- **D4:** C001-COMP-001 provides C001-IF-003 (`10-spec/50-interfaces/README.md:14`);
  C001-COMP-002 realizes C001-REQ-0123 and C001-REQ-0219 (`10-spec/60-architecture/architecture.md:57`).
- **D5:** Round 25 records both decisions with P-01's words, and the Gate log row of 2026-12-02
  quotes them (`change.md:52`).
- **O1 to O3, X1:** check 4; the index counts equal `sdd trace 001`.

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-57 |
| Consistency | CR-56, CR-57, CR-58 |
| Ambiguity | CR-57 |
| Testability | CR-58 |

### G2 readiness (D-014 and D-015)
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-56 to CR-58. Superseded by "Fix verification of CR-56 to CR-58 — G2 readiness" below.

- Before the re-approval: CR-56 to CR-58 are small edits for the same pass. Q-streamevent-01
  (CR-57) is not blocking; part (a) of CR-57 can be fixed without it.
- At the re-approval, P-01 sees:
  - that the message schema accepts a stream event type that the runtime never emits (CR-56);
  - that C001-TS-02096 is checked below the system boundary, so no end-to-end run checks disabled
    thinking with an effort level that the model does not offer.
- Earlier findings keep their last recorded status; this review did not re-check them.

**Reviewed set of the implementer hand-off revision re-review and its fix verification
(2026-12-02).** The frontmatter now holds this revision's set, so the earlier set is reproduced
here. The sentences "The set is in the frontmatter" and "appended at the end of the frontmatter
list" in the section below refer to this list: [C001-REQ-0117, C001-REQ-0118, C001-REQ-0144,
C001-REQ-0209, C001-REQ-0219, C001-REQ-0232, C001-REQ-0506, C001-REQ-0627, C001-REQ-0635,
C001-REQ-0717, C001-REQ-0720, C001-REQ-0749, C001-REQ-0764, C001-REQ-0768, C001-REQ-0119,
C001-REQ-0134, C001-REQ-0138, C001-REQ-0205, C001-REQ-0227, C001-REQ-0230, C001-REQ-0617,
C001-REQ-0618, C001-REQ-0620, C001-REQ-0621, C001-REQ-0624, C001-REQ-0625, C001-REQ-0629,
C001-REQ-0712, C001-REQ-0715, C001-REQ-0719, C001-REQ-0725, C001-REQ-0738, C001-REQ-0757,
C001-REQ-0763, C001-REQ-0767, C001-REQ-0834, C001-REQ-1004, C001-AC-0117.1, C001-AC-0118.1,
C001-AC-0138.1, C001-AC-0144.1, C001-AC-0209.1, C001-AC-0219.1, C001-AC-0232.1, C001-AC-0506.1,
C001-AC-0617.1, C001-AC-0620.1, C001-AC-0625.1, C001-AC-0627.1, C001-AC-0629.1, C001-AC-0635.1,
C001-AC-0717.1, C001-AC-0720.1, C001-AC-0725.1, C001-AC-0749.1, C001-AC-0764.1, C001-AC-0767.1,
C001-AC-0768.1, C001-TS-01033, C001-TS-01074, C001-TS-01087, C001-TS-01109, C001-TS-01110,
C001-TS-01111, C001-TS-02020, C001-TS-02095, C001-TS-02096, C001-TS-02097, C001-TS-02098,
C001-TS-02099, C001-TS-0511, C001-TS-0512, C001-TS-0687, C001-TS-0688, C001-TS-0689,
C001-TS-0690, C001-TS-0691, C001-TS-0725, C001-TS-0729, C001-TS-0734, C001-TS-07503,
C001-TS-07504, C001-TS-07505, C001-TS-0788, C001-TS-01065, C001-TS-02036, C001-TS-0643,
C001-TS-0648, C001-TS-0686, C001-TS-0728, C001-TS-0789, C001-TS-0790, C001-US-0104,
C001-US-0109, C001-US-0202, C001-US-0204, C001-US-0207, C001-US-0501, C001-US-0601,
C001-US-0602, C001-US-0703, C001-US-0706, C001-US-0707, C001-NFR-003, C001-DOD-001,
C001-DOD-002, C001-DOD-005, C001-DOD-006, C001-DOD-007, C001-DOD-016, C001-DOD-035, C001-IF-001,
C001-IF-002, C001-IF-003, C001-IF-010, C001-IF-011, C001-IF-012, C001-IF-014, C001-IF-015,
C001-COMP-003, C001-COMP-013, C001-CON-12, C001-CON-13, C001-REQ-0772, C001-AC-0772.1,
C001-REQ-0729, C001-REQ-0732, C001-REQ-0736, C001-REQ-0741, C001-REQ-1224, C001-REQ-1235,
C001-AC-1224.1, C001-AC-1235.1, C001-TS-0642, C001-TS-0692, C001-TS-0693, C001-TS-07507,
C001-TS-0791, C001-TS-0793, C001-TS-1235, C001-TS-1282, C001-TS-1335, C001-US-1206,
C001-US-1208, C001-DOD-012, C001-COMP-005, C001-IF-004]

### Fix verification of CR-56 to CR-58 (2026-12-02)

**Scope.** This sub-section verifies the fixes for CR-56 to CR-58 and reviews the IDs changed or
added since the review above, with the IDs linked to them. The IDs added for this verification are
appended at the end of the frontmatter list, from C001-TS-01112 on; the earlier IDs of the list are
unchanged. The set comprises:
- P-01's answer to Q-streamevent-01, "Forward + open the enum (Recommended)" (questions-log Round
  26, `10-spec/questions-log.md:735-749`);
- C001-IF-003: the top-level description, the `event` description and the open `event.type`
  (`10-spec/50-interfaces/message.schema.json:5, 499-537`);
- C001-IF-014 §5 (`10-spec/50-interfaces/messages-api-usage.md:135-140`), read with §7;
- C001-REQ-0123 (statement and rationale), the heading of C001-AC-0123.1, the new C001-TS-01112
  and C001-TS-01113, the note under them and the C001-REQ-0123 coverage row;
- C001-TS-02096 with its note, the `@unit` convention of C001-CAP-02, the coverage note and the
  70-dod preamble;
- the linked IDs read for consistency: C001-REQ-0117, 0125 and 0126; C001-TS-01047; C001-TS-02040
  and 02072, which the C001-REQ-0123 coverage row now cites; C001-IF-002 §1 and §3; C001-DOD-001,
  002 and 006; C001-COMP-002; C001-US-0105; the index counts.

Not in the set:
- 20-plan: C001-T-125 and `60-test-plan.md` take the two new scenarios and the schema copy, and
  the G3 re-approval covers them;
- every finding other than CR-56 to CR-58, which keeps its last recorded status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 970 TS mapped, 133 tasks); "open items: 4".
- `git diff` of `10-spec/`.
- Read as supporting evidence for as-built statements only:
  `crates/oxigent-core/src/session/mod.rs` (forwarding, and the synthetic `message_stop` at a
  retry) and `crates/oxigent-model/src/http.rs` (`to_item`).

**Limitations.** The JSON Schema was read, not validated by a tool: the `anyOf` of `event.type` was
checked by hand against the examples of C001-TS-01111 and C001-TS-01112.

### Fix verification of CR-56 to CR-58 — status
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-56 | minor | resolved | Top-level description: "Version 1 lists the values the SDK produces in CHG-001, and the stream event type ping, which the runtime never emits (D-014)." (`10-spec/50-interfaces/message.schema.json:5`); `event` description: "ping is valid in the JSON form, so that a message built by an application or a test validates (C001-TS-01111), but the runtime never emits it (C001-IF-014 section 5; Q-pingevent-01, D-014)." (`:500`). Both are the suggested wording |
| CR-57 | minor | resolved | (a) "every received event except `ping` and `error` (§7) is emitted as a stream event in order (C001-REQ-0123)" (`10-spec/50-interfaces/messages-api-usage.md:136-137`); C001-REQ-0123 emits each event "other than `ping` and `error`" (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`). (b) Q-streamevent-01: "Forward + open the enum (Recommended)" (`10-spec/questions-log.md:748`); `event.type` accepts the seven known types, and "Any other string except error is a type the Messages API added after this schema version" (`message.schema.json:505-534`); §5: "An event of a type that the API adds after this release is among them: it is forwarded unchanged, and C001-IF-003 accepts its type" (`messages-api-usage.md:137-139`); the rationale of C001-REQ-0123: "The list in the statement names the event types known in CHG-001 and is no closed set" (`requirements.md:200`); C001-TS-01112 checks the forwarding and the schema (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:572-587`), C001-TS-01113 the dropped `ping` (`:589-597`). New: CR-59 |
| CR-58 | minor | resolved | `@unit` (`10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:761`), defined in the CAP-02 conventions "as in C001-CAP-06" (`:35-36`); Given "a model table valid against C001-IF-015 that the test builds in place of the release table" (`:763`); When "the test calls the request assembly function of C001-COMP-002" (`:765`); the note "Below the system boundary (critic CR-58)" says that the left-out parameter "is the entry that request assembly returns, not the warning diagnostic of C001-REQ-0219" (`:770-775`); the coverage note (`:1314-1315`); the DoD preamble: "Scenarios tagged `@unit` (C001-CAP-02, C001-CAP-06)" (`10-spec/70-dod.md:18`) |

### Fix verification of CR-56 to CR-58 — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 2 |

- CR-56 to CR-58 are resolved.
- New, both minor: CR-59 (test designer) and CR-60 (spec writer).
- Nothing for P-01 to decide.

### Fix verification of CR-56 to CR-58 — brief-specific checks
1. **Q-streamevent-01 against the text.** Consistent.
   - The answer is applied where the option said: the schema accepts a later type
     (`message.schema.json:518-533`), §5 forwards it (`messages-api-usage.md:137-139`), and the
     rationale of C001-REQ-0123 makes its list open (`requirements.md:200`). The code already
     forwards it (`crates/oxigent-core/src/session/mod.rs:752`).
   - The cost that P-01 accepted, "the schema no longer catches a misspelt event type"
     (`questions-log.md:743`), shows in the `type` description, which calls any other string
     except `error` a later type (`message.schema.json:505`).
   - The two branches of the `anyOf` are disjoint: the second excludes the seven known types and
     `error` (`:521-531`). `{"type":"ping"}` of C001-TS-01111 meets the first; `future_event` and
     `block_annotation` of C001-TS-01112 meet the second. The `event` object still requires `type`
     and allows other fields (`:501-503`), so the examples' `data`, `index` and `label` validate.
2. **The schema still rejects `error` as a stream event type.** This is consistent with
   Q-streamevent-01 and C001-IF-014 §7, so it is not a finding.
   - Q-streamevent-01 asked only about a type that is "not one of C001-REQ-0123's six types, nor
     ping or error" (`questions-log.md:739`). Its answer opens the enum for those types and leaves
     `error` as it was.
   - §7 makes an `error` event a failure, retried "before any assistant message of the response
     was emitted" and not after (`messages-api-usage.md:166-167`); §5 and C001-REQ-0123 exclude it
     from the stream events. As built, the model client turns it into `ModelFailure::StreamError`
     before the session sees it (`crates/oxigent-model/src/http.rs:383-395`). No message that the
     runtime produces carries it, so "error never appears" (`message.schema.json:505`) holds, and
     the schema keeps a check that an open string would lose.
   - Unlike `ping`, which D-014 made valid for messages that an application or a test builds, an
     application-built event of type `error` fails the schema. The Rust type holds any JSON
     (`pub event: serde_json::Value`, `10-spec/50-interfaces/oxigent-protocol-api.md:250`),
     including an event without `type`, which the schema also rejects (`message.schema.json:502`).
     The schema promises validity for what the runtime produces ("A message the runtime produces
     itself carries no unknown field, so it validates against C001-IF-003.",
     `oxigent-protocol-api.md:48-49`), so this difference breaks no stated promise.
   - No scenario checks the exclusion itself with partial messages on: CR-59.
3. **C001-REQ-0123 as changed.** It keeps one SHALL and the optional-feature pattern, and it is
   Should, like C001-US-0105. The statement says "each … other than `ping` and `error`" and lists
   the six known types in parentheses. The rationale settles that the list is not closed, and
   C001-TS-01112 pins that reading. The AC heading follows the statement (`acceptance.md:548`).
4. **C001-TS-01112 and C001-TS-01113.**
   - C001-TS-01112: the seven scripted events come out as seven stream-event messages in order
     (`acceptance.md:575-577`). The later event keeps every field (`:578`), validates against
     C001-IF-003 (`:579`) and leaves the turn successful (`:580`). The examples cover a nested
     payload, a bare type, and an `index` before its block's `content_block_start`.
   - C001-TS-01113: two `ping` events among six others give exactly six stream-event messages
     (`:592-595`).
   - Both run at the mock model client seam, like every CAP-01 scenario, and the session's filter
     sits at that seam (`session/mod.rs:752`). Nothing exercises the path of a later type through
     the HTTP client's server-sent-event parsing. As built, `to_item` passes on every event other
     than `error` (`http.rs:381-398`). Not a finding for this set.
5. **CR-58 and the DoD.** C001-DOD-002 keeps "test-report" evidence for CAP-02 (`70-dod.md:50`).
   The preamble counts TS-02096 as a unit test under it, as C001-DOD-006 does for CAP-06 in its
   own row (`:54`). C001-DOD-001 covers C001-TS-01112 and 01113 through C001-REQ-0101...0154
   (`:49`).

### CR-59 — The `error` exclusion of C001-REQ-0123 is checked by no scenario with partial messages on; its error cell cites two scenarios that run with partial messages off
- **Severity:** minor
- **Refs:** C001-REQ-0123, C001-AC-0123.1, C001-TS-02040, C001-TS-02072, C001-TS-01113, C001-REQ-0126
- **Evidence:**
  - "WHERE partial messages are enabled, THE SDK SHALL emit a stream-event message carrying each raw Messages API stream event of a model response other than `ping` and `error`" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:199`
  - "| C001-REQ-0123 | TS-01044 | TS-01045, TS-01112 | TS-01045, TS-01112, TS-01113 | C001-TS-02040, C001-TS-02072 (an error event ends the response as a failure, C001-IF-014 §7; cut streams are C001-REQ-0125) |" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1343`
  - "An `error` event of the response stream is not emitted as a stream event: it ends the response as a failure (C001-IF-014 §7), which C001-TS-02040 (retried) and C001-TS-02072 (failure after the last retry) cover." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:599-601`
  - "Given the mock server answers request 1 with <failure> and request 2 with a successful response" with the example "HTTP 200 whose event stream holds message_start and then an error event of type "overloaded_error"" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:818, 830`; "Given a maximum of 0 retries, no fallback model and the mock server answers request 1 with <failure>" — `:961`. No scenario of the CAP-02 acceptance file enables partial messages.
  - "WHERE partial messages are disabled, which is the default, THE SDK SHALL NOT emit stream-event messages." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:223`
  - For `ping` the exclusion has its scenario: "And no stream-event message holds an event of type "ping"" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:595`
  - As built (supporting evidence): only the HTTP model client turns an `error` event into a failure (`crates/oxigent-model/src/http.rs:383-395`); the session drops only `ping` (`crates/oxigent-core/src/session/mod.rs:752`).
- **Why it matters:**
  - With partial messages off, no stream-event message is emitted at all (C001-REQ-0126). So
    TS-02040 and TS-02072 pass whether or not an implementation emits the `error` event as a
    stream-event message before it fails the response. They show the failure of §7, not the
    exclusion that the statement now makes, so the error cell claims coverage that it does not
    have.
  - The exclusion happens in the HTTP model client, below the mock model client seam of every
    CAP-01 scenario. A scenario modelled on C001-TS-01113 at that seam would script an `error`
    event that the as-built session forwards. The check needs the mock HTTP server, which the
    CAP-01 test conventions do not define (`acceptance.md:14-30`).
  - Minor: the note states the rule, and the as-built client converts the event before the
    session sees it.
- **Suggested fix:**
  - Add a scenario to C001-AC-0123.1 tagged `@mock-http`. Define the tag in the CAP-01
    conventions by reference to CAP-02's, as CAP-02 refers to CAP-01 for `@mock-model`. The
    scenario: partial messages enabled; request 1 answered with HTTP 200 whose event stream holds
    `message_start` and then an `error` event of type "overloaded_error"; request 2 answered with
    a successful response. Then no stream-event message holds an event of type "error", and the
    result message has subtype "success".
  - Limit the Then to those two outcomes, because the stream events of request 1 before the
    failure also depend on C001-REQ-0125. As built, the session closes the open response with a
    synthetic `message_stop` before the retry message (`session/mod.rs:761-764`).
  - Cite the new scenario in the error cell; TS-02040 and TS-02072 can stay in the note.
- **Status:** open

### CR-60 — The index counts miss the two new scenarios
- **Severity:** minor
- **Refs:** C001-TS-01112, C001-TS-01113, C001-AC-0123.1, C001-CAP-01
- **Evidence:**
  - "C001-REQ-0101 to C001-REQ-0154 (54) | 54 | 111 |" — `10-spec/00-index.md:58`
  - "| TS | 968 |" — `10-spec/00-index.md:107`
  - "All counts date from the critic fixes of spec step 7 of the 2026-12-02 revision (Q-revscope-01)." — `10-spec/00-index.md:93`
  - `sdd trace 001`: "TR-08 Every TS mapped to ≥ 1 TC: 970 / 970 (100%)". The CAP-01 acceptance file holds 113 `Scenario:` and `Scenario Outline:` headings; the counts of the other capabilities equal the index.
- **Why it matters:**
  - The index again disagrees with the trace, by the two scenarios of this fix pass. CR-51 closed
    this gap for the last revision, and the checks of the review above found it closed.
  - The note dates the counts from "the critic fixes of spec step 7 of the 2026-12-02 revision".
    This revision's critic fixes have the same date, so the note no longer tells which text the
    counts describe.
  - Minor: the note sends a reader to `sdd trace 001` for live counts.
- **Suggested fix:** Set the CAP-01 TS cell to 113 and the TS count to 970, and date the note from
  the D-014 / D-015 revision (Q-streamevent-01).
- **Status:** open

### Fix verification of CR-56 to CR-58 — rubric
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed |
| stories | S2 Value / outcome stated | n/a: no story changed |
| stories | S3 INVEST | n/a: no story changed |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed |
| stories | S6 Traces to the ideation | n/a: no story changed |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | pass |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | pass |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | n/a: C001-REQ-0123 holds no measurable value |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | n/a: no NFR in the set |
| NFRs | N2 Metric with unit | n/a: no NFR in the set |
| NFRs | N3 Threshold set | n/a: no NFR in the set |
| NFRs | N4 Feasible method and environment | n/a: no NFR in the set |
| NFRs | N5 Covered by a DoD item | n/a: no NFR in the set |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-59 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no entity in the set |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle in the set |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-60 |

Notes on the rows marked pass:
- **S4:** C001-US-0105 still lists C001-REQ-0123 (`CAP-01-query-api-and-agent-loop/stories.md:62`);
  TR-01 is at 100 %.
- **R1, R3, R4, R12:** check 3.
- **R2:** C001-TS-01112 and C001-TS-01113 decide the later-type and `ping` parts at the boundary.
  The `error` part is testable too; its missing scenario is CR-59.
- **R5:** the statement names event types of the Messages API, the interface that the SDK
  consumes, not a design.
- **R6, R7:** the rationale states the `error` case with C001-IF-014 §7; §5, the schema, the
  statement and Q-streamevent-01 agree (checks 1 and 2).
- **R8:** as built, the session already forwards a later type and drops `ping`
  (`session/mod.rs:752`).
- **R9:** the change cites Q-streamevent-01 and C001-REQ-0117.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %, and each new scenario checks one rule. The abuse
  cell "n/a: events pass through unchanged" still holds for a later type, which the SDK forwards
  without interpreting it.
- **A2:** the new scenarios give event sequences, payloads and counts; TS-02096 gives its table,
  inputs and outputs.
- **D3:** C001-IF-003 says what `event.type` accepts and why `error` never appears; C001-IF-014 §5
  names both exclusions.
- **D4:** C001-COMP-002 owns request assembly (`10-spec/60-architecture/architecture.md:60`), which
  TS-02096 now names.
- **D5:** Round 26 records Q-streamevent-01 with three options, two rejected candidates and the
  answer (`questions-log.md:739-749`).
- **O1 to O3:** check 5; TR-05 is at 100 %.

Spec dimensions of the findings of this verification:

| Dimension | Findings |
|---|---|
| Testability | CR-59 |
| Traceability | CR-60 |

### Fix verification of CR-56 to CR-58 — why no further findings
With two findings, each rubric section applied gets a paragraph.

- **Stories.** No story text changed (`git diff`). C001-US-0105 still lists C001-REQ-0123, and
  nothing else in the set touches a story.
- **Requirements.** Only C001-REQ-0123 changed. Its exclusions match C001-IF-014 §5 and §7 and the
  schema. Its rationale and C001-TS-01112 leave one reading: every event except `ping` and
  `error`. C001-REQ-0117, 0125 and 0126 were read against it, and none contradicts the change:
  - 0117 is the same forward-compatibility rule for messages, and the rationale cites it;
  - 0125 still closes a cut stream;
  - 0126 keeps stream events off by default.
- **Acceptance.** The new scenarios are concrete and observable through the message stream and the
  schema. TS-02096 now states its level, its table and its outcome (CR-58). The `n/a` cells of the
  C001-REQ-0123 row keep credible reasons. The one gap is the `error` exclusion (CR-59).
- **Domain, interfaces, architecture.** The schema change is consistent in itself (check 1), with
  C001-IF-014 §5 and §7 (check 2), and with C001-IF-002 §3, whose `event` holds any JSON. No
  entity, lifecycle or component changed.
- **DoD and index.** The DoD preamble now names both `@unit` capabilities, and TR-05 is at 100 %.
  The one gap is the index counts (CR-60).

### Fix verification of CR-56 to CR-58 — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-56 to CR-60. This supersedes "G2 readiness (D-014 and D-015)" above.

- Before the re-approval: CR-59 (test designer) and CR-60 (spec writer) are small edits for the
  same pass. Neither needs P-01.
- At the re-approval, P-01 sees:
  - the open `event.type` of C001-IF-003 (Q-streamevent-01): it accepts any type except `error`,
    so the schema no longer catches a misspelt event type;
  - `ping` valid in the schema but never emitted (D-014; CR-56);
  - C001-TS-02096 checked below the system boundary (D-015; CR-58).
- D-014 and D-015 stay open in `change.md` until G2 and G3 are approved again (Round 25).
- Earlier findings other than CR-56 to CR-58 keep their last recorded status; this verification
  did not re-check them.

## Revision re-review — implementer hand-off revision (2026-12-02)

**Fix verification.** The same day's verification of the fixes for CR-43 to CR-51, and of the IDs
added since, is the sub-section "Fix verification (2026-12-02)" after "G2 readiness after the
revision" below. It resolves CR-43 to CR-51, adds the minors CR-52 to CR-55 and supersedes that
readiness statement.

**Scope.** This is a focused re-review of the 10-spec revision opened on 2026-12-02 (Gate log:
"Fix open defects D-002, D-003, D-005 to D-011; ratify the decisions taken in code (hand-off §3);
settle the spec questions of hand-off §4; apply the plan edits of §5"). It covers the IDs that the
revision changed or added and the IDs linked to them, nothing else. The set is in the frontmatter.
It comprises:
- the changed requirements C001-REQ-0117, 0118, 0144, 0209, 0219, 0232, 0506, 0627, 0635, 0717,
  0720, 0749, 0764 (rationale only) and 0768, with their AC;
- the changed scenarios C001-TS-01033, 01074, 01087, 02020, 0511, 0512, 0725, 0729, 0734 and
  0788, and the new scenarios C001-TS-01109 to 01111, 02095 to 02099, 0687 to 0691 and 07503 to
  07505;
- interfaces:
  - C001-IF-001 §13 (`Error::Protocol`, the two `From` conversions, the scope note);
  - C001-IF-002 §1 ("`None` and `null`", "Unknown fields", "Errors"), §4 (`StatusMessage`) and §7;
  - C001-IF-010 §5 (update locks);
  - C001-IF-011 §2 and §9;
  - C001-IF-012 §1, §9, §10 and §11;
  - C001-IF-014 §3 (thinking) and §6;
  - C001-IF-015;
  - errors.md ERR-CFG-011, ERR-INP-002, ERR-TOOL-020, ERR-TOOL-022, ERR-TOOL-025 and ERR-DIAG-009;
- architecture C001-COMP-003 and C001-COMP-013, the §4 data table, §6.2 and the dependency
  diagram; domain model §2.13; the glossary entries "Lexical form", "Resolved form", "Price tier",
  "Prompt tokens" and "Model table";
- the linked IDs read for consistency: C001-REQ-0119, 0134, 0138, 0205, 0227, 0230, 0617, 0618,
  0620, 0621, 0624, 0625, 0629, 0712, 0715, 0719, 0725, 0738, 0757, 0763, 0767, 0834 and 1004;
  C001-TS-01065, 02036, 0643, 0648, 0686, 0728, 0789 and 0790; the stories, DoD items, NFR,
  constraints and components of the frontmatter.

Not in the set:
- 20-plan: the plan edits of hand-off §5, the "mode change" text of C001-T-007, and the test-plan
  mapping that ran in parallel;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, whose IDs the revision does not touch.

P-01's decisions taken as final:
- questions-log Rounds 17 to 20: Q-revscope-01, Q-errscope-01, Q-budgetrow-01, Q-callbackrows-01
  as amended by Q-callbackrows-02, Q-keyhelpertext-01, Q-envexit-01, Q-modeltable-01,
  Q-suggestforms-01, Q-ratifycode-01, Q-serdeasbuilt-01, Q-modechangemsg-01, Q-ruleparens-01 and
  Q-diagserde-01;
- the decision on D-011 as the message of commit `f254486` quotes it (its record is CR-48).

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`:
  - at the start, 16 errors, all TR-08 for the 16 new scenarios. Expected, because the test plan
    was mapped in parallel; not reported as findings;
  - at the end, 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 456 REQ, 456 AC with scenarios, 16
  NFR, 964 TS mapped, 132 tasks); "open items: 4", none of them in 10-spec.
- `git diff HEAD` of the 10-spec files; `git show --stat f254486`.

**Limitations.**
- Not run; taken from documentation or source as the critic knows them:
  - the error blocks of the web search tool in CR-43: in a response with HTTP 200, a failed search
    is a `web_search_tool_result` block whose content holds an `error_code` (`max_uses_exceeded`,
    `too_many_requests`, `invalid_input`, `query_too_long` or `unavailable`). Not re-checked
    online in this review;
  - the wake-up behaviour of `flock` on Linux and macOS in CR-48.
- Code was read only as supporting evidence for "as built" statements:
  `crates/oxigent-tools/src/web_search.rs`, `crates/oxigent-tools/src/web_fetch/fetch.rs` and
  `crates/oxigent-core/src/permission/path.rs`.
- The JSON Schema was read, not validated by a tool; the signature sheets were read, not compiled.
- Not re-read: the unchanged requirements of the touched capabilities, the state machines, the
  research notes and 20-plan.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 2 | 7 |

- **Major:**
  - CR-43: a WebSearch response that holds result blocks and one error block (for example
    `max_uses_exceeded` after the 8 searches of C001-REQ-0621) fails the whole call as
    `server_tool_unavailable` and drops the results, against C001-REQ-0620 and C001-REQ-0625.
    Owner: P-01 (Q-websearcherr-01), then the architect, the spec writer and the test designer.
  - CR-44: C001-REQ-0144 requires a `From` conversion from each public error type of
    `oxigent-protocol`; C001-IF-001 §13 gives `IdParseError` none. Owner: spec writer.
- **Minor:**
  - CR-45: the cache and web-search prices under a price tier (spec writer).
  - CR-46: the suggestion for a call that an ask rule sends to the callback (spec writer).
  - CR-47: the text and the anchor of the resolved form, on Windows and under a linked working
    directory (architect).
  - CR-48: the D-011 fairness claim and the record of P-01's decision (architect, conductor).
  - CR-49: bare deny rules added after the session starts (spec writer).
  - CR-50: two texts ratified as built that no scenario checks (test designer).
  - CR-51: the index counts and one decision citation (spec writer, test designer).

After the fix verification of the same day, all nine are resolved and four new minors are open
(CR-52 to CR-55; "Fix verification — summary").

### Earlier findings re-checked
| Finding | Status after this revision | Evidence |
|---|---|---|
| CR-42 | partly resolved | Settled: the statement of C001-REQ-0635 now holds "not already refused for its HTTP status (C001-REQ-0617) or its `Content-Type` header (C001-REQ-0618)" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`); the media-type text wins for a response refused for both (`10-spec/50-interfaces/builtin-tools.md:476-480`; `10-spec/50-interfaces/errors.md:78`), shown by C001-TS-0687 (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:849`). Open: (a) the statement does not exclude a redirect that C001-REQ-0614 follows or C001-REQ-0615 reports, which IF-012 §10 decides first ("1. a redirect status (C001-REQ-0614, C001-REQ-0615;", `builtin-tools.md:474`); (b) the absent `Accept-Encoding` header and "before its body is read" are still stated only in the rationale and the interface, while C001-AC-0635.1 (`acceptance.md:827`) and C001-TS-0686 (`:875`) test them. Owner: spec writer |
| CR-36 | partly resolved, unchanged | The row "unsets the report variable" of C001-TS-0557 (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:470`) still checks neither standard error nor a command that leaves `set -e` or `set -u` in force. Owner: test designer |
| CR-37 | open, unchanged | The statement of C001-REQ-0525 is unchanged (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`) |
| CR-38 | open, unchanged | C001-REQ-0531 still holds both outcomes under one SHALL (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`) |
| CR-39 | open, unchanged | In CAP-05 acceptance the revision changed only C001-TS-0511 and C001-TS-0512 (`git diff HEAD`) |
| CR-40 | open, unchanged | The revision does not touch CAP-12 |
| CR-41 | open, unchanged | "(C001-REQ-0834 as amended" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:349`; the list of endings of C001-REQ-0528 is unchanged (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:161`) |
| CR-9, CR-19, CR-20, CR-22 | not re-reviewed | outside the revision set |

### Brief-specific checks
1. **Decisions of Rounds 17 to 20.**

   | Decision | Applied in | Result |
   |---|---|---|
   | Q-revscope-01 | the scope of this revision | consistent |
   | Q-errscope-01 (D-003) | C001-REQ-0144; C001-IF-001 §13; C001-IF-002 §1 "Errors"; ERR-INP-002, ERR-CFG-011; C001-TS-01087, C001-TS-01109 | consistent, except `IdParseError` (CR-44) |
   | Q-budgetrow-01 (D-005) | the spent-budget row of C001-TS-01074 is gone (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:927-930`) | consistent. The budget cause of C001-REQ-0138 now has no scenario of its own: C001-TS-01065 checks the refused turn, not the closed call. P-01 accepted that with the answer |
   | Q-callbackrows-01, Q-callbackrows-02 (D-006, D-007) | rows 2 and 4 of C001-TS-0788 and the note under it | consistent (check 4); the note cites only the first answer (CR-51) |
   | Q-keyhelpertext-01 (D-009) | C001-REQ-0209, ERR-DIAG-009, C001-TS-02020 | consistent: the three rows check the code, the source text and the absence of both canary parts |
   | Q-envexit-01 (D-010) | C001-REQ-0506, C001-IF-012 §9, C001-TS-0511, C001-TS-0512 | consistent (check 5) |
   | Q-modeltable-01 (D-002) | C001-IF-015; C001-REQ-0219, C001-REQ-0232; C001-IF-014 §3; domain model §2.13; glossary; C001-TS-02095 to 02099 | consistent; the tier wording of the statement is CR-45 |
   | Q-suggestforms-01 (D-008) | C001-REQ-0749, C001-REQ-0768, C001-IF-011 §9, glossary, C001-TS-07504, C001-TS-07505 | consistent; CR-46 and CR-47 |
   | Q-ratifycode-01 | seven items (check 6) | CR-43, CR-49, CR-50 |
   | Q-serdeasbuilt-01 | C001-REQ-0117, C001-REQ-0118, C001-IF-002 §1, C001-TS-01033, C001-TS-01110, C001-TS-01111 | consistent: the fields written as `null` are those that the message schema requires (`10-spec/50-interfaces/message.schema.json:314, 343, 406, 494`) |
   | Q-modechangemsg-01 | C001-IF-002 §4 `StatusMessage` | consistent with C001-REQ-0712 and C001-REQ-1004: a status message without `permission_mode` and with `status: None` ends compacting |
   | Q-ruleparens-01 | C001-IF-011 §2 grammar and "Parentheses"; C001-TS-0734 rows; C001-TS-07503 | consistent: `Bash(echo ( )`, `Bash(echo ))` and `Read(//a)(//b)` fail the grammar, `Bash(echo (x))` parses |
   | Q-diagserde-01 | C001-IF-002 §7 "Text and serde form"; architecture §6.2 | consistent; it overrides the "serde form" wording of the Q-serdeasbuilt-01 option. The 15 `DiagnosticCode` variants match ERR-DIAG-001 to ERR-DIAG-015 |

2. **Defects.** Each is resolved by the text. All stay `open` in `change.md` until
   `sdd defect close`, which is the conductor's step.

   | Defect | Resolution in the text | Result |
   |---|---|---|
   | D-002 | `reviewed`, `thinking.disabled`, `price_tiers` and `PriceTier` (`10-spec/50-interfaces/model-table.schema.json:10-15, 44-47, 74-92`); C001-REQ-0219, C001-REQ-0232; C001-TS-02095 to 02099 | resolved; CR-45 |
   | D-003 | the scope of C001-REQ-0144 and C001-TS-01087; the conversions of C001-IF-001 §13 | resolved; CR-44 |
   | D-005 | row dropped | resolved |
   | D-006, D-007 | rows 2 and 4 of C001-TS-0788 rewritten | resolved (check 4) |
   | D-008 | one rule per path form | resolved; CR-46, CR-47 |
   | D-009 | "`key helper <credential source> took longer than 10 s`" (`10-spec/50-interfaces/errors.md:127`) | resolved |
   | D-010 | `env` stripped for the exit-code rule only (`10-spec/50-interfaces/builtin-tools.md:342-349`) | resolved |
   | D-011 | blocking wait in the lock queue for up to 5 s (`10-spec/50-interfaces/storage-layout.md:91-100`) | resolved in the text; CR-48 |

3. **"Prompt tokens" is defined identically** in the rationale of C001-REQ-0232
   (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:331`), the glossary
   (`10-spec/40-domain/glossary-delta.md:84`), C001-IF-015 ("`input_tokens +
   cache_read_input_tokens + cache_creation_input_tokens`", `model-table.schema.json:75`) and
   C001-TS-02097.
   - In each row of C001-TS-02097 (`acceptance.md:1160-1164`) the prompt value equals input plus
     cache read plus cache creation. The output of 2000 never counts: row 5 would exceed 100 000
     with it.
   - The threshold is exclusive everywhere: "exceed" (glossary `:77`, schema `:75`), "more prompt
     tokens than this" (schema `:87`), and 100 000 prices at base (`acceptance.md:1161`).
   - C001-TS-02098 prices each request of a turn at its own tier, as the statement says.
   - Which prices a tier replaces is CR-45.
4. **C001-TS-0788 against the step order of C001-REQ-0715**
   (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`). Every row reaches the
   callback once and is then denied on the changed input (C001-REQ-0767):
   - Row 1: the deny rule `Bash(rm *)` does not match "make test"; no ask rule; mode `default`
     approves nothing; no allow rule; `make` is not in the read-only set → step 6. The changed
     command "rm -rf build" matches the deny rule.
   - Row 2: `Edit(//work/proj/secrets/**)` does not match `/work/proj/a.txt`; a Write has no
     built-in approval → step 6. The changed path lies under `secrets/`, and Edit rules govern
     Write calls (C001-IF-011 §3).
   - Row 3: the Write lies inside the working directories, so the block-outside setting does not
     deny it at step 1 → step 6. `/etc/cron.d/job` lies outside.
   - Row 4: inside, so step 1 passes; the ask rule matches at step 2. `~/.ssh/id_ed25519` lies
     outside and is denied by the setting at step 1. Ask rules are not evaluated again
     (C001-TS-0789), which does not matter here.
5. **C001-REQ-0506 `env` stripping against C001-IF-011 §4.3.** Consistent.
   - C001-IF-011 §4.3 is unchanged: "Not stripped: `npx`, `docker exec`, `direnv exec`, `env`,
     `sudo`, `xargs` with options." (`10-spec/50-interfaces/permission-rules.md:106`).
   - C001-IF-012 §9 strips a leading `env` without options for the exit-code rule only
     (`builtin-tools.md:342-349`). The statement and rationale of C001-REQ-0506
     (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:67-68`) say the same.
   - C001-TS-0511 keeps `env -u FOO diff …` an error (`acceptance.md:150`); C001-TS-0512 accepts
     the two `env` rows (`:179-180`).
   - Edge, not a finding: `env FOO=1 timeout 5 grep …` is decided on `timeout`, because §9 takes
     "the first word after them" and runs no second wrapper pass. The interface defines it.
6. **The seven decisions of Q-ratifycode-01.**
   - The pinned tool version `web_search_20250305`: C001-IF-014 §6, C001-IF-012 §11,
     C001-COMP-013. No scenario checks it (CR-50).
   - The media-type text for a response refused for both media type and coding: C001-REQ-0635,
     C001-IF-012 §10, ERR-TOOL-022, C001-TS-0687. Settles that part of CR-42.
   - The failure kinds of secondary requests: C001-IF-012 §10 and §11, ERR-TOOL-020,
     ERR-TOOL-025, C001-TS-0688 to 0690. The error-block rule is CR-43.
   - The WebFetch proxy failure text: ERR-TOOL-020. No scenario checks it (CR-50).
   - The star check before the grammar: C001-REQ-0720, C001-IF-011 §2, C001-TS-0729,
     C001-TS-0734. Consistent with C001-REQ-0719 and C001-REQ-0725.
   - The session's secondary-request ledger: C001-REQ-0627, C001-COMP-003, C001-COMP-013, the §4
     data table, C001-IF-012 §10 and §11, C001-TS-0691. C001-TS-0691 matches C001-REQ-0230 (usage
     per turn: 2300 input and 240 output tokens).
   - The bare-deny filter after registration: C001-REQ-0717, C001-IF-012 §1, C001-TS-0725. Later
     deny rules are CR-49.

### CR-43 — A WebSearch response that holds results and one error block fails the whole call and drops the results
- **Severity:** major
- **Refs:** C001-REQ-0620, C001-REQ-0625, C001-REQ-0621, C001-AC-0625.1, C001-TS-0690, C001-IF-012
- **Evidence:**
  - "WHEN the permission engine allows a WebSearch call, THE WebSearch tool SHALL return the title and URL of each result of a secondary Messages API request that carries the call's `query` and the server-side web search tool." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:271`
  - "THE WebSearch tool SHALL limit the server-side web search tool of its request to at most 8 searches." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:279`
  - "IF the Messages API rejects the server-side web search tool for the account or the model, THEN THE WebSearch tool SHALL return an error result that states the cause the API reported." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:312`
  - "the request answered HTTP 400, the text holding the API's message; or a `web_search_tool_result` block holding an error, the text holding its `error_code`;" — `10-spec/50-interfaces/builtin-tools.md:539-540`
  - The remediation of ERR-TOOL-025: "Use a model and account with web search" — `10-spec/50-interfaces/errors.md:81`
  - "| an error in the result block  | status 200 and a web_search_tool_result block holding an error with the error_code "unavailable"    | unavailable                             |" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1290`. This is the only error-block row.
  - As built (supporting evidence): `crates/oxigent-tools/src/web_search.rs:220-225` returns "Web search is unavailable: {code}" at the first error block, and the results collected so far are dropped.
- **Why it matters:**
  - The API reports a failed search inside a response with HTTP 200, as a `web_search_tool_result`
    block with an `error_code`: `max_uses_exceeded`, `too_many_requests`, `invalid_input`,
    `query_too_long` or `unavailable`. These are errors of one search, not a rejection of the tool
    for the account or the model.
  - `max_uses_exceeded` is reachable by design. C001-REQ-0621 caps the request at 8 searches, so a
    model that tries a ninth gets that block after up to 8 result blocks.
  - The ratified rule then:
    - returns an error result and drops every result already received, against C001-REQ-0620;
    - tells the model "Web search is unavailable", with a remediation about the account and the
      model. The condition of C001-REQ-0625 does not cover the case.
  - No scenario has a response with results and an error block, so nothing shows the outcome.
  - P-01 ratified the rule as built (Q-ratifycode-01), but the question text named only "secondary-
    request failure kinds", not this case. Changing it changes code, so the choice is P-01's.
- **Suggested fix:**
  - Put Q-websearcherr-01 to P-01 (questions block of this review).
  - With the recommended answer:
    - in C001-IF-012 §11 and ERR-TOOL-025, return the results when at least one result block
      holds results, and ignore the error blocks;
    - give an error result naming the `error_code` only when no result arrived;
    - add a C001-TS-0690 row with result blocks followed by a `max_uses_exceeded` block, expecting
      the results.
  - With the as-built answer: widen C001-REQ-0625 to every error block of the search response,
    limit C001-REQ-0620 to responses without one, and reword the remediation of ERR-TOOL-025.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-44 — C001-REQ-0144 requires a From conversion from each public error type of oxigent-protocol, and C001-IF-001 §13 gives IdParseError none
- **Severity:** major
- **Refs:** C001-REQ-0144, C001-AC-0144.1, C001-TS-01109, C001-IF-001, C001-IF-002
- **Evidence:**
  - "THE SDK SHALL report every error of the public functions and streams that the `oxigent` crate defines, including error items of the message stream, as a variant of one public error enum that implements `std::error::Error`, is `Send`, `Sync` and `'static`, and converts with `From` from each public error type of `oxigent-protocol`." — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:375`
  - "The fallible items of this crate return its own error types: `IdParseError` (§2), `ProtocolError` (§3), `RuleParseError` (§6)." — `10-spec/50-interfaces/oxigent-protocol-api.md:51-52`
  - "`IdParseError` has no conversion: the facade takes session IDs as text (`resume`, §3), and an ID that is not a UUID is `Error::SessionNotFound` (ERR-SES-001)." — `10-spec/50-interfaces/oxigent-api.md:772-773`
  - The examples of C001-TS-01109 hold `ProtocolError` and `RuleParseError` only — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1062-1072`
  - The option P-01 chose: "protocol errors convert into `oxigent::Error` with `From`." — `10-spec/questions-log.md:493`
- **Why it matters:**
  - `IdParseError` is a public error type of `oxigent-protocol` (`FromStr for SessionId` and
    `MessageId`), and `oxigent` re-exports it (C001-IF-001 §1). Read literally, the statement
    requires `From<IdParseError> for Error`, for which §13 has no variant.
  - C001-T-018, which D-003 blocked, implements this requirement. An implementer who follows the
    statement adds a conversion that the interface rules out; one who follows the interface fails
    a review against the statement.
  - The exception is the architect's refinement of Q-errscope-01. P-01 sees it only in the
    interface.
- **Suggested fix:**
  - End the statement with "and converts with `From` from the `ProtocolError` and
    `RuleParseError` types of `oxigent-protocol`".
  - Record in the rationale why `IdParseError` has no conversion (C001-IF-001 §13), and present
    the refinement at the G2 re-approval.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-45 — C001-REQ-0232 takes every price from the tier, while C001-IF-015 and C001-TS-02097 keep the base cache and web-search prices
- **Severity:** minor
- **Refs:** C001-REQ-0232, C001-AC-0232.1, C001-TS-02097, C001-IF-015
- **Evidence:**
  - "THE SDK SHALL compute the total estimated cost in USD of a session as the sum, over its model requests, of each token count and web-search request count multiplied by the price that the release's model table gives for that model, taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:330`
  - "is priced, for all its input and output tokens, at the input and output prices of the tier with the highest such threshold; cache and web-search prices stay those of prices." — `10-spec/50-interfaces/model-table.schema.json:75`
  - "a model request whose prompt tokens exceed the threshold is priced with the tier of the highest threshold it exceeds" — `10-spec/40-domain/glossary-delta.md:77`
  - "+ cache read <cache_read> × the base cache_read price + cache creation <cache_creation> × the base cache_write_5m price" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:1156`
- **Why it matters:**
  - A tier holds input and output prices only (`PriceTier`, `model-table.schema.json:83-92`).
    Read literally, the statement takes the cache-read, cache-write and web-search prices "from
    the price tier" as well, where the tier has none. The glossary says the request "is priced
    with the tier".
  - A tester who works from the statement or the glossary cannot derive the formula of
    C001-TS-02097. The rule that the other prices stay at base is stated only in the schema
    description.
  - Minor: the scenario states the formula exactly, and P-01's answer named "input/output prices".
- **Suggested fix:** Say in the statement "its input and output tokens multiplied by the prices of
  the price tier that the request's prompt tokens fall in, where the table gives price tiers for
  that model, and its other counts by the model's base prices", and add the same clause to the
  glossary entry "Price tier".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-46 — C001-REQ-0749 promises an approving suggestion for calls that an ask rule sends to the callback, which no allow rule can approve
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0715, C001-AC-0749.1, C001-TS-0788, C001-TS-0728, C001-IF-011
- **Evidence:**
  - "WHEN the permission engine calls the permission callback for a call that does not target a protected path, THE permission engine SHALL include at least one suggested permission update that would approve the same call if applied," — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`
  - "(2) a matching ask rule sends it to the ask outcome; (3) the permission mode approves it (C001-REQ-0704, C001-REQ-0706); (4) a matching allow rule approves it;" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`
  - "| Read outside the working directories | `AddRules { Allow, [Read(//<absolute path of the file>)] }` |" — `10-spec/50-interfaces/permission-rules.md:236`. The table (`:232-239`) has no row for a Read inside the working directories, and `RemoveRules` and `SetMode` are never suggested (`:254-255`).
  - Row 4 of C001-TS-0788 reaches the callback through "the ask rule "Read(//work/proj/a.txt)"" for "a Read call on "/work/proj/a.txt"" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1324`. The ask row of C001-TS-0728 does the same for a Read of `/work/proj/notes.txt` under the ask rule `*` (`:465`).
- **Why it matters:**
  - An ask rule decides at step 2, before the mode at step 3 and any allow rule at step 4. No
    update of the kinds §9 may suggest approves such a call, so the statement cannot be met.
  - The revision makes the case routine: Q-callbackrows-02 routes row 4 of C001-TS-0788 through
    an ask rule on purpose, and the new two-form clause of the statement covers that same Read.
  - For a Read inside the working directories, §9 defines no suggestion at all.
  - In the CLI app, "allow always" then saves a rule that never takes effect, and the user is
    asked again.
  - Minor: the outcome is a repeated prompt, which is the safe direction.
- **Suggested fix:**
  - Limit the statement to "a call that no ask rule sent to the ask outcome".
  - State in C001-IF-011 §9 what the callback receives for the other calls, for example no
    suggestion.
  - Add a scenario: under the ask rule `Read(//work/proj/a.txt)`, the callback receives that
    suggestion list.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-47 — The text of the resolved form on Windows, and the anchor of a /p rule per form, are left to the code, while the two-form suggestion writes and compares them
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0768, C001-REQ-0738, C001-TS-07504, C001-TS-07505, C001-IF-011
- **Evidence:**
  - "2. **Resolved form:** for an existing path, `std::fs::canonicalize` of it." — `10-spec/50-interfaces/permission-rules.md:211`
  - "the suggested update holds one rule per form: the rule of the table above for the lexical form, then the rule the same table gives for the resolved form, where a path relative to the primary working directory is taken relative to the resolved form of that directory; both are written and escaped as above. When both forms give the same rule text, the update holds it once." — `10-spec/50-interfaces/permission-rules.md:248-251`
  - "`/p` relative to the primary working directory" — `10-spec/50-interfaces/permission-rules.md:62`
  - "on Windows the `\\?\` prefix is removed when the remainder is a drive path, and the drive letter is upper case." — `10-spec/50-interfaces/storage-layout.md:51-52`. This rule applies to the project key only.
  - "Path examples use POSIX form; on Windows the same scenarios run with drive-letter paths." — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:22`
  - As built (supporting evidence): `crates/oxigent-core/src/permission/path.rs:9-10` holds both forms "on Windows without the `\\?\` prefix of a drive path and with an upper-case drive letter".
- **Why it matters:**
  - On Windows, `std::fs::canonicalize` returns a `\\?\C:\…` path with the on-disk letter case.
    Taken as written in §8, the two forms differ for every Windows path, and the second rule of the
    update carries the verbatim prefix. The code strips it; C001-IF-011 does not say so, and
    C001-TS-07504 and C001-TS-07505 run on Windows without stating the expected rule texts.
  - A path that differs from its resolved form only in letter case gives two rules that differ only
    in case. Whether "the same rule text" compares under the case rule of §6 is not said.
  - "Holds it once" relies on a `/p` rule matching each form against the same form of the primary
    working directory. §3 and §8 do not say which form anchors it. Under a primary working
    directory that is itself reached through a link (macOS temporary directories under `/var`),
    the single rule approves the call only with that anchoring.
- **Suggested fix:** State in C001-IF-011 §8:
  - the text of both forms: the prefix rule of C001-IF-010 §3, the drive-letter case, `/`
    separators, and how a drive path is written in a `//` rule;
  - that "the same rule text" compares under the case rule of §6;
  - that a `/p` pattern is anchored at the same form of the primary working directory as the path
    it is matched against.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-48 — D-011: the fairness claim is not guaranteed by the Unix lock, and P-01's decision is recorded in no spec artifact
- **Severity:** minor
- **Refs:** C001-REQ-0764, C001-REQ-0763, C001-TS-0790, C001-IF-010
- **Evidence:**
  - "when the lock is held, it waits for the exclusive lock (a blocking wait in the operating system's lock queue) for up to 5 s, so waiting writers are served in turn and a writer saving back to back cannot starve another (defect D-011, decided by P-01 on 2026-12-02; code `f254486`)." — `10-spec/50-interfaces/storage-layout.md:92-95`
  - "(lock file, a blocking wait in the operating system's lock queue for up to 5 s, so that writers saving back to back cannot starve a waiting one: defect D-011)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:565`
  - "(`std::fs::File::try_lock`, `flock` on Unix, `LockFileEx` on Windows)" — `10-spec/50-interfaces/storage-layout.md:86`
  - "the 10-spec questions log and the decision on defect D-011:" — `10-spec/60-architecture/architecture.md:359`. Rounds 17 to 20 (`10-spec/questions-log.md:475-631`) hold no question on D-011. The only record of P-01's words is the message of commit `f254486`: "P-01 decision on D-011 (2026-12-02): "make waiting writers take turns fairly, or use a blocking lock wait"".
- **Why it matters:**
  - On Unix, `flock` hands a released lock to no waiter. It wakes the blocked waiters, which then
    race for the lock with the process that released it. A writer that saves again at once can
    still win. "Served in turn" and "cannot starve" therefore hold only where the lock queue grants
    in request order. C001-TS-0790 also runs on Linux and macOS, under the same 5 s deadline.
  - The interface and the rationale cite a P-01 decision that a reader of the spec cannot find.
    The other answers of this revision are recorded verbatim in the questions log.
  - Minor: the blocking wait removes the 50 ms polling gap behind the six failures, all on the
    Windows runner.
  - Verification: the `flock` behaviour comes from the Linux and BSD lock implementations as the
    critic knows them. It was not run.
- **Suggested fix:**
  - Reword both places to "waits in the operating system's lock queue for up to 5 s, so that a
    waiting writer is woken as soon as the lock is released", or name the platforms on which the
    claim holds once C001-T-031 has checked them.
  - Record P-01's D-011 decision verbatim, in the questions log or in the defect's resolution when
    it is closed, and cite that record instead of "decided by P-01 on 2026-12-02".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51"); its consequence for C001-TS-0790 is CR-55

### CR-49 — C001-REQ-0717 removes a tool for any bare deny rule, while C001-IF-012 §1 filters the definitions once at registration
- **Severity:** minor
- **Refs:** C001-REQ-0717, C001-AC-0717.1, C001-REQ-0834, C001-REQ-0757, C001-REQ-0227, C001-IF-012
- **Evidence:**
  - "WHERE a deny rule names a tool without a specifier, THE runtime SHALL omit that tool from the tool definitions sent to the model." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:163`
  - "The rule applies once every built-in tool is registered, so the init message lists only the tools still offered (C001-REQ-0119)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:164`
  - "The definitions are filtered once, after every selected built-in tool and every custom tool is registered" — `10-spec/50-interfaces/builtin-tools.md:22-23`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
- **Why it matters:**
  - A bare deny rule can arrive after registration: through a settings file edited during the
    session (C001-REQ-0834), or through a callback's session update that adds the rule `WebFetch`
    to deny (C001-REQ-0757).
  - The statement then requires the tool to leave the definitions. The interface keeps it there,
    and the rule denies its calls. A tester who works from the statement fails the behaviour that
    P-01 ratified (Q-ratifycode-01).
  - The interface's rule is the better one: it keeps the cached prefix of C001-REQ-0227 stable.
  - Minor: both readings deny the call.
- **Suggested fix:**
  - Say in the statement "a deny rule in force when the session starts".
  - State in the rationale of C001-REQ-0834 that a bare deny rule added later denies calls without
    changing the tool definitions.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-50 — Two texts ratified as built have no scenario: the WebFetch proxy failure text and the pinned web search tool version
- **Severity:** minor
- **Refs:** C001-REQ-0617, C001-REQ-0629, C001-AC-0629.1, C001-REQ-0620, C001-TS-0643, C001-IF-014, C001-NFR-003
- **Evidence:**
  - "`Fetch failed: proxy <host>: <cause>` (`<host>`: the proxy URL's host, without port or user info)" — `10-spec/50-interfaces/errors.md:76`
  - "**Version pinned: `web_search_20250305`** (Q-ratifycode-01, ratified by P-01 in Round 18 of the 10-spec questions log; code `c50e7b1`;" — `10-spec/50-interfaces/messages-api-usage.md:149-150`
  - "Then the server-side web search tool declared in the secondary request carries a maximum of 8 uses" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1218`
  - A search of the acceptance files finds no scenario with "Fetch failed: proxy" or with "web_search_2025".
- **Why it matters:**
  - The proxy text exists so that a proxy URL with credentials never reaches the model
    (C001-NFR-003). No scenario gives the opt-in with an unreachable proxy whose URL holds user
    information, so neither the text nor the absence of the password is checked. `<cause>` is
    free text.
  - The tool version is now a spec fact that P-01 ratified. A later change of the declared `type`
    would still pass every scenario.
- **Suggested fix:**
  - Add a row or scenario to C001-AC-0629.1: the opt-in, and `HTTP_PROXY` naming an `http` URL
    with user `user` and password `s3cret` at `127.0.0.1` on a closed port. The result is
    `network_failure`, starts with "Fetch failed: proxy 127.0.0.1: ", and holds neither "s3cret"
    nor "user".
  - Add to C001-TS-0643 "and its type is "web_search_20250305"".
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### CR-51 — The index counts and one decision citation lag the revision
- **Severity:** minor
- **Refs:** C001-TS-0788, C001-AC-0767.1, C001-CAP-01, C001-CAP-02, C001-CAP-06, C001-CAP-07
- **Evidence:**
  - "| TS | 948 |" — `10-spec/00-index.md:107`; `sdd trace 001` maps 964.
  - The TS column reads 108, 94, 86 and 101 for C001-CAP-01, 02, 06 and 07 (`10-spec/00-index.md:58, 59, 63, 64`); the revision adds 3, 5, 5 and 3 scenarios.
  - "All counts date from the critic fixes of spec step 7 of the C001-T-100 revision (2026-11-29)." — `10-spec/00-index.md:93`
  - "Every row reaches the permission callback before the changed input is checked (C001-REQ-0715, defects D-006 and D-007, Q-callbackrows-01)" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1326-1327`, while Q-callbackrows-02 "amends Q-callbackrows-01 for row 4" — `10-spec/questions-log.md:615`
- **Why it matters:**
  - P-01 navigates the G2 re-approval from the index.
  - The note under C001-TS-0788 cites the answer that row 4 no longer follows.
- **Suggested fix:**
  - Set the TS counts to 964, and to 111, 99, 91 and 104, and date the note at `:93` from this
    revision.
  - Cite Q-callbackrows-02 for row 4 in the note under C001-TS-0788.
- **Status:** resolved at the 2026-12-02 fix verification (table "Fix verification — status of
  CR-43 to CR-51")

### Rubric (revision set)
The rows apply to the reviewed set only. The plan and ideation-readiness rubrics do not apply to
this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-45, CR-47 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-47 |
| requirements | R7 Consistent | CR-43, CR-44, CR-46, CR-49 |
| requirements | R8 Feasible | CR-46 |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-43, CR-50 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed in the revision |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | CR-43 |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | CR-48 |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-51 |

Notes on the rows marked pass:
- **S4:** TR-01 is at 100 %. The changed requirements keep their stories: C001-US-0104, 0109,
  0202, 0204, 0207, 0501, 0601, 0602, 0703, 0706 and 0707.
- **R1:** C001-REQ-0118 keeps one property, the JSON round trip, and says which unknown fields it
  keeps; C001-REQ-0749 and C001-REQ-0768 each describe one suggestion; C001-REQ-0209 one warning.
- **R2:** the scope of C001-REQ-0144 is checked through rustdoc JSON (C001-TS-01087), its
  conversions by compiling an application function (C001-TS-01109).
- **R4:** unwanted-behaviour for C001-REQ-0219, 0506, 0635 and 0720; event-driven for 0117, 0209,
  0749 and 0768; ubiquitous for 0118, 0144, 0232, 0627 and 0764; optional-feature for 0717.
- **R5:** the Rust names in C001-REQ-0117, 0118 and 0144 (`From`, `Usage`, `ToolResultBlock`, …)
  belong to the public API that the application observes. The ledger's module name stays in the
  architecture.
- **R9, R12:** each change cites its question or defect; no priority changed.
- **R10:** 10 seconds, 100 000 prompt tokens, 5 s.
- **N1 to N5:** no NFR changed. C001-NFR-003, linked through ERR-DIAG-009, keeps its canary test
  (C001-DOD-016) and review record (C001-DOD-017). C001-TS-02020 now keeps its canary out of both
  the command check and the warning.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one rule; the changed
  coverage cells cite scenarios or give reasons ("TS-02099; unpriced models are C001-REQ-0234").
- **A2:** values are concrete: token counts on both sides of 100 000, rule texts, error codes and
  model-table field values.
- **D1:** domain model §2.13 adds the review date, the disabled-thinking rule and the price tiers
  to `ModelTable`.
- **D4:** C001-COMP-003 holds the ledger and realizes C001-REQ-0627. C001-COMP-013 depends on
  C001-COMP-003 for the ledger only, in the direction that C001-CON-13 allows ("core ← tools"), and
  the diagram has the edge.
- **O1 to O3:** no requirement was added. C001-DOD-035 (review record) covers the new model-table
  fields under "thinking and effort support and prices".

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-47, CR-50 |
| Consistency | CR-43, CR-44, CR-46, CR-49 |
| Ambiguity | CR-45, CR-47 |
| Testability | CR-50 |
| Traceability | CR-48, CR-51 |
| Security (highest-risk areas) | CR-46, CR-50 |

### G2 readiness after the revision
**Not ready as is.** No blocker is open, but two majors are. Superseded by "Fix verification — G2
readiness" below.

Before the re-approval:
- P-01 answers Q-websearcherr-01 (CR-43; blocking). The architect, the spec writer and the test
  designer then apply the answer.
- Fix CR-44 (one clause of C001-REQ-0144).

The seven minors are small edits for the same pass: CR-47 and CR-48 for the architect, CR-50 for
the test designer, the rest for the spec writer. From the 2026-11-29 review, the scenario part of
CR-36, CR-37 to CR-41 and parts (a) and (b) of CR-42 stay open as minors. CR-9, CR-19, CR-20 and
CR-22 have not been re-reviewed since 2026-11-28, when CR-9 and CR-19 were open majors.

At the re-approval, P-01 sees the `IdParseError` exception (CR-44), the web search failure rule
(CR-43) and the D-011 fairness claim (CR-48).

**Reviewed set of the 2026-11-29 revision re-review and its fix verification.** The frontmatter
now holds this revision's set, so the earlier set is reproduced here. The sentences "The set is in
the frontmatter" and "appended at the end of the frontmatter list" in the two sections below refer
to this list: [C001-REQ-0153, C001-REQ-0154, C001-REQ-0203, C001-REQ-0204, C001-REQ-0221,
C001-REQ-0237, C001-REQ-0239, C001-REQ-0240, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326,
C001-REQ-0449, C001-REQ-0453, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512,
C001-REQ-0513, C001-REQ-0520, C001-REQ-0522, C001-REQ-0523, C001-REQ-0525, C001-REQ-0526,
C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530, C001-REQ-0608, C001-REQ-0609,
C001-REQ-0612, C001-REQ-0618, C001-REQ-0628, C001-REQ-0629, C001-REQ-0630, C001-REQ-0631,
C001-REQ-0632, C001-REQ-0633, C001-REQ-0634, C001-REQ-0767, C001-REQ-0769, C001-REQ-0770,
C001-REQ-0771, C001-REQ-0834, C001-REQ-0929, C001-REQ-0930, C001-REQ-1231, C001-REQ-1244,
C001-REQ-1248, C001-NFR-004, C001-NFR-016, C001-AS-01, C001-AS-02, C001-AS-03, C001-AS-04,
C001-AC-0239.1, C001-AC-0240.1, C001-AC-0303.1, C001-AC-0325.1, C001-AC-0326.1, C001-AC-0449.1,
C001-AC-0511.1, C001-AC-0512.1, C001-AC-0522.1, C001-AC-0527.1, C001-AC-0528.1, C001-AC-0529.1,
C001-AC-0530.1, C001-AC-0618.1, C001-AC-0628.1, C001-AC-0629.1, C001-AC-0630.1, C001-AC-0631.1,
C001-AC-0632.1, C001-AC-0633.1, C001-AC-0634.1, C001-AC-0834.1, C001-AC-1231.1, C001-AC-1248.1,
C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02088, C001-TS-02089, C001-TS-02090,
C001-TS-02091, C001-TS-03005, C001-TS-03050, C001-TS-03051, C001-TS-03052, C001-TS-03053,
C001-TS-03054, C001-TS-0494, C001-TS-0517, C001-TS-0519, C001-TS-0557, C001-TS-0558,
C001-TS-0559, C001-TS-0560, C001-TS-0561, C001-TS-0562, C001-TS-0563, C001-TS-0564,
C001-TS-0636, C001-TS-0661, C001-TS-0664, C001-TS-0665, C001-TS-0672, C001-TS-0673,
C001-TS-0674, C001-TS-0675, C001-TS-0676, C001-TS-0677, C001-TS-0678, C001-TS-0679,
C001-TS-0680, C001-TS-0681, C001-TS-0682, C001-TS-0683, C001-TS-0856, C001-TS-1332,
C001-TS-1334, C001-US-0201, C001-US-0301, C001-US-0405, C001-US-0502, C001-US-0503,
C001-US-0504, C001-US-0505, C001-US-0601, C001-US-0807, C001-US-1208, C001-DOD-002,
C001-DOD-003, C001-DOD-005, C001-DOD-006, C001-DOD-012, C001-DOD-018, C001-DOD-031,
C001-DOD-037, C001-IF-001, C001-IF-004, C001-IF-007, C001-IF-010, C001-IF-011, C001-IF-012,
C001-IF-014, C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-012,
C001-COMP-013, C001-COMP-015, C001-CON-16, C001-CON-19, C001-REQ-0241, C001-REQ-0531,
C001-REQ-0635, C001-REQ-0836, C001-REQ-0757, C001-REQ-1239, C001-AC-0241.1, C001-AC-0513.1,
C001-AC-0525.1, C001-AC-0531.1, C001-AC-0635.1, C001-AC-0757.1, C001-AC-0836.1, C001-AC-1239.1,
C001-TS-02092, C001-TS-02093, C001-TS-02094, C001-TS-04510, C001-TS-0565, C001-TS-0566,
C001-TS-0567, C001-TS-0568, C001-TS-0569, C001-TS-0684, C001-TS-0685, C001-TS-0686,
C001-TS-07501, C001-TS-07502, C001-TS-0857, C001-TS-0858, C001-TS-0859, C001-TS-0860,
C001-TS-1289, C001-TS-1290, C001-US-0205, C001-US-0506, C001-US-1210, C001-DOD-008, C001-IF-002,
C001-IF-003]

### Fix verification (2026-12-02)

**Scope.** This sub-section verifies the fixes for CR-43 to CR-51 and reviews the IDs added or
changed since the review above, with the IDs linked to them. The IDs added for this verification
are appended at the end of the frontmatter list, from C001-REQ-0772 on; the earlier IDs of the
list are unchanged. The set comprises:
- P-01's answers of questions-log Rounds 21 to 23 (Q-clistarrule-01, Q-websearcherr-01,
  Q-askrulesuggest-01, Q-bashredirsuggest-01) and defect D-012 in `change.md`;
- the changed requirements C001-REQ-0144, 0232, 0620, 0625, 0717 and 0749, the new
  C001-REQ-0772 with C001-AC-0772.1, and the rationales of C001-REQ-0764 and 0834;
- the glossary entries "Price tier" and "Web search error";
- interfaces: C001-IF-004 "Rule values"; C001-IF-012 §11 "Error blocks"; errors.md ERR-TOOL-020
  and ERR-TOOL-025; C001-IF-011 §3, §8 and §9; C001-IF-001 §8 and §13; C001-IF-010 §5;
  architecture §6;
- scenarios: the five rows of C001-TS-0690, the new C001-TS-0692, 0693, 1335 and 07507, and the
  two new rows of C001-TS-1282;
- the linked IDs read for consistency: C001-REQ-0621, 0715, 0729, 0732, 0736, 0738, 0741, 0763,
  0768, 1224 and 1235; C001-AC-0768.1, 1224.1 and 1235.1; C001-TS-0642, 0648, 0725, 0729, 0788,
  0790, 0791, 0793, 07504, 07505 and 1235; C001-US-0706, 1206 and 1208; C001-DOD-007 and 012;
  C001-COMP-005; C001-NFR-003.

P-01's answers of Rounds 21 to 23 are taken as final. D-012 is a deferral that P-01 chose
(Q-bashredirsuggest-01), so the exclusion it puts in C001-REQ-0749 is not a finding.

Not in the set:
- 20-plan (the C001-ADR-007 amendment, C001-T-130), read only for C001-T-130's note that the
  matcher already anchors relative patterns at both forms;
- CR-36 to CR-42, and CR-9, CR-19, CR-20 and CR-22, which keep their last status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 457 AC with scenarios, 16
  NFR, 968 TS mapped, 132 tasks); "open items: 4".
- `git diff HEAD` of the 10-spec files of the set.
- Read as supporting evidence for as-built statements only:
  `docs/handoffs/chg-001-spec-revision-handoff.md` §2 D-011;
  `crates/oxigent-core/src/permission/engine.rs` (`Inner::suggestions`, the protected-path check),
  `crates/oxigent-core/src/permission/bash/model.rs` (`SubCommand::stripped`) and
  `crates/oxigent-core/src/permission/suggest.rs` (`add_rules`).

**Limitations.**
- `git diff HEAD` holds the whole revision. The IDs changed since the review above come from the
  brief and were checked against the diff and against that review.
- Not run: the WebSearch error-block format (from the API documentation as the critic knows it, as
  in CR-43) and the wake-up order of `flock` and `LockFileEx` (CR-55, as in CR-48).
- Not re-read: the unchanged requirements of the touched capabilities, the state machines and
  20-plan.

### Fix verification — status of CR-43 to CR-51
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-43 | major | resolved | C001-REQ-0620: "ignoring every web search error of that request's response when the response holds at least one search result" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:271`); C001-REQ-0625 adds "or the response of the WebSearch tool's secondary request holds a web search error and no search result" (`:312`). C001-IF-012 §11 "Error blocks" (`10-spec/50-interfaces/builtin-tools.md:539-554`); ERR-TOOL-025: "An error block of a response with HTTP 200 is not this kind" (`10-spec/50-interfaces/errors.md:81`); glossary "Web search error" (`10-spec/40-domain/glossary-delta.md:137`). Rows 4 and 5 of C001-TS-0690 keep the results beside a `max_uses_exceeded` or `too_many_requests` block (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1322-1323`). The kind chosen for an error block without results is a G2 point (check 1) |
| CR-44 | major | resolved | "and converts with `From` from the `ProtocolError` and `RuleParseError` types of `oxigent-protocol`" (`10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:375`); the rationale records "Its third public error type, `IdParseError`, has no conversion" (`:376`), as C001-IF-001 §13 (`10-spec/50-interfaces/oxigent-api.md:763-773`) and C001-IF-002 §1 (`10-spec/50-interfaces/oxigent-protocol-api.md:50-56`) say |
| CR-45 | minor | resolved | "the input and output prices taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model, and the cache-read, cache-write and web-search prices always taken from the model's base prices" (`10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:330`); glossary: "Cache-read, cache-write and web-search prices are always the model's base prices" (`10-spec/40-domain/glossary-delta.md:77`). Both match `model-table.schema.json:75` and C001-TS-02097 |
| CR-46 | minor | resolved | C001-REQ-0749 applies to "a call that no ask rule sent to the ask outcome" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`); the new C001-REQ-0772 passes "an empty list of suggested permission updates" when the decision reason names an ask rule or a protected path (`:440`); C001-IF-011 §9 "Ask rules and protected paths" (`10-spec/50-interfaces/permission-rules.md:311-332`); row 1 of C001-TS-07507 is the suggested scenario (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1238-1254`). New: CR-52, CR-53 |
| CR-47 | minor | resolved | C001-IF-011 §8 "Text of the forms" (separator, `\\?\` prefix, drive letter, letter case; `permission-rules.md:219-235`), "Absolute patterns" (`:238-242`) and "Anchors of relative patterns" (both forms of the primary working directory, with the macOS `/var` example; `:243-254`); §9 "Both forms" compares the two rule texts "under the case rule of §6 at the path" (`:302-308`). The matcher already anchors at both forms (C001-T-130 note). Part (a) of CR-53 follows from this fix |
| CR-48 | minor | resolved | "The order in which waiting writers then obtain the lock is the operating system's and is not specified" and "a writer saving back to back can still win; the 5 s deadline bounds the wait on every platform" (`10-spec/50-interfaces/storage-layout.md:96-100`); P-01's words are quoted with their record, `docs/handoffs/chg-001-spec-revision-handoff.md` §2 D-011 (`storage-layout.md:101-104`; the hand-off holds them at `:126`); C001-REQ-0764: "the lock bounds the wait but does not make writers take turns" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:580`); architecture §6 says the same (`10-spec/60-architecture/architecture.md:371-376`). New: CR-55 |
| CR-49 | minor | resolved | "WHERE a deny rule in force when the query or `Client` session starts names a tool without a specifier" (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:163`); the rationale names the later rules (`:164`); C001-REQ-0834: "A bare deny rule that the reload adds denies the tool's calls without changing the tool definitions (C001-REQ-0717)." (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:303`); C001-TS-0725 also checks the init message |
| CR-50 | minor | resolved | C001-TS-0693 runs a refused connection and a `CONNECT` answered 407 with the user "u-canary" and the password "s3cret" in the proxy URL, and expects "Fetch failed: proxy 127.0.0.1: " with neither string in any result, stream item or recorded request (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1134-1146`); C001-TS-0692: "that tool's type is "web_search_20250305" and its name is "web_search"" (`:1234-1237`), as C001-IF-014 §6 declares it (`10-spec/50-interfaces/messages-api-usage.md:145`) |
| CR-51 | minor | resolved | "| TS | 968 |" (`10-spec/00-index.md:107`) equals `sdd trace 001`; the TS column reads 111, 99, 93, 105 and 133 for C001-CAP-01, 02, 06, 07 and 12 and sums to 968; the note is dated from this revision (`:93`). The note under C001-TS-0788 cites "row 4 through its ask rule at step 2 (Q-callbackrows-02, which amends Q-callbackrows-01 for this row)" (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1358-1364`) |

### Fix verification — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 4 |

- CR-43 to CR-51 are resolved.
- New, all minor: CR-52 to CR-55.
- Owners:
  - architect: CR-52 (C001-IF-011 §9, the doc comment of C001-IF-001 §8), part (b) of CR-53 in
    C001-IF-011 §9 and C001-IF-001 §8, CR-54;
  - spec writer: CR-53 in C001-REQ-0749, C001-REQ-0768 and the glossary, and the G2 note of
    CR-52;
  - test designer: CR-55, the C001-AC-0749.1 row of CR-52 and the optional row of CR-53;
  - P-01: Q-bashassignsuggest-01 (CR-52; not blocking).

### Fix verification — brief-specific checks
1. **Decisions of Rounds 21 to 23.**

   | Decision | Applied in | Result |
   |---|---|---|
   | Q-clistarrule-01 | C001-IF-004 "Rule values" (`10-spec/50-interfaces/oxigent-cli.md:45-57`), the exit-code row 2 and the Commands table; C001-TS-1335; the last two rows of C001-TS-1282 | consistent: the app's star test is the test of C001-IF-011 §2 (`permission-rules.md:48-54`); a disallowed-tools value is always parsed; every other value meets the grammar before the SDK sees it, so no rule flag can end with ERR-CFG-011 (exit code 3). The C001-ADR-007 amendment is 20-plan |
   | Q-websearcherr-01 (CR-43) | C001-REQ-0620, C001-REQ-0625, C001-IF-012 §11 "Error blocks", ERR-TOOL-020, ERR-TOOL-025, glossary "Web search error", architecture §6, rows 2 to 5 of C001-TS-0690 | consistent. The answer named no error kind; the spec chose `network_failure`, the ratified kind of every WebSearch failure other than HTTP 400 ("The kind is `network_failure`, the kind of every WebSearch request failure other than HTTP 400", `builtin-tools.md:551`), so `query_too_long` or `invalid_input` also reach the model as `network_failure`. Present at G2 |
   | Q-askrulesuggest-01 (CR-46) | C001-REQ-0772, C001-REQ-0749, C001-IF-011 §9 "Ask rules and protected paths", the doc comment of `PermissionRequest::suggestions` (C001-IF-001 §8), C001-TS-07507; code change in C001-T-130 | consistent; two wording gaps are CR-53 |
   | Q-bashredirsuggest-01 | defect D-012 (`change.md:27`, open); the exclusion and the Open items of C001-REQ-0749 (`CAP-07-permissions/requirements.md:430, 436`); the Bash row of C001-IF-011 §9 (`permission-rules.md:278`) | consistent; a deferral P-01 chose, not a finding |

2. **C001-TS-0690 against C001-IF-012 §11** (`CAP-06-web-tools/acceptance.md:1312-1324`).
   - Row 1 (HTTP 400) expects the text of ERR-TOOL-025 with the API's message, as "Failures of
     the request" gives it (`builtin-tools.md:557-558`).
   - Rows 2 and 3 expect `network_failure` with "The search failed: <error_code>" of the first
     error block. Row 3 also shows that a result block with an empty list holds no search result
     ("A search result is an item of a `web_search_tool_result` block's result list that has a
     title and a URL", `builtin-tools.md:534-535`).
   - Rows 4 and 5 keep the results in either order ("The whole response is read, so the results of
     blocks after an error block count too", `:535-536`) and check that no `error_code` reaches the
     text.
   - A response with neither results nor error blocks stays "No results found." and no error
     result (`:536-537`; C001-TS-0642).
3. **C001-TS-07507 against the step order of C001-REQ-0715** (`CAP-07-permissions/acceptance.md:1238-1254`).
   Every row reaches the callback once, with the expected reason:
   - rows 1 to 3: the ask rule matches at step 2, before the built-in read approval (row 1), the
     mode `acceptEdits` (row 2) and the Bash analysis (row 3);
   - row 4: `Edit(/.git/**)`, relative to the primary working directory, matches at step 2,
     before the protected-path restriction of steps 3 to 5 (C001-REQ-0715 rationale);
   - row 5: no rule matches, and `acceptEdits` cannot approve a protected path (C001-REQ-0741), so
     step 6 gives the reason `ProtectedPath`.
   - The note's reference to C001-TS-1235 holds: that scenario withholds allow always when no
     update is suggested (`CAP-12-cli-app/acceptance.md:470-475`). Its Given "the permission engine
     suggests no update for the call" can now be set up with an ask rule; not a finding.
4. **C001-TS-07504 and C001-TS-07505 against §8 and §9.** The expected rule texts follow §9 "Paths
   in suggested rules": a lexical form below the primary working directory gives `Edit(/out/r.txt)`;
   the resolved form `/data/out/r.txt` is not below the resolved form of `/work/proj`, so it gives
   `Edit(//data/out/r.txt)`; paths outside give `//` rules. §8 "Text of the forms" now gives the
   Windows texts that CR-47 found missing.
5. **CLI rule values.** C001-TS-1335 matches C001-IF-004 "Rule values": `Web*` under the
   allowed-tools flag gives one `warning: ` line naming it, the WebFetch call takes the ask outcome
   and is denied for want of a terminal (C001-REQ-1233), and the exit status is 0. The two
   C001-TS-1282 rows match the table: `Web*` under the disallowed-tools flag and `Bash(echo ))`
   under the allowed-tools flag are usage errors. The glossary "Usage error" ("invalid flag value
   or rule", `glossary-delta.md:133`) stays right, because a star allow value is not an invalid
   rule.
6. **Index and DoD.** The 00-index counts equal `sdd trace 001` (TS 968 at `00-index.md:107`; REQ
   and AC 457); CAP-07 shows "C001-REQ-0701 to C001-REQ-0772 (72)" (`:64`). C001-DOD-007 covers
   C001-REQ-0701 to 0772 (`70-dod.md:55`).

### CR-52 — The three Bash exclusions of C001-REQ-0749 leave the suggestions of those calls undefined, and a compound command gets a rule that does not approve it
- **Severity:** minor
- **Refs:** C001-REQ-0749, C001-REQ-0732, C001-REQ-0729, C001-REQ-0772, C001-AC-0749.1, C001-IF-011, C001-IF-001
- **Evidence:**
  - "and that is not a Bash command that cannot be parsed, has no subcommand, has a subcommand whose leading variable assignment makes it match no allow rule (C001-REQ-0732)," — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:425`
  - "- a Bash command that cannot be parsed (§4.1, C001-REQ-0729) or has no subcommand (§4.2);" and "- a Bash command with a subcommand whose leading variable assignment is not removed for allow rules (§4.3, C001-REQ-0732);" — `10-spec/50-interfaces/permission-rules.md:267-269`
  - "| Bash | `AddRules { Allow, [Bash(<matching text>)] }` for each subcommand not yet approved." — `10-spec/50-interfaces/permission-rules.md:278`
  - "/// At least one update that would approve the call, unless the target is protected or an ask rule sent the call (C001-REQ-0749, C001-IF-011 §9)." — `10-spec/50-interfaces/oxigent-api.md:457`
  - As built (supporting evidence): `SubCommand::stripped` returns `None` for an assignment that is not a safe literal one (`crates/oxigent-core/src/permission/bash/model.rs:75-93`), so `Inner::suggestions` names no rule for that subcommand but names the other subcommands not yet approved, and returns an empty list for an unparseable command (`crates/oxigent-core/src/permission/engine.rs:1047-1060`).
- **Why it matters:**
  - The fix pass added three exclusions that no question covered. They are right: no allow rule
    can approve these calls. But neither C001-IF-011 §9 nor the doc comment says what these calls
    carry, and the doc comment still promises an approving update for them.
  - Read literally, the Bash row suggests `Bash(FOO=bar make)` for `FOO=bar make`, a rule that
    never matches (§4.3); the code suggests nothing. A tester cannot write the expected list.
  - For `FOO=bar make && cargo build` the code suggests `Bash(cargo build)` only. "Allow always"
    in the CLI app then saves a rule that does not approve the call, and the user is asked again:
    the harm that P-01 removed for ask rules (Q-askrulesuggest-01) and deferred for redirects
    (D-012).
  - Minor: the outcome is a repeated prompt, the safe direction.
- **Suggested fix:**
  - State in C001-IF-011 §9 what these calls carry (as built: no rule for a subcommand that §4.3
    makes match no allow rule, and an empty list for an unparseable command), and let the doc
    comment of `PermissionRequest::suggestions` cite the exclusions of C001-REQ-0749.
  - Put Q-bashassignsuggest-01 to P-01 (questions block of this verification): record the
    compound case with D-012 and fix it later, or give no suggestion now when any subcommand is
    excluded.
  - Add a C001-AC-0749.1 row for `FOO=bar make && cargo build` with the chosen list.
  - Present the three exclusions at the G2 re-approval.
- **Status:** open

### CR-53 — "Where they differ" against one rule for case-equal texts, and "targets a protected path" against the decision reason
- **Severity:** minor
- **Refs:** C001-REQ-0768, C001-REQ-0749, C001-REQ-0772, C001-REQ-0741, C001-AC-0768.1, C001-TS-07504, C001-IF-011
- **Evidence:**
  - "and a second allow rule for that path's resolved form where it differs from the lexical form (C001-REQ-0749)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:448`
  - Glossary "Resolved form": "A suggested Read or Edit rule names both forms where they differ (C001-REQ-0749)." — `10-spec/40-domain/glossary-delta.md:90`
  - "The two forms of a path can therefore differ in letter case alone" — `10-spec/50-interfaces/permission-rules.md:231-232`
  - "When the two rule texts are equal under the case rule of §6 at the path, the update holds the rule of the lexical form only (critic CR-47): on Windows they are compared without regard to case, so a path whose forms differ only in letter case gets one rule" — `10-spec/50-interfaces/permission-rules.md:302-305`
  - "- a call that an ask rule sent to the ask outcome or that targets a protected path, which carries no suggestion (C001-REQ-0772;" — `10-spec/50-interfaces/permission-rules.md:265-266`
  - "when the decision reason of the ask outcome (C001-IF-001 §8, `DecisionReason`) is one of these two; the reason alone decides it, whatever the tool:" — `10-spec/50-interfaces/permission-rules.md:313-314`
  - "WHEN a Write or Edit call or a Bash output redirection targets a protected path" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:359`
- **Why it matters:**
  - (a) Take a Read outside the working directories of `C:\Users\u\NOTES.txt`, stored on disk as
    `notes.txt`: its two forms differ in letter case only. C001-REQ-0768 and the glossary require a
    second rule; §9 gives one, as CR-47 asked. A tester who works from the statement fails the
    interface's behaviour, and no scenario covers the case.
  - (b) Protected paths restrict writes only (C001-REQ-0741; as built, `kind == FileKind::Write`,
    `crates/oxigent-core/src/permission/engine.rs:764`). A Read of `/home/u/.bashrc` outside the
    working directories "targets a protected path" by name, but its decision reason is not
    `ProtectedPath`. The first bullet of §9 gives it no suggestion; the "reason alone" rule of the
    same section, and the code, give `Read(//home/u/.bashrc)`. The statement of C001-REQ-0749 and
    the doc comment ("unless the target is protected", `oxigent-api.md:457`) drop the promise for
    that Read with the same words.
  - Minor: both are edge cases with safe outcomes.
- **Suggested fix:**
  - In C001-REQ-0768 and the glossary entry, say "where the rule for the resolved form differs,
    under the case rule of C001-IF-011 §6, from the rule for the lexical form"; optionally add a
    `@case-insensitive-fs` row with one rule to C001-TS-07504.
  - In C001-REQ-0749, the first bullet of §9 and the doc comment, replace "targets a protected
    path" with "that a protected path sent to the ask outcome (decision reason `ProtectedPath`,
    C001-REQ-0741, C001-REQ-0772)".
- **Status:** open

### CR-54 — C001-REQ-0772 is realized by no component and is missing from the IF-011 register row; ERR-TOOL-020 does not cite C001-REQ-0625
- **Severity:** minor
- **Refs:** C001-REQ-0772, C001-COMP-005, C001-IF-011, C001-REQ-0625, C001-IF-012
- **Evidence:**
  - The Realizes list of C001-COMP-005 ends "C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771, C001-REQ-0914" — `10-spec/60-architecture/architecture.md:84`. A search of architecture.md finds no C001-REQ-0772.
  - The C001-IF-011 row of the interface register ends "REQ-0767, REQ-0768, REQ-0769, REQ-0770, REQ-0771, REQ-0822, REQ-0823, REQ-0834 |" — `10-spec/50-interfaces/README.md:22`.
  - ERR-TOOL-020 now covers "a WebSearch response whose `web_search_tool_result` blocks hold at least one error and no search result" and its requirement column reads "C001-REQ-0617, C001-REQ-0614, C001-REQ-0629, C001-REQ-0620" — `10-spec/50-interfaces/errors.md:76`. That case is the second condition of C001-REQ-0625 (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:312`), and ERR-TOOL-025 (`errors.md:81`) cites C001-REQ-0625 for the HTTP 400 case only.
- **Why it matters:**
  - The trace from requirement to component (D4) misses the new requirement; the planner and the
    G3 re-mapping assign work through components, as CR-32 noted for the earlier revision.
  - From C001-REQ-0625, errors.md does not lead to the kind of its second cause.
- **Suggested fix:** Add C001-REQ-0772 to the Realizes list of C001-COMP-005 and to the C001-IF-011
  register row; add C001-REQ-0625 to the requirement column of ERR-TOOL-020.
- **Status:** open

### CR-55 — C001-TS-0790 expects all 100 updates saved, while C001-IF-010 §5 now says that a writer saving back to back can still win the lock
- **Severity:** minor
- **Refs:** C001-TS-0790, C001-AC-0764.1, C001-REQ-0764, C001-REQ-0763, C001-IF-010
- **Evidence:**
  - "When both save 50 project updates at the same time" and "And it holds all 100 allow rules" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1601, 1603`
  - "The order in which waiting writers then obtain the lock is the operating system's and is not specified." — `10-spec/50-interfaces/storage-layout.md:96-97`
  - "On Linux and macOS, `flock` wakes the waiters, which compete for the lock with any process that locks it again, so a writer saving back to back can still win; the 5 s deadline bounds the wait on every platform (critic CR-48)." — `10-spec/50-interfaces/storage-layout.md:98-100`
  - "When the 5 s pass first, the update is not saved, a warning is emitted (C001-REQ-0763)" — `10-spec/50-interfaces/storage-layout.md:106-107`
  - "C001-TS-0790 stays as written." — `docs/handoffs/chg-001-spec-revision-handoff.md:131-132`
- **Why it matters:**
  - Each process of C001-TS-0790 saves back to back. The interface no longer promises that the
    waiting process gets the lock within 5 s. When it does not, C001-REQ-0763 keeps that update
    unsaved, the file holds fewer than 100 rules, and the scenario fails against a conforming
    implementation.
  - That is the failure D-011 recorded: 6 runs on the Windows runner, where 50 saves took longer
    than 5 s. The scenario's pass now rests on runner timing that it does not state, or on a lock
    order that the spec disclaims.
  - Minor: the blocking wait makes the failure unlikely, and no saved update can be overwritten.
- **Suggested fix:** State the condition under which the outcome holds, for example a Given that
  the 50 saves of each process complete within 5 s on the runner, so a waiting writer gets the
  lock in time even if the other wins every race. Alternatively, let the Then accept, for each
  missing rule, the warning of C001-REQ-0763 naming the file in the diagnostics of its process,
  and keep "parses as valid JSON" and "every rule whose save emitted no warning is in the file".
- **Status:** open

### Fix verification — rubric (fix set)
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story text changed; C001-US-0706 only lists one more requirement |
| stories | S2 Value / outcome stated | n/a: no story text changed |
| stories | S3 INVEST | pass |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story text changed |
| stories | S6 Traces to the ideation | n/a: no story text changed |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-53 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-52 |
| requirements | R7 Consistent | CR-53 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-55 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-52 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | CR-54 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S3, S4:** C001-US-0706 gains C001-REQ-0772, an outcome of the same callback context
  (`CAP-07-permissions/stories.md:72`); TR-01 is at 100 %.
- **R1:** C001-REQ-0625 keeps one outcome, an error result that states the cause, for two
  conditions; the two kinds differ only in C001-IF-012 §11. C001-REQ-0620, 0749 and 0772 keep one
  SHALL each.
- **R4:** event-driven for C001-REQ-0620, 0749 and 0772; unwanted-behaviour for 0625;
  optional-feature for 0717; ubiquitous for 0144 and 0232.
- **R8:** the three Bash exclusions make the promise of C001-REQ-0749 feasible; what those calls
  carry is CR-52.
- **R9, R12:** each change cites its answer or finding; C001-REQ-0772 is Should, like
  C001-REQ-0749 and C001-US-0706.
- **N1 to N5:** no NFR changed; C001-TS-0693 adds evidence for C001-NFR-003 (proxy credentials).
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one rule; the coverage
  rows of C001-REQ-0620, 0625, 0749, 0768, 0772 and 1224 cite scenarios.
- **D1:** the glossary defines "Price tier" and "Web search error", the terms the statements use.
- **D3:** ERR-TOOL-020 lists its four new texts; ERR-TOOL-025 is limited to HTTP 400.
- **D5:** architecture §6 records the answers of Rounds 21 to 23 and the D-011 decision with its
  source (`10-spec/60-architecture/architecture.md:357-405`).
- **O1 to O3, X1:** check 6.

Spec dimensions of the findings of this verification:

| Dimension | Findings |
|---|---|
| Completeness | CR-52 |
| Consistency | CR-53, CR-55 |
| Ambiguity | CR-53 |
| Testability | CR-55 |
| Traceability | CR-54 |
| Security (highest-risk areas) | CR-52 |

### Fix verification — G2 readiness
**Ready for the re-approval as far as this revision goes.** No blocker and no major is open among
CR-43 to CR-55. This supersedes "G2 readiness after the revision" above.

- Before the re-approval:
  - the conductor closes D-002, D-003 and D-005 to D-011 with `sdd defect close`; the text
    resolves each (check 2 of the review above). D-012 stays open by P-01's choice;
  - CR-52 to CR-55 are small edits for the same pass; Q-bashassignsuggest-01 (CR-52) is not
    blocking.
- At the re-approval, P-01 sees:
  - the `IdParseError` exception of C001-REQ-0144;
  - the WebSearch error-block rule, with the kind `network_failure` for an error block without
    results, which the answer to Q-websearcherr-01 did not name;
  - the three Bash exclusions that the fix pass added to C001-REQ-0749 without a question (CR-52),
    next to the D-012 deferral;
  - the blocking lock wait of D-011, which bounds the wait but does not make writers take turns;
  - relative Read and Edit patterns matched under either form of the primary working directory
    (C001-IF-011 §8, as built), the refinement made under CR-47.
- Still open from earlier reviews and outside this set: CR-36 (scenario part), CR-37 to CR-41 and
  parts (a) and (b) of CR-42, all minor. CR-9, CR-19, CR-20 and CR-22 have not been re-reviewed
  since 2026-11-28.

## Revision re-review — C001-T-100 (2026-11-29)

**Scope.** This is a focused re-review of the 10-spec revision of C001-T-100 (Gate log
2026-11-29, "Revise"). It covers the IDs the revision added or changed and the IDs linked to them,
nothing else. The set is in the frontmatter. It comprises:
- the new requirements C001-REQ-0239, 0240, 0325, 0326, 0527 to 0530 and 0630 to 0634, with
  their AC and TS (C001-TS-02085 to 02091, 03050 to 03054, 0557 to 0564, 0672 to 0683, 0856 and
  1334);
- the amended requirements C001-REQ-0303, 0449, 0510 to 0513, 0520, 0522, 0523, 0608, 0609,
  0618, 0629 and 0834, and C001-NFR-004;
- the requirements, NFR and assumptions whose `[ASSUMPTION]` marker was removed under
  Q-assumptions-01: C001-REQ-0153, 0154, 0203, 0204, 0221, 0237, 0453, 0526, 0612, 0767, 0769
  to 0771, 0929 and 0930, C001-NFR-016, and C001-AS-01 to C001-AS-04;
- the adjusted scenarios and notes: C001-TS-0519, 0636, 0661, 0664 and 0665; the notes under
  C001-TS-03005 and C001-TS-1332; the titles of C001-AC-0512.1, 0522.1 and 0834.1; and the
  scenarios whose `@assumption` tag was removed (checked for the tag only);
- C001-DOD-002, 003, 005, 006 and 037, plus C001-DOD-018 and 031 through C001-NFR-004 and
  C001-NFR-016;
- interfaces:
  - C001-IF-001 §2, §11 and §13;
  - C001-IF-004 "Terminal input", "Terminal state" and "Exit codes";
  - C001-IF-007 `env`;
  - C001-IF-010;
  - C001-IF-011 §6 and §10;
  - C001-IF-012 §2, §9 and §10;
  - C001-IF-014 §1, §2 and §7;
  - errors.md ERR-CFG-009, ERR-CFG-021, ERR-TOOL-001, ERR-TOOL-012 and ERR-TOOL-020;
- architecture C001-COMP-002, 004, 005, 006, 012, 013 and 015, the §6 table, §6.1 and §6.2;
  C001-CON-16 and C001-CON-19;
- the glossary entries "Final directory" and "Git Bash path option", 00-index and 70-dod.

Not in the set:
- the 20-plan task files that cite these IDs, which belong to the G3 re-approval;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, whose IDs the revision does not touch.

P-01's decisions taken as final:
- questions-log Rounds 11 to 13: Q-bashcwdnone-01, Q-webfetchcharset-02, Q-proxyscheme-03,
  Q-macoscase-01, Q-wslalias-01, Q-assumptions-01, Q-proxyreload-01 and Q-bashcwdbad-01;
- the 20-plan answers they build on: Q-bashcwd-01, Q-webfetchbody-01, Q-webfetchcharset-01,
  Q-proxyscheme-01, Q-proxyscheme-02 and Q-mintty-01.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 47 errors, 0 warnings, 0 info.
  - All 47 are TR-06 (13 new requirements implemented by no task) or TR-08 (34 new scenarios
    mapped to no test case).
  - 20-plan is being re-mapped in parallel, so they are not reported as spec findings.
- `sdd trace 001`:
  - TR-01 to TR-05 at 100 % (73 US, 452 REQ, 452 AC with scenarios, 16 NFR, every REQ and NFR
    covered by a DoD item), with 930 TS;
  - "open items: 4". All four lie outside 10-spec, and `85-open-items.md` lists 0.
- `git diff HEAD` of `10-spec/` for the changed lines.

**Limitations.**
- The spec files were edited while this review ran.
  - A first search found 31 scenarios still tagged `@assumption`; at the end of the review none
    was left. The index TS column was also updated during the review.
  - Evidence lines below are those of the files at the end of the review, re-checked before
    writing.
- CR-25 rests on Git for Windows' default mount of `/tmp` on the user's temporary directory. The
  critic knows this fact but did not check it on a Windows runner in this review.
- Facts not checked against running software:
  - the Encoding Standard label facts of CR-24 (not run against `encoding_rs`);
  - the bash redirection order and errexit behaviour of CR-36 (not run in bash).
- Not re-read: the unchanged requirements of the touched capabilities, the research notes, and the
  20-plan ADRs, which are cited only as the spec cites them.

### Summary (this revision)
| blocker | major | minor |
|---|---|---|
| 0 | 5 | 8 |

- **Major:**
  - CR-24: the requirement and the interface decode a `replacement` label (for example
    `iso-2022-kr`) differently.
    - C001-REQ-0632, read literally, decodes it per the Encoding Standard.
    - C001-IF-012 §10 and C001-TS-0678 decode it as UTF-8.
    - Owner: spec writer.
  - CR-25: on Windows, a report in a Git Bash mount form such as `/tmp/...` counts as a bad
    report.
    - The test workspace W lies under `%TEMP%`, so it is affected.
    - Owner: architect, with the spec writer for C001-REQ-0525.
  - CR-26: no outcome is defined when the session's current directory no longer exists.
    - Under C001-REQ-0527 the Bash tool can stay stuck in a deleted directory.
    - Owner: P-01 (Q-bashcwdgone-01), then the spec writer, architect and test designer.
  - CR-27: the outcome for a report path that holds no regular file is defined only in
    C001-IF-012 §9.
    - It conflicts with a link-following reading of C001-REQ-0527.
    - No scenario tests the guard.
    - Owner: spec writer and test designer.
  - CR-28: the new metric parts of C001-NFR-004 (the `aws-lc-sys` ban, no process-wide
    provider) have no DoD evidence; C001-DOD-018 is unchanged. Owner: spec writer.
- **Minor:**
  - CR-29: C001-REQ-0634 cannot be observed at the system boundary.
  - CR-30: the body-cap wording.
  - CR-31: C001-REQ-0834 bundles two reloads, and C001-TS-0856 misses one check.
  - CR-32: the component and interface registries.
  - CR-33: C001-REQ-0449 outside a git repository.
  - CR-34: the size hint of C001-US-0502.
  - CR-35: the DoD preamble and the index counts.
  - CR-36: the Bash epilogue.

### Earlier findings touched by the revision
| Finding | Status after this revision | Evidence |
|---|---|---|
| CR-12 | resolved | Q-webfetch-01 is now confirmed by P-01: "Unspecified addresses (Q-loopback-01) and link-local addresses (Q-webfetch-01) confirmed by P-01, Q-assumptions-01 (10-spec Round 12)." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:153` |
| CR-13 | resolved for the items it lists | 0 markers ("Total: 0 (none)", `10-spec/85-open-items.md:12`); no "pending" and no backticked Acceptance field is left in a requirements file; the index REQ, AC and TS counts match `sdd trace 001`. The new stale counts are CR-35 |
| CR-14 | resolved | The CAP-07 overflow block is documented (`10-spec/00-index.md:85`). Every new TS ID lies inside its capability's block, with C001-TS-1334 in CAP-12's overflow |
| CR-21 | resolved | The statement of C001-REQ-0612 refuses "one of the two cloud metadata addresses `fd00:ec2::254` (in any IPv6 notation) and `100.100.100.200`" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:152`; P-01 answered Q-webfetch-02 in Round 10 |
| CR-23 | resolved | "Then starting the query fails with the configuration error ERR-CFG-004, whose option is "resume"" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:445`; CLI scenario C001-TS-1325 |
| CR-9, CR-19, CR-20, CR-22 | not re-reviewed | outside the revision set |

### Brief-specific checks
1. **C001-REQ-0834 applies proxy variables to the proxy rules only.** Consistent across the
   artifacts:
   - C001-REQ-0834 applies the re-read proxy variables "to the proxy rules of C001-IF-014 §2".
   - The `env` description of C001-IF-007 keeps "the whole environment of tool subprocesses and
     of the key helper, proxy variables included" as applied at query start.
   - C001-IF-014 §2, C001-IF-011 §10 item 4 and the consumer table of C001-IF-001 §11 say the
     same.
   - The scenario does not check the Bash side for a proxy variable: CR-31.
2. **C001-REQ-0527 against C001-REQ-0512 and C001-IF-012 §9 step 3.**
   - The no-report cases do not overlap with the report cases. The no-report cases are a missing
     file, a zero-byte file and a terminated process tree. C001-REQ-0512 explicitly lets
     C001-REQ-0527 decide first.
   - `cd sub && exit 0` gives no report (C001-TS-0519 row 3, C001-TS-0557).
   - Content that the command writes before `exit` is judged like any other report
     (C001-TS-0560).
   - Two cases are left open: a path that holds no regular file (CR-27) and a start directory
     that the command deleted (CR-26).
3. **Details the architect added.**
   - The 131 074-byte read limit is consistent: 131 072 bytes of path, one line feed, and one
     byte more.
     - Its only observable effect is a bad report.
     - Row 5 of C001-TS-0559 cannot tell the length limit from a missing directory, because both
       reset with the notice.
     - No finding: both branches give the same outcome.
   - No following of symbolic links, and a regular file only: CR-27.
   - `/usr/bin` as a bad report is right for `/usr/bin`, but the same rule also catches `/tmp/...`:
     CR-25.
   - A `replacement` label counted as unknown: CR-24.
4. **C001-REQ-0634 is reachable only at unit level:** CR-29.
5. **CLI exit code 3 in C001-TS-1334:** consistent with the interfaces.
   - C001-IF-004 gives code 3 for "an SDK error before or during a run: ... invalid
     configuration" (`10-spec/50-interfaces/oxigent-cli.md:277`).
   - ERR-CLI-003 writes `error: <Error Display> (<code>)`.
   - The ERR-CFG-021 row says "the CLI app reports it as ERR-CLI-003".
   - The Targets row of C001-T-100 still says "exits with the failed-run status". That is plan
     text for the planner to align, not a spec finding.
6. **Leftover `@assumption` tags:** none is left in any scenario at the end of the review. The
   70-dod.md preamble still describes them: CR-35.
7. **00-index counts:**
   - The TS column now sums to 930, which equals `sdd trace 001`.
   - Each capability's increase equals its number of new scenarios.
   - REQ and AC are 452.
   - CON and DOD still read 18 and 36: CR-35.
8. **C001-US-0502 with 11 requirements:** CR-34.
9. **P-01's decisions of Rounds 11 to 13:** no contradiction found.
   - Q-bashcwdnone-01 → C001-REQ-0527.
   - Q-webfetchcharset-02 → C001-REQ-0632 (with the gap of CR-24).
   - Q-proxyscheme-03 → C001-REQ-0239, 0240 and 0634, and C001-IF-014 §2.
   - Q-macoscase-01 → C001-IF-011 §6 and architecture §6.1.
   - Q-wslalias-01 → C001-REQ-0522 and 0523, C001-IF-012 §9 and C001-TS-0564.
   - Q-assumptions-01 → no marker left.
   - Q-proxyreload-01 → C001-REQ-0834.
   - Q-bashcwdbad-01 → C001-REQ-0512, C001-REQ-0513 and C001-TS-0559.

### CR-24 — A label that names the replacement encoding: the requirement decodes with it, the interface and the scenario decode as UTF-8
- **Severity:** major
- **Refs:** C001-REQ-0632, C001-AC-0632.1, C001-TS-0678, C001-IF-012
- **Evidence:**
  - "otherwise with the encoding that the `charset` parameter of the `Content-Type` header names in the WHATWG Encoding Standard, and otherwise as UTF-8" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`
  - "no `charset` parameter, or a label that the WHATWG Encoding Standard does not define, gives UTF-8" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:211`
  - "a label that the Encoding Standard maps to its `replacement` encoding counts as unknown;" — `10-spec/50-interfaces/builtin-tools.md:408-409`
  - "| a label that maps to the replacement encoding | text/plain; charset=iso-2022-kr  | 63 61 66 C3 A9  | "café"" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:835`
  - "UTF-8, BOM wins, no meta (Recommended) — matches the encoding_rs API checked by C001-T-003 (`Encoding::for_label`, UTF-8 fallback," — `10-spec/questions-log.md:325`
- **Why it matters:**
  - The Encoding Standard defines `iso-2022-kr`, `iso-2022-cn`, `hz-gb-2312` and `csiso2022kr`
    as labels.
    - They name its `replacement` encoding, which decodes a non-empty body to a single U+FFFD.
    - `Encoding::for_label` returns that encoding for them.
  - Read literally, C001-REQ-0632 gives one U+FFFD for row 4 of C001-TS-0678. So does the option
    text P-01 chose.
  - The interface and the scenario expect "café" for the same row. A tester working from the
    requirement fails a correct implementation, and the reverse.
  - The interface's rule is the better one: a page decoded to one character helps nobody. It
    refines Q-webfetchcharset-02, though, and P-01 sees that refinement only in the interface.
- **Suggested fix:**
  - Add to the statement of C001-REQ-0632: "a label that the standard maps to its replacement
    encoding counting as not defined".
  - Note in the rationale that this refines Q-webfetchcharset-02: the lookup runs without the
    replacement encoding.
  - Present the refinement to P-01 at the G2 re-approval.
- **Status:** open

### CR-25 — On Windows, a directory under a Git Bash mount point such as /tmp gives a bad report, and the test workspace lies under %TEMP%
- **Severity:** major
- **Refs:** C001-REQ-0525, C001-REQ-0510, C001-REQ-0512, C001-IF-012, C001-TS-0517
- **Evidence:**
  - "On Windows they must be UTF-8, a Git Bash form (`/c/dir`) is mapped to `C:\dir` (C001-REQ-0525), and the result must be an absolute Windows path (a Git Bash path outside a drive, such as `/usr/bin`, is not);" — `10-spec/50-interfaces/builtin-tools.md:227-229`
  - "THE Bash tool SHALL treat a directory written in Windows form (`C:\dir`) and the same directory written in Git Bash form (`/c/dir`) as one directory" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:272`
  - "`oxigent_status=$?; pwd -P >| "$OXIGENT_CWD_FILE" 2>/dev/null; exit "$oxigent_status"`" — `10-spec/50-interfaces/builtin-tools.md:194`
  - "`W` is a fresh temporary directory and the working directory of the query" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:16`
  - "On Windows, directories printed by `pwd` are compared per C001-REQ-0525" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:25-26`
- **Why it matters:**
  - Git Bash prints a directory in the form of its mount table.
    - Git for Windows mounts `/tmp` on the user's temporary directory. In
      `C:\Users\u\AppData\Local\Temp\x`, `pwd -P` therefore prints `/tmp/x`, not
      `/c/Users/u/AppData/Local/Temp/x`.
    - The Git installation itself prints as `/`, `/usr` and `/mingw64`.
  - Under step 3, such a report is a bad report: the directory resets and the notice is appended,
    whatever the command did.
  - The CAP-05 scenarios run on Windows with W under `%TEMP%`, as a "fresh temporary directory".
    - Every command there, `pwd` included, would end with "Shell cwd was reset to" W.
    - Carry-over (C001-TS-0517) would fail.
    - A user whose project lies under `%TEMP%` meets the same problem.
  - The comparison rule of the scenarios ("compared per C001-REQ-0525") has the same gap.
  - Verification: the mount fact comes from Git for Windows' default `/etc/fstab`. It was not
    checked on a runner here; C001-T-052 can check it with one command.
- **Suggested fix:**
  - On Windows, have the epilogue write the Windows form, for example with MSYS bash's `pwd -W`
    or with `cygpath -m "$(pwd -P)"`. Alternatively, map every Git Bash absolute path through the
    mount table.
  - Keep the bad-report rule for paths that still have no drive form.
  - Extend C001-REQ-0525 to every Git Bash form of the directory, mount points included, and
    extend the scenarios' comparison rule with it.
  - Add a `@windows-gitbash` row with W under `%TEMP%` to C001-TS-0517 or C001-TS-0559.
- **Status:** open

### CR-26 — No outcome when the session's current directory no longer exists; the Bash tool can stay in a deleted directory for the rest of the session
- **Severity:** major
- **Refs:** C001-REQ-0527, C001-REQ-0509, C001-US-0502, C001-IF-012, C001-TS-0561
- **Evidence:**
  - "IF a command leaves no directory report, its report file (C001-IF-012 §9) being missing or empty when the command's process has exited or the Bash tool having terminated the command's process tree (C001-REQ-0518), THEN THE Bash tool SHALL start the next command of the session in the directory in which that command started" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:134`
  - "or `pwd -P` printed nothing (bash does so when the final directory was deleted), so the epilogue left the file empty." — `10-spec/50-interfaces/builtin-tools.md:249-250`
  - "started in the session's current directory (C001-REQ-0501," — `10-spec/50-interfaces/builtin-tools.md:190`
  - "| fails to start                | the session's current directory W/sub was removed after the previous call | true" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:460`
  - Only the first command is covered: "n/a: a missing working directory fails the query start (C001-REQ-0147)" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:898`
- **Why it matters:**
  - Some commands delete the directory they run in, for example `make distclean` or
    `git checkout` run from `W/build`, or `rm -rf "$PWD"`.
    - Such a command leaves `pwd -P` empty, so it leaves no report.
    - The session then keeps the deleted directory (C001-REQ-0527).
    - Another process can also delete the directory, as C001-TS-0561 assumes.
  - The next command cannot start in that directory.
    - Its report file stays empty, which again counts as "no report", so the directory is kept.
    - Every later Bash call of the session fails the same way.
    - The model cannot `cd` out, because no command runs.
  - No requirement or interface line says what the call returns in that case. The "fails to
    start" row of C001-TS-0561 therefore rests on an undefined outcome.
  - P-01 decided the neighbouring cases but not this one:
    - Q-bashcwdnone-01: no report keeps the directory unchanged;
    - Q-bashcwdbad-01: a report that names a missing directory resets with the notice.
- **Suggested fix:**
  - Put Q-bashcwdgone-01 to P-01 (questions block of this review).
  - Then add a CAP-05 requirement with AC and TS. For example: IF the session's current directory
    does not exist when a Bash command starts, THEN THE Bash tool SHALL start it in the query's
    working directory and append the notice of C001-REQ-0513.
  - Mirror the rule in C001-IF-012 §9, and give the C001-TS-0561 row its outcome.
- **Status:** open

### CR-27 — A report path that holds no regular file: outcome only in the interface, at odds with a link-following reading of C001-REQ-0527, and no scenario for the guard
- **Severity:** major
- **Refs:** C001-REQ-0527, C001-REQ-0512, C001-AC-0512.1, C001-TS-0559, C001-IF-012
- **Evidence:**
  - "inspects that path without following a symbolic link." — `10-spec/50-interfaces/builtin-tools.md:215-216`
  - "Otherwise the runtime reads the file when it is a regular file, at most 131 074 bytes (one more than the longest directory report), so that a link, FIFO or device put in its place cannot block or flood the read." — `10-spec/50-interfaces/builtin-tools.md:222-224`
  - A bad report covers the case where "the path holds no regular file (a directory, a symbolic link, a FIFO) or the read fails" — `10-spec/50-interfaces/builtin-tools.md:231-232`
  - "its report file (C001-IF-012 §9) being missing or empty" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:134`
  - "or holds content that does not name an existing directory by an absolute path" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:118`
  - The rows of C001-TS-0559 are a relative path, a missing directory, a regular file, two line feeds, an over-long path and non-UTF-8 bytes (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:353-362`). No scenario puts a link, a FIFO or a directory at the report path.
- **Why it matters:**
  - A command can replace the runtime's file, for example with
    `rm "$OXIGENT_CWD_FILE"; mkfifo "$OXIGENT_CWD_FILE"` or with `ln -s`.
    - Opening a FIFO that has no writer blocks.
    - An implementation that simply opens and reads the path would hang the session task after
      the call, with no timeout.
    - The interface guards against this, but nothing tests the guard.
  - The requirements do not state the rule:
    - A symbolic link to an empty file is "empty" if the link is followed. C001-REQ-0527 then
      keeps the directory with no notice, while the interface gives a bad report, which resets
      with a notice.
    - A FIFO or a directory neither "holds content" nor is "missing or empty".
- **Suggested fix:**
  - State in C001-REQ-0512 that a report path holding anything other than a regular file, or a
    file that cannot be read, counts as content that names no directory.
  - State in C001-REQ-0527 that the file is inspected without following links.
  - Add rows to C001-TS-0559. Each row expects W with the notice and a call that ends within its
    timeout:
    - a symbolic link to a file that holds the absolute path of W/sub;
    - a FIFO (Unix);
    - a directory.
- **Status:** open

### CR-28 — The new parts of C001-NFR-004 have no DoD evidence
- **Severity:** major
- **Refs:** C001-NFR-004, C001-DOD-018, C001-CON-19
- **Evidence:**
  - "**Statement:** THE workspace SHALL resolve no TLS implementation other than rustls in the dependency graph of any of its crates, within the threshold." — `10-spec/30-nfr/nfr.md:59`
  - "and, while ring is the rustls crypto provider, of crates named `aws-lc-sys`; (b) number of calls in workspace sources that install a process-wide rustls `CryptoProvider`." — `10-spec/30-nfr/nfr.md:60`
  - "**Threshold:** 0 crates and 0 calls." — `10-spec/30-nfr/nfr.md:61`
  - "| C001-DOD-018 | The CI dependency check reports 0 crates named `openssl`, `openssl-sys` or `native-tls` in the resolved graph of every workspace crate for all targets and features | command-output | C001-NFR-004 |" — `10-spec/70-dod.md:67`
  - "the C001-NFR-004 check runs it" — `10-spec/60-architecture/constraints.md:20`
- **Why it matters:**
  - C001-DOD-018 is the only DoD evidence of C001-NFR-004.
    - It can pass with `aws-lc-sys` in the graph, and with a workspace crate that installs a
      process-wide provider.
    - The two constraints that C001-T-100 recorded from C001-ADR-001 are therefore never checked
      at the implementation gate.
  - The statement speaks of TLS implementations other than rustls.
    - `aws-lc-sys`, a rustls provider, is not one, and neither is a call that installs a
      process-wide provider.
    - Only the metric carries these two rules.
- **Suggested fix:**
  - Extend C001-DOD-018 to the full threshold:
    - 0 crates named `openssl`, `openssl-sys` or `native-tls`;
    - 0 crates named `aws-lc-sys` while ring is the provider;
    - 0 process-wide provider installs found by the source search.
  - Widen the statement of C001-NFR-004 to "no TLS implementation other than rustls and no second
    or process-wide rustls provider", or move the provider rules to a second NFR.
- **Status:** open

### CR-29 — C001-REQ-0634 describes a call outcome that no run can reach, and its scenario tests an internal function
- **Severity:** minor
- **Refs:** C001-REQ-0634, C001-AC-0634.1, C001-TS-0682, C001-TS-0683
- **Evidence:**
  - "THEN THE WebFetch tool SHALL fail the call with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without a connection attempt." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:252`
  - "When the WebFetch page-request path selects the proxy for a page request to "<scheme>://docs.example.test/page" with the proxy opt-in, through the proxy rule function of C001-IF-014 §2" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1050`
  - "Unit-level check: an end-to-end run cannot reach this path." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1061`
- **Why it matters:**
  - An observer outside the system cannot decide pass or fail (R2): C001-REQ-0239 and
    C001-REQ-0240 end the query or the turn first.
  - How "fail the call" would show is left undefined: as an error tool result, or as a query
    error.
  - C001-TS-0682 binds the test to the name and shape of an internal function. A refactoring that
    keeps the behaviour still breaks the scenario.
  - The guarantee that matters end to end is that no page request goes through a proxy whose
    value fails the check. C001-TS-0683 shows that, but the requirement does not state it.
- **Suggested fix:**
  - Restate C001-REQ-0634 as the observable guarantee, for example: "WHERE the application gives
    the WebFetch proxy opt-in, THE WebFetch tool SHALL send no page request through a proxy whose
    variable fails the proxy value check of C001-IF-014 §2". C001-TS-0683 verifies it.
  - Keep the shared-function check of Q-proxyscheme-02 in case 3 of C001-IF-014 §2 "Where it
    runs", and as a unit test in the test plan.
- **Status:** open

### CR-30 — The body-cap requirements leave three points to the interface
- **Severity:** minor
- **Refs:** C001-REQ-0630, C001-REQ-0631, C001-REQ-0617, C001-REQ-0618, C001-TS-0675, C001-IF-012
- **Evidence:**
  - "IF the body of the response to a page request is larger than 10 485 760 bytes, whether the page request connects directly or through a proxy, THEN THE WebFetch tool SHALL return an error result of kind `too_large`" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:119`
  - "SHALL close the connection of that page request after reading at most 10 485 760 bytes of the body" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:127`
  - "a body without `Content-Length` (chunked, or ended by closing the connection) stops being read at byte 10 485 761." — `10-spec/50-interfaces/builtin-tools.md:394-395`
  - "a `Content-Length` above 10 485 760 is refused when the headers arrive, after the status check and the media-type check on the headers" — `10-spec/50-interfaces/builtin-tools.md:392-393`
  - "Scenario Outline: C001-TS-0675 — With a Content-Length above the cap, <check> decides first" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:348`
  - "counted after chunked transfer decoding" — `10-spec/50-interfaces/builtin-tools.md:388`
- **Why it matters:**
  - **Precedence.** Take a 404 or `image/png` response with a 20 MiB `Content-Length`.
    - It meets C001-REQ-0630 (`too_large`) and also C001-REQ-0617 or C001-REQ-0618.
    - Only the interface says which error wins, and C001-TS-0675 tests that order.
  - **Byte count.** The requirement promises that at most 10 485 760 bytes are read, while the
    interface reads byte 10 485 761 to detect the excess. Neither number can be observed, as the
    16 MiB margin of C001-TS-0676 shows.
  - **Content codings.**
    - The cap counts bytes after transfer decoding.
    - Nothing says whether WebFetch accepts a `Content-Encoding` such as gzip, or whether the cap
      counts decoded bytes.
    - A small compressed body that the client decodes can break the memory bound that the cap
      exists for.
- **Suggested fix:**
  - State the precedence in C001-REQ-0630: the cap applies after the status and media-type
    checks.
  - Reword C001-REQ-0631 to "stop reading once more than 10 485 760 bytes have arrived".
  - State in C001-IF-012 §10 whether page requests accept content codings and, if they do, that
    the cap counts decoded bytes.
- **Status:** open

### CR-31 — C001-REQ-0834 bundles two reloads, and C001-TS-0856 does not check that the Bash environment keeps its proxy variables
- **Severity:** minor
- **Refs:** C001-REQ-0834, C001-AC-0834.1, C001-TS-0856, C001-IF-007
- **Evidence:**
  - "THE runtime SHALL apply the permission rules and additional directories of the loaded settings files, and the proxy variables `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `http_proxy`, `https_proxy` and `no_proxy` of their `env` key to the proxy rules of C001-IF-014 §2, as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "When the model requests a Bash call "echo \"[$MARKER]\"" in turn 2" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:788`
  - "And the Bash tool result holds the standard output "[v1]"" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:791`
  - "and the whole environment of tool subprocesses and of the key helper, proxy variables included, stay as applied at query start" — `10-spec/50-interfaces/settings.schema.json:28`
- **Why it matters:**
  - Two outcomes that can fail independently share one SHALL (R1): the permission reload and the
    proxy reload.
    - C001-REQ-0240 depends on the second one only.
    - This is minor, not major: the trigger is the same, so is the priority (Could), and the
      scenarios are already separate.
  - Q-proxyreload-01 re-applies the proxy variables to the proxy rules only.
    - C001-TS-0856 shows that `MARKER` stays at v1.
    - An implementation that also re-applies `HTTP_PROXY` to the Bash environment still passes
      it.
- **Suggested fix:**
  - Split the proxy reload into its own requirement; C001-REQ-0240 then cites it.
  - Add to C001-TS-0856 a Bash call `echo "[$HTTP_PROXY]"` whose output is "[]".
- **Status:** open

### CR-32 — The component and interface registries do not list the new requirements
- **Severity:** minor
- **Refs:** C001-COMP-002, C001-COMP-004, C001-COMP-006, C001-COMP-012, C001-COMP-013, C001-IF-012, C001-IF-014
- **Evidence:**
  - The Realizes lists of C001-COMP-002 (`10-spec/60-architecture/architecture.md:57`), C001-COMP-004 (`:75`), C001-COMP-012 (`:147`) and C001-COMP-013 (`:156`) name none of C001-REQ-0239, 0240, 0325, 0326, 0527 to 0530 or 0630 to 0634. A search of architecture.md for these IDs finds none.
  - "reloads permission settings at turn start" — `10-spec/60-architecture/architecture.md:92`. This is C001-COMP-006, which realizes C001-REQ-0834, and C001-REQ-0834 now also reloads proxy variables.
  - The C001-IF-012 row of `10-spec/50-interfaces/README.md:23` lists C001-REQ-0527 to 0530 but not C001-REQ-0325, 0326 or 0630 to 0634. The C001-IF-014 row (`:25`) lacks C001-REQ-0634.
  - "SIGTERM and SIGCONT, 500 ms grace, SIGKILL" — `10-spec/60-architecture/architecture.md:251`
  - "SIGTERM to the group, 500 ms grace, SIGKILL to the group" — `10-spec/50-interfaces/builtin-tools.md:286`
- **Why it matters:**
  - The planner assigns tasks through components (C001-T-100 step 5). The G3 re-approval checks
    the re-mapping through the trace from requirement to component (D4).
  - The SIGCONT step exists in one place only, so an implementer of C001-IF-012 §9 leaves it out.
- **Suggested fix:**
  - Add the 13 requirements to the Realizes lists:
    - C001-REQ-0239 and 0240 to C001-COMP-002;
    - C001-REQ-0325 and 0326 to C001-COMP-004;
    - C001-REQ-0527 to 0530 to C001-COMP-012;
    - C001-REQ-0630 to 0634 to C001-COMP-013.
  - Extend the responsibility of C001-COMP-006 with the proxy reload.
  - Complete the two README rows.
  - Either add the SIGCONT step to C001-IF-012 §9 or drop it from §6.1.
- **Status:** open

### CR-33 — Grep outside a git repository has no scenario
- **Severity:** minor
- **Refs:** C001-REQ-0449, C001-AC-0449.1, C001-TS-0494
- **Evidence:**
  - "**Parity:** ripgrep applies `.gitignore` rules only inside a git repository by default; the Grep tool applies them outside a git repository too (C001-ADR-006)." — `10-spec/20-capabilities/CAP-04-file-and-search-tools/requirements.md:448`
  - "Given W is a git repository whose ".gitignore" holds the line "target/"" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:1141`. This is the only scenario of C001-AC-0449.1.
- **Why it matters:**
  - The revision records a behaviour that differs from ripgrep's default and from the library
    default.
  - An implementation that keeps the default passes C001-TS-0494 and still breaks the recorded
    behaviour.
  - The parity note then documents something that no test shows.
- **Suggested fix:** Add a row or scenario to C001-AC-0449.1 in which W is not a git repository
  and its `.gitignore` excludes `target/`.
- **Status:** open

### CR-34 — C001-US-0502 grew to 11 requirements with size hint S
- **Severity:** minor
- **Refs:** C001-US-0502, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530
- **Evidence:**
  - "- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-05" — `10-spec/20-capabilities/CAP-05-bash-tool/stories.md:30`
  - "C001-REQ-0525, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530" — `10-spec/20-capabilities/CAP-05-bash-tool/stories.md:32`
- **Why it matters:**
  - The story is still one outcome, so INVEST holds for independence and value. "Small" no longer
    holds.
  - The story now carries the whole report-file mechanism:
    - creation of the file;
    - validation into three outcomes;
    - clean-up;
    - the exemption from the `env` inputs;
    - simultaneous commands.
  - For comparison, C001-US-0504 has three requirements and is sized M.
  - Size hints feed the plan estimates.
- **Suggested fix:** Raise the size hint to M, or move C001-REQ-0527 to C001-REQ-0530 into a story
  of their own ("report the final directory reliably").
- **Status:** open

### CR-35 — The DoD preamble and the index ID counts are not updated
- **Severity:** minor
- **Refs:** C001-DOD-031, C001-NFR-016, C001-CON-19, C001-DOD-037
- **Evidence:**
  - "Scenarios tagged `@assumption` check behaviour that a requirement marks with an assumption" — `10-spec/70-dod.md:16`
  - "follows the assumption Q-evalsample-01 that C001-NFR-016 marks" — `10-spec/70-dod.md:20`
  - "| CON | 18 |" — `10-spec/00-index.md:101`. C001-CON-19 is defined at `10-spec/60-architecture/constraints.md:20`.
  - "| DOD | 36 |" — `10-spec/00-index.md:111`. C001-DOD-037 is defined at `10-spec/70-dod.md:86`.
  - "the other counts at the critic fixes of spec step 7" — `10-spec/00-index.md:93`. The TS count (930) is the revision's.
- **Why it matters:**
  - No scenario carries the tag any more, and C001-NFR-016 no longer marks an assumption. The
    preamble still tells readers to expect scenarios that may change at G2.
  - The index is P-01's navigation for the G2 re-approval.
- **Suggested fix:**
  - Replace the preamble sentences with "the fatigue-guard choices were confirmed by P-01 in
    Q-assumptions-01".
  - Set CON to 19 and DOD to 37, and make the note say which counts date from the revision.
- **Status:** open

### CR-36 — The epilogue's error redirection comes too late, and inherited shell options can change the exit status
- **Severity:** minor
- **Refs:** C001-IF-012, C001-REQ-0527, C001-TS-0557
- **Evidence:**
  - "`oxigent_status=$?; pwd -P >| "$OXIGENT_CWD_FILE" 2>/dev/null; exit "$oxigent_status"`" — `10-spec/50-interfaces/builtin-tools.md:194`
  - "| unsets the report variable                  | cd sub && unset OXIGENT_CWD_FILE" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:418`
- **Why it matters:**
  - Bash performs redirections left to right.
    - `>| "$OXIGENT_CWD_FILE"` fails when the variable is unset, as in that row of C001-TS-0557,
      or when it points at a path that cannot be written.
    - Its error is written before `2>/dev/null` takes effect.
    - A line such as `bash: : No such file or directory` therefore lands in the tool result that
      the model reads.
  - `eval "$1"` runs in the same shell, so options the command set stay in force for the epilogue.
    - Under `set -e`, a failing `pwd -P` (deleted directory) or a failing redirection exits the
      shell with status 1 before `exit "$oxigent_status"` runs.
    - Under `set -u`, an unset variable has the same effect.
    - The call then reports exit code 1 for a command that succeeded.
- **Suggested fix:**
  - Write the epilogue as
    `oxigent_status=$?; set +eu; { pwd -P >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status"`,
    or put `2>/dev/null` before the output redirection.
  - Add to the unset row of C001-TS-0557 that standard error holds no line from the epilogue.
- **Status:** partly resolved (fix verification 2026-11-29: the epilogue is fixed, the scenario
  part is open); unchanged at the 2026-12-02 re-review

### Rubric (revision set)
The rows apply to the reviewed set only. The plan and ideation-readiness rubrics do not apply to
this phase: TR-06 and TR-08 belong to 20-plan's re-mapping.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | pass |
| stories | S2 Value / outcome stated | pass |
| stories | S3 INVEST | CR-34 |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | pass |
| stories | S6 Traces to the ideation | pass |
| requirements | R1 Singular outcome | CR-31 |
| requirements | R2 Testable | CR-29 |
| requirements | R3 Unambiguous | CR-27, CR-30 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | CR-26 |
| requirements | R7 Consistent | CR-24, CR-25 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | CR-28 |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | pass |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-27, CR-31, CR-33 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no domain entity or invariant changed; only two glossary entries |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed; the three report outcomes of C001-IF-012 §9 form a decision table, not a lifecycle |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | CR-32 |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | CR-28 |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-35 |

Notes on the rows marked pass:
- **S1, S2, S5, S6:** stories whose requirement lists grew keep their persona, value line,
  out-of-scope line and "Traces to" line: C001-US-0201, 0301, 0502, 0503, 0504 and 0601. Each
  new requirement traces to a question answer or an ADR in its rationale.
- **R4:**
  - unwanted-behaviour for the error cases: C001-REQ-0239, 0325, 0326, 0527, 0630, 0631, 0633
    and 0634;
  - event-driven: C001-REQ-0240, 0528, 0529 and 0632;
  - state-driven: C001-REQ-0530.
- **R5:**
  - The report file and `OXIGENT_CWD_FILE` in C001-REQ-0510 to 0513 and 0527 to 0530 count as
    interface, not design: the command can observe them (C001-IF-001 §11), and P-01 decided them
    (Q-bashcwd-01).
  - Library names (`encoding_rs`, html5ever, the `regex` crate) appear only in rationales and
    interfaces.
- **R8:** the Windows path mapping (CR-25) is a mapping gap, not an infeasible requirement.
- **R9:** each new requirement cites the question or ADR it records. C001-REQ-0634 records
  Q-proxyscheme-02; its form is CR-29.
- **R10:** sizes and times carry units: 10 485 760 bytes, 131 072 bytes, 1 s, 16 777 216 bytes.
- **R12:** each new priority follows the related requirement or story:
  - C001-REQ-0240 is Could, like C001-REQ-0834;
  - C001-REQ-0527 to 0530 are Should, like C001-US-0502;
  - C001-REQ-0630 and 0631 are Must, following C001-REQ-0609;
  - C001-REQ-0632 and 0633 are Should, following C001-REQ-0618;
  - C001-REQ-0634 is Should, like C001-REQ-0629;
  - C001-REQ-0325 and 0326 are Must, like C001-REQ-0303.
- **N1 to N4:** C001-NFR-004 stays Security / integrity. Its metric and threshold are counts, and
  the cargo-deny bans and the source search run on the CI Linux runner.
- **A2:** the values are concrete (byte sequences, sizes, labels). By design, the canary proxy URL
  is written out only in the test code.
- **A3:** C001-TS-0519 now mixes one C001-REQ-0511 row with two C001-REQ-0527 rows, as C001-T-100
  asked. Accepted: the outcome is the same, and C001-TS-0557 holds the C001-REQ-0527 cases on
  their own.
- **A5:** the new `n/a` cells give reasons, for example "n/a: decoding never fails; invalid
  sequences are C001-REQ-0633".
- **D3:**
  - ERR-CFG-021 is added, with `ConfigErrorKind::UnsupportedProxyValue`.
  - ERR-TOOL-001, ERR-TOOL-012 and ERR-TOOL-020 are updated.
  - The retry table of C001-IF-014 §7 has the proxy-value row.
- **D5:** C001-ADR-001 to C001-ADR-010 are cited. The superseding notes for C001-ADR-005 and for
  point 4 of C001-ADR-009 are architect follow-ups in 20-plan, outside this phase.
- **O1:**
  - C001-DOD-002, 003, 005 and 006 extend their ranges to 0240, 0326, 0530 and 0634.
  - C001-DOD-037 covers the unit-level Windows terminal checks.
  - TR-05 is at 100 %.

Spec dimensions of the findings of this revision:

| Dimension | Findings |
|---|---|
| Completeness | CR-26, CR-33 |
| Consistency | CR-24, CR-25, CR-27, CR-35 |
| Testability | CR-29, CR-31 |
| Traceability | CR-28, CR-32, CR-34 |
| Ambiguity | CR-30 |
| Security (highest-risk areas) | CR-27, CR-30, CR-36 |

### G2 readiness after the revision
**Not ready as is.** No blocker is open, but five majors are.

Before the re-approval:
- fix CR-24, CR-27 and CR-28 (small edits);
- fix CR-25 (architect), after checking the mount fact on a Windows runner;
- P-01 answers Q-bashcwdgone-01 (CR-26; blocking for the re-approval), and the spec writer then
  adds the requirement.

The minors can be fixed in the same pass. CR-32 matters for the G3 re-mapping.

**Reviewed set of the 2026-11-28 re-review.** The frontmatter now holds this revision's set, so
the earlier set is reproduced here. The sentence "The reviewed set is in the frontmatter" in the
section below refers to this list: [C001-REQ-0207, C001-REQ-0223, C001-REQ-0515, C001-REQ-0612,
C001-REQ-0628, C001-REQ-0629, C001-REQ-0704, C001-REQ-0715, C001-REQ-0732, C001-REQ-0749,
C001-REQ-0757, C001-REQ-0758, C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771,
C001-REQ-0830, C001-REQ-0909, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930, C001-REQ-1002,
C001-REQ-1013, C001-REQ-1014, C001-REQ-1107, C001-REQ-1109, C001-REQ-1209, C001-REQ-1214,
C001-REQ-1216, C001-REQ-1220, C001-REQ-1228, C001-REQ-1232, C001-REQ-1236, C001-REQ-1242,
C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1247, C001-AC-0223.1,
C001-AC-0612.1, C001-AC-0628.1, C001-AC-0629.1, C001-AC-0715.1, C001-AC-0768.1, C001-AC-0769.1,
C001-AC-0770.1, C001-AC-0771.1, C001-AC-0920.1, C001-AC-0929.1, C001-AC-0930.1, C001-AC-1209.1,
C001-AC-1214.1, C001-AC-1216.1, C001-AC-1220.1, C001-AC-1242.1, C001-AC-1243.1, C001-AC-1244.1,
C001-AC-1245.1, C001-AC-1246.1, C001-AC-1247.1, C001-TS-02083, C001-TS-0661, C001-TS-0662,
C001-TS-0663, C001-TS-0664, C001-TS-0665, C001-TS-0666, C001-TS-0667, C001-TS-0668,
C001-TS-0669, C001-TS-0792, C001-TS-0793, C001-TS-0794, C001-TS-0795, C001-TS-0796,
C001-TS-0797, C001-TS-0798, C001-TS-0939, C001-TS-0941, C001-TS-0942, C001-TS-0943,
C001-TS-0944, C001-TS-1136, C001-TS-1137, C001-TS-1294, C001-TS-1295, C001-TS-1301,
C001-TS-1304, C001-TS-1310, C001-TS-1311, C001-TS-1312, C001-TS-1313, C001-TS-1314,
C001-TS-1316, C001-TS-1317, C001-TS-1318, C001-TS-1319, C001-TS-1320, C001-TS-1321,
C001-TS-1322, C001-TS-1323, C001-NFR-006, C001-NFR-016, C001-DOD-006, C001-DOD-007,
C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-020, C001-DOD-031, C001-IF-001, C001-IF-004,
C001-IF-010, C001-IF-011, C001-IF-012, C001-IF-014, C001-CON-05, C001-CON-16, C001-COMP-005,
C001-COMP-007, C001-COMP-013, C001-COMP-015, C001-US-0601, C001-US-0706, C001-US-0707,
C001-US-0903, C001-US-1203, C001-US-1204, C001-US-1205, C001-US-1206, C001-US-1207,
C001-US-1209]

### Fix verification (2026-11-29)

**Scope.** This sub-section verifies the fixes for CR-24 to CR-36 made in the critic fix pass of
spec step 7, and reviews the IDs that the fix pass added or changed and the IDs linked to them.
The IDs added for this verification are appended at the end of the frontmatter list, from
C001-REQ-0241 on; the earlier IDs of the list are unchanged. The set comprises:
- the new requirements C001-REQ-0241, 0531, 0635 and 0836, with C001-AC-0241.1, 0531.1, 0635.1
  and 0836.1 and their scenarios (C001-TS-02092 to 02094, 0566, 0568, 0684 to 0686, 0857, 0859
  and 0860), and the new story C001-US-0506;
- the amended requirements C001-REQ-0512, 0513, 0525, 0527, 0528, 0630 to 0632, 0634, 0834 and
  1239, C001-NFR-004, C001-DOD-018 and the 70-dod preamble;
- the new or changed scenarios C001-TS-04510, 0561, 0565, 0567, 0569, 0674, 0675, 0678, 07501,
  07502, 0856 and 0858;
- the linked IDs: C001-AC-0513.1, 0525.1, 0757.1 (with C001-REQ-0757) and 1239.1 (with
  C001-TS-1289 and 1290); C001-US-0205, 0502, 0601, 0807 and 1210; C001-DOD-002, 005, 006, 008
  and 012; C001-COMP-002, 004, 006, 012 and 013;
- interfaces: C001-IF-012 §9 and §10; C001-IF-014 §2 and §7; errors.md ERR-API-009, ERR-CFG-021,
  ERR-TOOL-009, ERR-TOOL-012 and ERR-TOOL-022; C001-IF-002 §1 and §6 and the C001-IF-003 `$defs`
  of the permission values (D-001); the C001-IF-012 and C001-IF-014 rows of the interface
  register;
- architecture §6.1, §6.2 and the Realizes lists; the 00-index counts.

P-01's answers of questions-log Rounds 14 to 16 are taken as final: Q-ctrlcinherit-01,
Q-apiredirect-01, Q-bashcwdgone-01, Q-permjson-01 (D-001) and Q-bashwdgone-01.

Not in the set:
- lint TR-06 for C001-REQ-0241, 0531, 0635 and 0836: the planner adds the `implements` entries in
  parallel;
- the earlier findings CR-9, CR-19, CR-20 and CR-22, which keep their last status.

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 4 errors, 0 warnings, 0 info. All four are TR-06 for
  C001-REQ-0241, 0531, 0635 and 0836. The 34 TR-08 errors of the revision review are gone.
- `sdd trace 001`:
  - TR-01 to TR-05 at 100 % (74 US, 456 REQ, 456 AC with scenarios, 16 NFR, every REQ and NFR
    covered by a DoD item);
  - TR-08 at 948 of 948, TR-06 at 452 of 456 (the four above);
  - "open items: 4". No marker is live in 10-spec: every marker text found there sits in
    backticks in questions-log.md.
- `sdd status`: 10-spec in-revision, one open defect (D-001).
- `git diff HEAD` of `10-spec/` for the changed lines.

**Limitations.**
- Not run:
  - the zsh `pwd` behaviour of CR-39, taken from zsh's source as the critic knows it;
  - MSYS bash's `pwd -W` and Git for Windows' `/tmp` mount. C001-IF-012 §9 has C001-T-052 verify
    `pwd -W`, and the second Given of C001-TS-0569 checks the mount on the runner.
- The JSON Schema was read, not validated by a tool; the signature sheet was read, not compiled.
- Not re-read: the unchanged requirements of the touched capabilities, the state machines and the
  20-plan files.

### Fix verification — status of CR-24 to CR-36
| Finding | Was | Status | Evidence |
|---|---|---|---|
| CR-24 | major | resolved | The statement of C001-REQ-0632 now holds "a label that the standard maps to its `replacement` encoding counting as naming no encoding" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:219`). The rationale records "This refines Q-webfetchcharset-02, whose label lookup now runs without the replacement encoding, and is presented to P-01 at the G2 re-approval" (`:220`). C001-TS-0678 adds a `hz-gb-2312` row (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:897`) |
| CR-25 | major | resolved | "Windows (Git Bash): the same with `builtin pwd -W` in place of `builtin pwd -P`." (`10-spec/50-interfaces/builtin-tools.md:221`). C001-REQ-0525 covers the mount form (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`). The conventions put W under `%TEMP%` (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:25-28`), and C001-TS-0569 adds the case (`:991`). The runner checks stay with C001-T-052 (`builtin-tools.md:233-236`). A wording gap is left: CR-37 |
| CR-26 | major | resolved | Q-bashcwdgone-01 was answered "Reset with notice" (`10-spec/questions-log.md:446`). C001-REQ-0531 (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`); the start-directory check of C001-IF-012 §9 (`10-spec/50-interfaces/builtin-tools.md:195-207`); C001-TS-0566 and 0567. The C001-TS-0561 row is now "does not run its command" (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:549`). The working-directory case that the fix opened went to P-01 (Q-bashwdgone-01, Round 16). New: CR-38, CR-39 |
| CR-27 | major | resolved | C001-REQ-0512: "or holds anything other than a readable regular file whose content names an existing directory by an absolute path, a symbolic link, a directory and a FIFO included" (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:118`). C001-REQ-0527: "inspected without following a symbolic link" (`:145`). C001-TS-0565 puts a directory, three kinds of link and a FIFO at the report path, bounded by a 10 000 ms timeout (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:389-408`) |
| CR-28 | major | resolved | C001-NFR-004: "THE workspace SHALL hold no TLS implementation other than rustls, no second rustls crypto provider and no process-wide installation of a rustls crypto provider" (`10-spec/30-nfr/nfr.md:59`), with metric parts (a) to (c) and one CI check per part (`:60-65`). C001-DOD-018: "The three CI checks of C001-NFR-004 each report 0" (`10-spec/70-dod.md:66`) |
| CR-29 | minor | resolved | C001-REQ-0634: "THE WebFetch tool SHALL NOT send a page request to, or open a connection to, a proxy" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:261`), verified at the boundary by C001-TS-0683. C001-TS-0682 is tagged `@unit`, with the reason (`10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:1137-1144`), and C001-DOD-006 counts `@unit` scenarios as unit tests (`10-spec/70-dod.md:54`) |
| CR-30 | minor | resolved | C001-REQ-0630: "not already refused for its HTTP status (C001-REQ-0617), its `Content-Type` header (C001-REQ-0618) or its content coding (C001-REQ-0635)" (`10-spec/20-capabilities/CAP-06-web-tools/requirements.md:119`). C001-REQ-0631: "without reading further from it once the count has passed 10 485 760 bytes" (`:127`). C001-IF-012 §10 has "Content coding", "Counted bytes" and the order of checks (`10-spec/50-interfaces/builtin-tools.md:441-468`). The new C001-REQ-0635 lacks the same precedence clause: CR-42 |
| CR-31 | minor | resolved | C001-REQ-0834 keeps the permission reload only (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`); C001-REQ-0836 holds the proxy reload (`:310`). C001-TS-0857: "And the Bash tool result holds the standard output "[]"" (`10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/acceptance.md:814`). A stale link to C001-REQ-0834 is left: CR-41 |
| CR-32 | minor | resolved | Realizes lists of C001-COMP-002 (`10-spec/60-architecture/architecture.md:57`), 004 (`:75`), 006 (`:93`, responsibility `:92`), 012 (`:147`) and 013 (`:156`); register rows of C001-IF-012 and C001-IF-014 (`10-spec/50-interfaces/README.md:23, 25`); "stop = SIGTERM, then SIGCONT, to the group" (`10-spec/50-interfaces/builtin-tools.md:340-341`) |
| CR-33 | minor | resolved | "Scenario: C001-TS-04510 — Outside a git repository the .gitignore rules still apply" (`10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:1148`), listed in the coverage row (`:1260`) |
| CR-34 | minor | resolved | C001-US-0502 now has "**Size hint:** M" (`10-spec/20-capabilities/CAP-05-bash-tool/stories.md:30`); the new C001-US-0506 holds C001-REQ-0527 to 0531 (`:66-74`) |
| CR-35 | minor | resolved | Preamble: "were confirmed by P-01 in Q-assumptions-01 (questions-log Round 12), so no scenario and no item rests on an assumption" (`10-spec/70-dod.md:16-18`). Index: "| CON | 19 |" and "| DOD | 37 |" (`10-spec/00-index.md:101, 111`); its REQ (456) and TS (948) counts equal `sdd trace 001` |
| CR-36 | minor | partly resolved | The epilogue is now `oxigent_status=$?; set +eu; { builtin pwd -P >| "$OXIGENT_CWD_FILE"; } 2>/dev/null; exit "$oxigent_status"` (`10-spec/50-interfaces/builtin-tools.md:219`), with its reasons (`:222-228`). Open: no scenario checks either property. The row "unsets the report variable" of C001-TS-0557 (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:462`) still checks only the directory and the notice (`:453-454`), and no scenario runs a command that leaves `set -e` or `set -u` in force. Owner: test designer |

### Fix verification — summary
Open in the reviewed set after this verification:

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 7 |

- CR-24 to CR-35 are resolved. CR-36 is partly resolved: its scenario part is open.
- New, all minor: CR-37 to CR-42.
- Owners:
  - spec writer: CR-37, CR-38, CR-40, CR-42, and CR-41 for C001-REQ-0528;
  - test designer: CR-36, CR-39, the AC split of CR-38, and CR-41 for the note under
    C001-TS-02090;
  - architect: the C001-IF-012 parts of CR-39 and CR-42.

### Fix verification — brief-specific checks
1. **The architect's two details in "Working directory gone too" match C001-REQ-0531.**
   - Current directory: "The session's current directory is left as it was, so the next Bash
     call runs the check again" (`10-spec/50-interfaces/builtin-tools.md:213-214`) matches "No
     command ran, so the start directory stays as selected, and every later Bash call fails the
     same way until the working directory exists again."
     (`10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:154`).
   - Report file: "A report file created for the call is removed (C001-REQ-0528)."
     (`builtin-tools.md:214-215`). The trigger of C001-REQ-0528, "WHEN a Bash call ends", covers
     this ending, and the row "does not run its command" of C001-TS-0561 tests it. The list of
     endings and the rationale of C001-REQ-0528 do not name it: CR-41.
   - No reset notice on the error result: the interface (`builtin-tools.md:212-213`), the
     rationale of C001-REQ-0531 and C001-TS-0568 agree.
2. **C001-IF-012 §9, other parts.**
   - The `pwd -W` epilogue, the link and FIFO handling and the start-directory check agree with
     C001-REQ-0512, 0513, 0525, 0527 and 0531.
   - A tool result carries the notice once (C001-REQ-0513 rationale; C001-TS-0567).
   - The mount-form wording of C001-REQ-0525 is CR-37. The bash-only assumption of the
     deleted-directory case is CR-39.
3. **C001-IF-012 §10.**
   - The check order (redirect, status, media type and coding, `Content-Length`;
     `builtin-tools.md:457-465`) matches the clause of C001-REQ-0630 and C001-TS-0675.
   - The cap counts the bytes received (`:453-456`), as the rationale of C001-REQ-0630 says.
   - A coded body is refused (`:441-446`) with the third text of ERR-TOOL-022, which
     C001-TS-0684 expects.
   - The precedence in C001-REQ-0635 itself is CR-42.
4. **C001-IF-014 §2 and §7, ERR-API-009.** Consistent with C001-REQ-0241 and its scenarios:
   - "A response with a status from 300 to 399 is an API error: it is not retried (§7), no
     request is sent to the `Location` URL" (`10-spec/50-interfaces/messages-api-usage.md:79-80`);
     the §7 row (`:159`);
   - ERR-API-009, whose text "Messages API answered HTTP <status> (redirect not followed); check
     the base URL" (`10-spec/50-interfaces/errors.md:96`) holds both strings C001-TS-02092
     expects;
   - the absent `api_error_status` follows C001-REQ-0225, and C001-TS-02093 expects the category
     `unknown`, as the row gives.
5. **D-001.** The spelling table of C001-IF-002 §6
   (`10-spec/50-interfaces/oxigent-protocol-api.md:539-548`), the C001-IF-003 `$defs`
   (`10-spec/50-interfaces/message.schema.json:20-90`) and C001-TS-07501 and 07502 agree. The
   schema's tool-name pattern matches the grammar of C001-IF-011 §2. Two points apply P-01's
   "snake_case everywhere" in a way worth one line at the G2 presentation; they are not findings:
   - the `mode` of a `set_mode` update keeps "acceptEdits", under the existing rule "permission
     modes keep the reference spelling (`acceptEdits`) because settings files share it"
     (`oxigent-protocol-api.md:22-23`); Q-permjson-01 did not list PermissionMode;
   - the rule field is `specifier`, the Rust field name, where the reference has `ruleContent`;
     the parity column records it (`:541`).
6. **Q-ctrlcinherit-01** is applied in architecture §6.1 (`10-spec/60-architecture/architecture.md:253`),
   §6.2 (`:342-343`), the rationale of C001-REQ-1239 and the harness note under C001-TS-1290.
   The statement of C001-REQ-1239 is CR-40.
7. **Rounds 14 to 16:** no contradiction with P-01's answers found.
   - Q-apiredirect-01 → C001-REQ-0241, C001-IF-014 §2 and §7, ERR-API-009.
   - Q-bashcwdgone-01 → C001-REQ-0531, C001-REQ-0513, C001-IF-012 §9.
   - Q-bashwdgone-01 → C001-REQ-0531, ERR-TOOL-009.
   - Q-permjson-01 → C001-IF-002 §6, C001-IF-003, C001-TS-07501 and 07502.
   - Q-ctrlcinherit-01 → as point 6.
8. **Index and DoD:** the index counts equal `sdd trace 001` (74 US, 456 REQ and AC, 948 TS). The
   ranges of C001-DOD-002, 005, 006 and 008 reach 0241, 0531, 0635 and 0836.

### CR-37 — C001-REQ-0525 treats a mount form of the shell's final directory as that directory, while C001-IF-012 §9 and its own rationale make a mount form in the report a bad report
- **Severity:** minor
- **Refs:** C001-REQ-0525, C001-AC-0525.1, C001-TS-0569, C001-IF-012
- **Evidence:**
  - "and the same directory shown by Git Bash under one of its own mount points (for example `/tmp/dir`) while it is the shell's current directory at the end of a command, as one directory when it applies C001-REQ-0510 to C001-REQ-0513." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:282`
  - "Report content that a command writes into the file itself is mapped only from the drive form: a mount form such as `/tmp/dir` or `/usr/bin` written there names no Windows directory and stays a bad report" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:283`
  - "or it is a Git Bash path without a drive letter, such as `/usr/bin` or `/tmp/w`, which only the shell's mount table could map (the epilogue never writes this form; only a command that writes the file itself can);" — `10-spec/50-interfaces/builtin-tools.md:281-283`
  - Row 3 of C001-TS-0569 writes "printf '/tmp/%s/sub' "${PWD##*/}" > "$OXIGENT_CWD_FILE"; exit 0" while the shell stays in W — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:1003`
- **Why it matters:**
  - Take W under `%TEMP%` and the command
    `cd sub && printf '%s' "$PWD" > "$OXIGENT_CWD_FILE" && exit 0`.
    - The report holds `/tmp/<name>/sub`: the mount form of the shell's current directory at the
      end of the command.
    - The statement makes it W/sub: inside, exit code 0, so it carries over without a notice.
    - The interface and the rationale make it a bad report: reset to W with the notice.
  - The runtime sees only the content. It cannot tell whether a path was the shell's current
    directory, so the qualifier of the statement cannot be decided at the boundary.
  - Row 3 of C001-TS-0569 does not reach the conflict, because its path is not the shell's
    directory.
  - Minor: the case needs a command that writes the report itself, and the rationale of the same
    entry states the rule.
- **Suggested fix:**
  - Restate the third form as what the runtime receives, for example "a final directory under one
    of Git Bash's mount points (for example `/tmp`), which the directory report gives in its
    Windows form".
  - State in C001-REQ-0512 that a mount form in the report names no directory, or add this case
    to C001-TS-0569 with the reset outcome.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-38 — C001-REQ-0531 bundles two outcomes under one SHALL
- **Severity:** minor
- **Refs:** C001-REQ-0531, C001-AC-0531.1, C001-TS-0566, C001-TS-0568
- **Evidence:**
  - "THEN THE Bash tool SHALL start that command in the working directory of the query when that working directory is an existing directory at that moment, and otherwise return, without running the command, an error result that carries the not-found error kind and names the working directory of the query." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:153`
  - "### C001-REQ-0531 — Start in the working directory when the start directory no longer exists, or return an error when that is gone too" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:151`
- **Why it matters:**
  - R1: the reset (Q-bashcwdgone-01) and the `not_found` error (Q-bashwdgone-01) have different
    conditions and outcomes and can fail independently. C001-TS-0566 and C001-TS-0568 already
    test them apart.
  - This is the pattern of CR-31, which the fix pass split. It is minor for the same reasons: one
    trigger, one priority, separate scenarios.
- **Suggested fix:** Split C001-REQ-0531 into the start in the working directory (with the notice
  of C001-REQ-0513) and the `not_found` error result when the working directory is gone too, each
  with its own AC; or record in the rationale why one statement is kept.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-39 — The deleted-directory row of C001-TS-0566 assumes bash, while C001-REQ-0507 also runs commands with zsh
- **Severity:** minor
- **Refs:** C001-TS-0566, C001-REQ-0531, C001-REQ-0507, C001-IF-012
- **Evidence:**
  - "the previous Bash command, started in W/sub, was "rm -rf \"$PWD\"" and exited with code 0, so it left no directory report (C001-REQ-0527)" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:505`
  - "Then the standard output in the tool result is W and the exit code is 0" and "And the tool result ends with "Shell cwd was reset to " followed by W" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:493-494`
  - "or `pwd` printed nothing (bash does so when the final directory was deleted), so the epilogue left the file empty." — `10-spec/50-interfaces/builtin-tools.md:299-300`
  - "THE Bash tool SHALL run commands with the shell named by the runtime process's `SHELL` environment variable when that shell is bash or zsh" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:75`
  - "It then leaves no directory report, so C001-REQ-0527 keeps the deleted directory" — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:154`
- **Why it matters:**
  - zsh's `pwd` builtin, `-P` included, falls back to the logical `$PWD` when the physical lookup
    fails, and returns 0. Under zsh the epilogue therefore writes the deleted path, which is a bad
    report (C001-REQ-0512):
    - the deleting command's tool result gets the notice;
    - the next `pwd` starts in W through the report reset, without a notice.
  - The row expects the notice on the `pwd` call. On a Linux or macOS job whose `SHELL` is zsh
    (macOS's default login shell), it fails against a correct implementation.
  - The end state is the same either way: the next start is in W, and one notice is given.
  - Verification: zsh's behaviour is taken from its source as the critic knows it; it was not run
    in this review.
- **Suggested fix:**
  - Give the row the Given "SHELL names bash", or let the Then accept the notice on either call.
  - Add to C001-IF-012 §9 step 4 and to the rationale of C001-REQ-0531 that zsh reports the
    deleted path, which resets through C001-REQ-0512.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-40 — C001-REQ-1239 promises the interrupt without a condition while its rationale says it is not met on Windows when the parent ignores Ctrl+C
- **Severity:** minor
- **Refs:** C001-REQ-1239, C001-AC-1239.1, C001-TS-1289
- **Evidence:**
  - "WHILE a turn runs, WHEN the user sends an interrupt signal (Ctrl+C), THE CLI app SHALL interrupt the turn through the SDK so that the turn ends with its result recorded in the session." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:430`
  - "On Windows the requirement is not met when the parent process started the CLI app with Ctrl+C ignored; P-01 accepted that residual risk" — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:431`
  - "On Windows the harness starts oxigent with Ctrl+C handling enabled." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:1562`
- **Why it matters:**
  - P-01's acceptance (Q-ctrlcinherit-01) is applied correctly in architecture §6.1, the parity
    notes and the harness note.
  - The statement still promises the interrupt in every setting. A tester who starts `oxigent`
    from Git Bash on Windows records a failure of a requirement that the spec itself declares
    unmet there (R7).
- **Suggested fix:** Put the condition in the statement, for example "WHILE a turn runs and the CLI
  app's process has Ctrl+C processing enabled, WHEN the user sends an interrupt signal (Ctrl+C),
  …", and keep the Windows case and Q-ctrlcinherit-01 in the rationale.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-41 — Two links still describe the state before the split of C001-REQ-0834 and before Round 16
- **Severity:** minor
- **Refs:** C001-TS-02090, C001-REQ-0240, C001-REQ-0836, C001-REQ-0528, C001-TS-0561
- **Evidence:**
  - "The reload re-applies the proxy variables of the `env` settings key (C001-REQ-0834 as amended under Q-proxyreload-01, questions-log Round 13)" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:349-350`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as these files are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "WHEN a Bash call ends, whether its command exited, timed out, was interrupted or cancelled, or failed to start, THE Bash tool SHALL remove the report file (C001-IF-012 §9) that it created for that call before it reports the call as ended." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:161`
  - "A start directory that no longer exists no longer makes a command fail to start (C001-REQ-0531)." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:162`
  - The C001-TS-0561 row "does not run its command" with the setup "the test removed the working directory W after the previous call" — `10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:549`
- **Why it matters:**
  - The note under C001-TS-02090 sends the reader to a requirement that no longer holds the proxy
    reload. C001-REQ-0240 now depends on C001-REQ-0836.
  - The list of endings in C001-REQ-0528 and its rationale omit the call that C001-REQ-0531 ends
    without running the command when the working directory is gone too. C001-TS-0561 tests that
    ending under C001-AC-0528.1, and C001-IF-012 §9 removes its report file.
  - The trigger "WHEN a Bash call ends" still covers the ending, so this is wording only.
- **Suggested fix:**
  - Cite C001-REQ-0836 in the note under C001-TS-02090.
  - Add "or was not run (C001-REQ-0531)" to the list in C001-REQ-0528, and replace the rationale
    sentence with: a missing start directory starts the command in the working directory, a
    missing working directory ends the call without running it (C001-REQ-0531), and both remove
    the file.
- **Status:** open; unchanged at the 2026-12-02 re-review

### CR-42 — C001-REQ-0635 leaves its precedence, and the Accept-Encoding rule that its AC tests, to the rationale
- **Severity:** minor
- **Refs:** C001-REQ-0635, C001-AC-0635.1, C001-TS-0675, C001-TS-0686, C001-REQ-0617, C001-IF-012
- **Evidence:**
  - "IF the response to a page request has a `Content-Encoding` header whose value, compared without regard to letter case and surrounding white space, is non-empty and other than `identity`, THEN THE WebFetch tool SHALL return an error result of kind `unsupported_media_type` that names the content coding, without sending the secondary request." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:210`
  - "IF a page request fails, is answered with a further same-host redirect after the call has followed 10 redirects (C001-REQ-0614), is answered with an HTTP status of 400 or above, or the secondary request fails, THEN THE WebFetch tool SHALL return an error result that names the failure and, when there is one, the HTTP status code." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:193`
  - "the header "Content-Encoding: gzip" | http_status (ERR-TOOL-021) naming the status code 404" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:364`
  - "#### C001-AC-0635.1 — A response with a Content-Encoding other than identity is refused as unsupported_media_type naming the coding, before its body is read and without a secondary request; page requests send no Accept-Encoding" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:810`
  - "Scenario Outline: C001-TS-0686 — A page request sends no Accept-Encoding header: <path>" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:847`
- **Why it matters:**
  - A 404 with `Content-Encoding: gzip` meets both statements, with different kinds. So does a
    same-host redirect whose body the server compressed, which C001-REQ-0614 follows.
    C001-REQ-0630 received the clause "not already refused for its HTTP status" for exactly this
    reason (CR-30); C001-REQ-0635 did not. Only the rationale and C001-IF-012 §10 give the order.
  - No requirement statement says that page requests send no `Accept-Encoding`, or that the coded
    body is refused before it is read. C001-AC-0635.1, C001-TS-0684 and C001-TS-0686 verify rules
    that only the rationale and the interface state.
  - Which text wins for a response refused for both its media type and its coding (`image/png`
    with gzip) is not stated either. Both give `unsupported_media_type`, with different texts.
- **Suggested fix:**
  - Add to the statement of C001-REQ-0635 "not already refused or followed for its HTTP status
    (C001-REQ-0614, C001-REQ-0615, C001-REQ-0617)" and "before reading any body byte".
  - State the absent `Accept-Encoding` header in a requirement statement (C001-REQ-0610 or a new
    one), or move C001-TS-0686 under the requirement that states it.
  - Name in C001-IF-012 §10 the text that wins when the media type and the coding both fail.
- **Status:** partly resolved at the 2026-12-02 re-review: the precedence over the HTTP status and
  the media type, and the text for a response refused for both (C001-TS-0687), are settled; the
  redirect clause and the `Accept-Encoding` statement are open (table of the 2026-12-02 section).

### Fix verification — rubric (fix set)
The rows apply to the IDs of this verification only. The plan and ideation-readiness rubrics do
not apply to this phase.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | pass |
| stories | S2 Value / outcome stated | pass |
| stories | S3 INVEST | pass |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | pass |
| stories | S6 Traces to the ideation | pass |
| requirements | R1 Singular outcome | CR-38 |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-37, CR-41 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | CR-37, CR-40, CR-42 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-39 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-36 |
| acceptance | A5 `n/a` cells justified | pass |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | n/a: no domain entity or invariant changed; the D-001 JSON form is an interface of existing values |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | n/a: no lifecycle changed |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | pass |

Notes on the rows marked pass:
- **S1 to S6:** C001-US-0506 names P-02, states its value ("no session stuck on a deleted or
  unknown directory"), is sized M for five requirements, has an out-of-scope line towards
  C001-US-0502 (and C001-US-0502 one towards it), and traces to C001-GOAL-03.
- **R2:** C001-REQ-0634 is now an observable guarantee (C001-TS-0683); C001-REQ-0241 is observed
  through the result text and the second server R of C001-TS-02092.
- **R4:** unwanted-behaviour for C001-REQ-0241, 0531 and 0635; event-driven for C001-REQ-0836;
  optional-feature with SHALL NOT for C001-REQ-0634.
- **R5:** `pwd -W`, `set +eu`, `O_NOFOLLOW` and `O_NONBLOCK` stay in C001-IF-012 §9; the
  requirements name observable outcomes only.
- **R6:** inputs, outputs and error cases of the four new requirements are in C001-IF-012 §9 and
  §10, C001-IF-014 §2 and §7 and errors.md.
- **R8:** `pwd -W` has the `cygpath -m` fallback and a runner check in C001-T-052; the open flags
  go through the safe `OpenOptionsExt::custom_flags` (C001-CON-16).
- **R9:** each new requirement cites a P-01 answer of Rounds 14 to 16 or a critic finding.
  C001-REQ-0635 is the architect's rule that CR-30 asked for, with a parity note, flagged for the
  G2 re-approval.
- **R10:** 10 485 760 bytes, 10 000 ms, HTTP 300 to 399.
- **R12:** C001-REQ-0241 is Must, like C001-REQ-0221 and 0224; C001-REQ-0531 is Should, like
  C001-US-0506; C001-REQ-0635 is Should, like C001-REQ-0618; C001-REQ-0836 is Could, like
  C001-REQ-0834, and C001-REQ-0240 follows it.
- **N1 to N5:** C001-NFR-004 stays Security / integrity, counts with threshold 0 for each part,
  three CI checks on the Linux runner, and C001-DOD-018 covers all three.
- **A1, A3, A5:** TR-02 and TR-03 are at 100 %; each new scenario checks one behaviour; the new
  coverage cells give reasons.
- **D3:** ERR-API-009 (category `unknown`, no retry), the second text of ERR-TOOL-009, the third
  text of ERR-TOOL-022 and ERR-CFG-021 citing C001-REQ-0836; their texts match C001-TS-02092,
  C001-TS-0568 and C001-TS-0684.
- **D4:** C001-REQ-0241 and 0836 are in the Realizes list of C001-COMP-002, 0836 in that of
  C001-COMP-006, 0531 in that of C001-COMP-012 and 0635 in that of C001-COMP-013.
- **D5:** architecture §6.2 records the answers of Rounds 14 to 16 and the architect's choices of
  the fix pass (`10-spec/60-architecture/architecture.md:332-354`).
- **O1 to O3, X1:** see brief-specific check 8; C001-DOD-018 evidence is command output for three
  counts; the index stays navigation only.

### Fix verification — G2 readiness
**Ready for the re-approval as far as the revision set goes.** No blocker and no major is open
among CR-24 to CR-42.

- Before the re-approval: the planner's `implements` entries for C001-REQ-0241, 0531, 0635 and
  0836 (TR-06).
- The seven open minors (CR-36 partly, CR-37 to CR-42) are small edits. Fix them in the same pass
  or carry them into 20-plan; CR-39 matters for the macOS CI job.
- At the re-approval, P-01 sees:
  - the replacement-label refinement of Q-webfetchcharset-02 (C001-REQ-0632);
  - the refusal of content-coded page bodies, a parity difference (C001-REQ-0635);
  - the two spelling points of D-001 (brief-specific check 5).
- CR-9, CR-19, CR-20 and CR-22 were not re-reviewed. The 2026-11-28 re-review left CR-9 and CR-19
  open as majors.

## Re-review (spec step 7 re-run, 2026-11-28)

**Scope.** This is a focused re-review, not a full one. It covers:
- the fixes for CR-1 to CR-18;
- the new requirements C001-REQ-0628, 0629, 0768 to 0771, 0929, 0930 and 1243 to 1247, with
  their AC and TS;
- the revised requirements, interfaces, NFRs, DoD items, state machines, sequences and glossary
  entries that link to those IDs;
- the IDs that each earlier finding cites.

The reviewed set is in the frontmatter. P-01's answers taken into account are questions-log
Round 8 and Round 9, plus the four new fatigue-guard rows (Q-permupdate-01, Q-resumecwd-01,
Q-evalsample-01, Q-webfetch-01).

**Checks run.**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-05 at 100 % (73 US, 438 REQ, 438 AC with scenarios, 16 NFR).
- Open items: 30. Of these, 26 are markers in 10-spec, all listed in `85-open-items.md`
  ("Total: 26"). The other 4 are the ideation assumptions A-1 to A-4
  (`00-ideation/ideation.md:180-183`). The generated list is therefore current.

**Limitations.**
- Read in full or for the changed parts:
  - requirements: the revised parts of CAP-06, CAP-07, CAP-09 and CAP-12, plus C001-REQ-0207,
    0223, 0515 and 0830, and the acceptance scenarios that are new or changed with them;
  - C001-IF-001: §4, §7, §9 (`TrustRequest`), §10 and §11;
  - C001-IF-004: in full;
  - C001-IF-011: §1 to §3, §6 and §8 to §10;
  - C001-IF-012 §10, C001-IF-014 §2 and C001-IF-010 §4;
  - the rows that changed in errors.md and in state-machines §3 to §5;
  - the resume sequence and the glossary entries of the new terms;
  - architecture §6.1 and §6.2, C001-NFR-006, C001-NFR-016, 70-dod, 00-index and the
    scope.md constraints.
- Not re-read: the stories (none changed, and TR-01 is at 100 %), unchanged capabilities and
  the research notes.
- The cloud-provider facts in CR-21 (the AWS and Alibaba Cloud metadata addresses) come from
  provider documentation known to the critic. They were not checked online in this review. The
  address-range arithmetic was checked.
- The `@oracle` method of C001-TS-1136 and C001-TS-1137 ("the project context the oracle
  records") was not checked against Claude Code's behaviour.
- Diagrams were not rendered. Signature sheets were read, not compiled.

## Summary
Findings still open after the re-review. Resolved findings are not counted.

| Severity | Count |
|---|---|
| blocker | 0 |
| major | 3 |
| minor | 6 |

- **Major:**
  - CR-9: reopened and raised from minor. The fix made the requirement and the interface
    disagree the other way round.
  - CR-19 (new): the escaping scenarios never reach a prompt.
  - CR-21 (new): cloud metadata endpoints outside the link-local ranges stay reachable.
- **Minor:**
  - CR-12, CR-13 and CR-14 are partly resolved.
  - CR-20, CR-22 and CR-23 are new.
- **First-review findings:** 14 resolved, 3 partly resolved, 1 open.

| Finding | Status | Short evidence |
|---|---|---|
| CR-1 | resolved | C001-REQ-1220 restated as the handler's answer; C001-TS-1319; Q-trustcli-01 confirmed in Round 8 |
| CR-2 | resolved | C001-REQ-1209 split; C001-REQ-1243 to 1245; Q-typeahead-02 answered; C001-TS-1294 now has `Bash(sleep *)`. The wording issue that remains is CR-20 |
| CR-3 | resolved | Narrowest-rule suggestions (C001-REQ-0768, IF-011 §9); the prompt shows the saved updates (C001-REQ-1246); C001-TS-1316, C001-TS-0794. The ambiguity that remains is CR-22 |
| CR-4 | resolved | C001-REQ-1242 widened to every value on standard error; C001-TS-1320, C001-TS-1321. Two of its older scenarios cannot reach a prompt (CR-19) |
| CR-5 | resolved | C001-REQ-0628, C001-REQ-0629, IF-012 §10, NFR-006 connection seam; Q-proxy-01 and Q-proxycli-01 answered |
| CR-6 | resolved | DOD-013 lists 18 requirements; new `@oracle` scenarios C001-TS-0939, 1136, 1137; the other parity rows reworded |
| CR-7 | resolved | C001-REQ-0769 to 0771, IF-011 §10, C001-TS-0795 to 0798; still an assumption (Q-permupdate-01) |
| CR-8 | resolved | C001-REQ-0929, C001-REQ-0930, IF-001 §10, ERR-DIAG-015; still an assumption (Q-resumecwd-01). What remains is CR-23 and a stale open item (CR-13) |
| CR-9 | **open**, now major | C001-REQ-0223 and C001-TS-02083 put the jitter above the cap; IF-001 §4 and architecture §6.2 keep it within the cap |
| CR-10 | resolved | C001-REQ-0830, state-machines §4 and IF-001 §9 depend on loaded files only |
| CR-11 | resolved | C001-CON-05 records the narrowing; the C001-DEC-006 note waits for the next ideation revision, as suggested |
| CR-12 | partly | Link-local addresses are now refused. The rest of the posture is a fatigue-guard assumption, not a P-01 answer. The new gap is CR-21 |
| CR-13 | partly | The earlier instances are fixed. New stale entries: index counts and "pending" ACs, 12 Acceptance fields in backticks, the open item of C001-REQ-0930 |
| CR-14 | partly | TS blocks documented; the CAP-07 block has one free ID left and no overflow block |
| CR-15 | resolved | Step 1a in C001-REQ-0715, state-machines §3, C001-TS-0792 |
| CR-16 | resolved | Q-pipedinput-01 answered "Keep as Could" |
| CR-17 | resolved | 20 scenarios, 3 runs, majority (C001-NFR-016, C001-DOD-031); still an assumption (Q-evalsample-01) |
| CR-18 | resolved | C001-REQ-0515 parity note reworded; C001-REQ-0207 names the helper's environment; IF-001 §11 table |

## Residual risks for gate G2
The spec accepts these risks, but P-01 has not answered them explicitly.

1. **WebFetch reaches private, unique-local and shared address space after approval**
   (Q-webfetch-01, set by the fatigue guard).
   - This covers RFC 1918 and fc00::/7, and also 100.64.0.0/10, which the spec does not name.
   - Approval includes a bare `WebFetch` allow rule and `bypassPermissions`, so no per-call view
     by the user is needed.
   - The range holds two cloud metadata endpoints:
     - AWS's IPv6 address `fd00:ec2::254`. The spec writer's note is correct: its first byte
       0xfd lies in fc00::/7 (fc00:: to fdff:…), not in fe80::/10, and C001-TS-0669 asserts that
       `[fd00::5]` stays reachable.
     - Alibaba Cloud's `100.100.100.200`, in 100.64.0.0/10.
   - Exposure needs an instance that answers a GET without headers.
   - NAT64 is already recorded as a residual risk (`architecture.md:249`).
   - See CR-21 and the question Q-webfetch-02.
2. **Terminal state set by result text that is not escaped.**
   - `architecture.md:247` records this residual risk: "result text on standard output is
     written unchanged as data for scripts (C001-REQ-1208), so terminal state it sets in an
     interactive session can still affect later output".
   - In the `text` format at a terminal, model-steered result text could, for example, leave
     concealed or same-colour text that hides the next turn's approval prompt on standard error.
   - The architect can close this without P-01, for example by resetting terminal attributes
     before each prompt when standard error is a terminal (C001-IF-004).
3. **Callback permission updates persist** (Q-permupdate-01).
   - Updates with destination `user`, `local` or `project` can remove or replace deny rules of
     the user settings file and of the saved-permission file, for good.
   - A `SetMode` update with a file destination saves `permissions.defaultMode`.
   - Callbacks are trusted application code, and the CLI app never suggests these kinds
     (`50-interfaces/permission-rules.md:222`).
4. **Changed input is checked against deny rules only** (Q-updatedinput-01). A callback can
   redirect a call to a protected path or past an ask rule
   (`20-capabilities/CAP-07-permissions/requirements.md:459`).
5. **Resume from another directory** (Q-resumecwd-01).
   - The session runs with the recorded directory's settings, trust state and saved permissions.
   - The query's `cwd`, or the CLI app's working-directory flag, only produces a warning.
   - A session whose recorded directory was removed cannot be resumed (CR-23).
6. **Evaluation sample of C001-NFR-016** (Q-evalsample-01): 20 scenarios, 3 runs, majority.
7. **Feasibility not yet verified: the terminal input-buffer flush on Windows** through a safe API
   (C001-CON-16; ADR candidate 10, `architecture.md:299-300`). If 20-plan finds no vetted safe
   wrapper, the partial-line discard of C001-REQ-1244 (C001-TS-1312) needs another mechanism or
   a waiver.
8. **Eleven technical defaults and four ideation assumptions** for P-01 to accept or change
   (`85-open-items.md`).
   - Defaults: Q-imageinput-01, Q-credempty-01, Q-retryafter-01, Q-closetwice-01,
     Q-allowlarge-01, Q-gitbashpath-01, Q-loopback-01, Q-webmedia-01, Q-baseurl-01,
     Q-baseurl-02 and Q-envname-01.
   - Ideation assumptions: C001-AS-01 to C001-AS-04.

Not residual, because P-01 answered them:
- the WebFetch proxy opt-in with its weaker check (Round 8);
- the CLI environment variable for it, where any non-empty value gives the opt-in (Round 9);
- discarding typed-ahead input at prompts (Round 8);
- the no-terminal trust answer (Round 8);
- piped input kept as Could (Round 8).

## Findings

### CR-1 — REQ-1220 prescribes the rejected trust mechanism of Q-trustcli-01 and contradicts C001-IF-004
- **Severity:** major
- **Refs:** C001-REQ-1220, C001-IF-004, C001-AC-1220.1, C001-REQ-0825
- **Evidence:**
  - "THEN THE CLI app SHALL supply the trust decision "not trusted" for that session without recording it." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:199`
  - "The decision is passed as the trust option of C001-REQ-0829, so the trust handler is not called (C001-REQ-0830)." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:200`
  - "The handler, rather than `trust_decision(false)`, carries the no-terminal decision because a trust option decides before the trust record (C001-REQ-0825): a folder the user trusted earlier stays trusted in unattended runs." — `10-spec/50-interfaces/oxigent-cli.md:90-92`
  - "Trust handler answers DoNotTrust (recorded trust kept in unattended runs; REQ-1220 rationale wording fixed)" — `10-spec/questions-log.md:211`
  - Every scenario of C001-AC-1220.1 starts from "no trust record exists" (for example `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:594`). `10-spec/85-open-items.md` lists no Q-trustcli-01 marker.
- **Why it matters:**
  - An implementer who follows the requirement passes the trust option. Under C001-REQ-0825 that
    option overrides the trust record. A folder the user trusted would then lose its allow rules,
    `env` and `apiKeyHelper` in every script or CI run, which is the opposite of the Q-trustcli-01
    resolution.
  - The condition "for which no trust record exists" requires the CLI app to read the record.
    C001-DEC-004 and C001-NFR-013 exclude that.
  - No scenario tells the two mechanisms apart.
  - Without an assumption marker, this fatigue-guard choice escapes the G2 review of assumptions.
- **Suggested fix:**
  - Restate C001-REQ-1220 as "IF no terminal is attached when the runtime calls the CLI app's trust
    handler, THEN THE CLI app SHALL answer do not trust".
  - Align the rationale with C001-IF-004 and add `[ASSUMPTION: Q-trustcli-01]`.
  - Add a scenario to C001-AC-1220.1: the trust record holds the folder and no terminal is attached;
    the allow rule applies, with no trust question and no withheld-key warning.
- **Status:** resolved (re-review).
  - The statement now reads "IF no terminal is attached when the runtime calls the CLI app's
    trust handler, THEN THE CLI app SHALL answer do not trust." —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:218`.
  - The scenario "Scenario: C001-TS-1319 — A folder trusted earlier keeps its sensitive keys in
    an unattended run" tells the two mechanisms apart —
    `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:691`.
  - No marker is needed: P-01 confirmed the choice, "- **Answer:** Handler answers no
    (Recommended)" — `10-spec/questions-log.md:237`.

### CR-2 — Lines typed ahead and terminal prompts read the same terminal; routing is undefined
- **Severity:** major
- **Refs:** C001-REQ-1209, C001-REQ-1214, C001-AC-1209.1, C001-TS-1294, C001-IF-004
- **Evidence:**
  - "and in which a line entered while a turn runs is sent, in entry order, after that turn has ended." This is followed by the Q-typeahead-01 assumption marker. — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:107`
  - "then reads one line from the terminal: `y` → `PermissionDecision::allow()`; `a` →" — `10-spec/50-interfaces/oxigent-cli.md:76`
  - "Given a line-based conversation with a terminal whose first turn "Q1" runs a Bash call "sleep 2"" and "When the user enters "Q2" and then "Q3" while that Bash call runs" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:313-314`
  - The read-only command set holds no `sleep`: "| `echo`, `printf`, `pwd`, `true`, `false`, `test`, `[`, `which`, `type`, `whoami`, `id`, `uname` | none | — |" — `10-spec/50-interfaces/permission-rules.md:128`
- **Why it matters:**
  - The shared CLI test setup has no allow rule, mode `default` and a terminal attached. Under it,
    "sleep 2" reaches the ask outcome and the approval prompt reads the next terminal line. "Q2"
    therefore becomes the answer (a deny), not a later turn, and C001-TS-1294 cannot pass as written.
  - In the other direction, a line typed just before a prompt appears ("a" or "y") is taken as an
    approval, including allow always.
  - C001-REQ-1209 also bundles two behaviours that can fail independently: starting a conversation,
    and queueing lines typed ahead. Only the second rests on the assumption.
  - The fatigue guard settled type-ahead, but it decides a safety-relevant interaction, so it is
    P-01's call.
- **Suggested fix:**
  - Split C001-REQ-1209 into conversation start and type-ahead.
  - Add a requirement that decides routing while a prompt waits. For example, typed-ahead input is
    discarded when an approval or trust prompt appears, and a prompt answer is never queued as a
    message. Alternatively, drop type-ahead.
  - Put Q-typeahead-02 to P-01.
  - Make C001-TS-1294 consistent: either add the allow rule `Bash(sleep *)` or use a read-only
    command.
- **Status:** resolved (re-review).
  - C001-REQ-1209 now covers only the start of the conversation: "THE CLI app SHALL start a
    line-based conversation in which each line the user enters at the input prompt is sent as
    the next user message of one session." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:110`.
  - Type-ahead and routing are now separate requirements:
    - C001-REQ-1243 (`:150`).
    - C001-REQ-1244: "THE CLI app SHALL discard all terminal input entered before the prompt was
      shown, including typed-ahead lines that wait to be sent." (`:236`).
    - C001-REQ-1245: "THE CLI app SHALL NOT send a line read as the answer to an approval or
      trust prompt as a user message." (`:244`).
  - The routing table is in C001-IF-004 (`10-spec/50-interfaces/oxigent-cli.md:83-100`).
  - P-01 answered: "- **Answer:** Discard at prompts (Recommended)" — `10-spec/questions-log.md:203`.
  - C001-TS-1294 now holds "started with the allowed-tools flag "Bash(sleep *)"" —
    `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:408`.
  - The conflict that remains in the statements is CR-20.

### CR-3 — "Allow always" saves updates the user never sees, and read suggestions widen the working directories for good
- **Severity:** major
- **Refs:** C001-REQ-1214, C001-REQ-1216, C001-REQ-0749, C001-IF-011, C001-IF-004
- **Evidence:**
  - "| Read, Glob, Grep outside the working directories | `AddDirectories { [<parent directory of the target>] }` |" — `10-spec/50-interfaces/permission-rules.md:210`
  - "The CLI app's "allow always" sends these back with destination `Local` (C001-REQ-1216)." — `10-spec/50-interfaces/permission-rules.md:214`
  - "it writes to standard error the tool name, the tool input as indented JSON, and the prompt" and "`Allow? [y] once, [n] deny, [a] always:`" — `10-spec/50-interfaces/oxigent-cli.md:74-75`
  - "the directories of the applied `permissions.additionalDirectories` settings key and the directories added by permission updates." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:341`
  - "a component is one of the directory names `.git`, `.vscode`, `.idea`, `.husky`, `.cargo`," — `10-spec/50-interfaces/permission-rules.md:143`. The protected list has no `.ssh`.
- **Why it matters:**
  - Answering `a` to a Read of `~/.ssh/known_hosts` saves `~/.ssh` as a working directory of the
    project, for every later session. Answering `a` to a Read of `~/notes.txt` saves the whole home
    directory.
  - From then on, inside that directory:
    - reads run without a prompt (C001-REQ-0740);
    - read-only Bash commands with path operands there are approved (C001-REQ-0734);
    - the Bash working directory carries over there (C001-REQ-0510);
    - in `acceptEdits`, writes such as `~/.ssh/authorized_keys` are approved (C001-REQ-0704),
      because `.ssh` is not protected.
  - The prompt shows none of this. The user's consent ("allow and not be asked again",
    C001-US-1204) covers far more than the call on screen.
- **Suggested fix:**
  - Require the approval prompt to show each update that allow always will save, escaped per
    C001-REQ-1242.
  - Make the Read, Glob and Grep suggestion the narrowest rule that approves the call
    (`Read(//<absolute path>)`) instead of `AddDirectories`.
  - Add a scenario to C001-AC-1216.1.
- **Status:** resolved (re-review).
  - C001-REQ-0768: "THE permission engine SHALL limit the suggestion to an allow rule for the
    call's target path, the search path for Glob and Grep, without adding a working directory." —
    `10-spec/20-capabilities/CAP-07-permissions/requirements.md:433`.
  - C001-REQ-1246: "WHEN the CLI app offers allow always in an approval prompt, THE CLI app SHALL
    show in that prompt each permission update that allow always would save, with its kind and
    the rules, permission mode or directories it carries." —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:184`.
  - "**Never suggested:** `AddDirectories`, `RemoveDirectories`, `ReplaceRules`, `RemoveRules`
    and" — `10-spec/50-interfaces/permission-rules.md:222`.
  - Scenarios: C001-TS-1316 (`10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:511`) and
    C001-TS-0794 (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1188`).
  - The ambiguity that remains for directory rules is CR-22.

### CR-4 — Prompt escaping misses untrusted text printed right before the prompts
- **Severity:** major. The brief listed this as a known small item; the warnings path below makes it major.
- **Refs:** C001-REQ-1242, C001-REQ-1232, C001-REQ-0817, C001-AC-1242.1
- **Evidence:**
  - "that occurs in a tool name, a tool input or a folder path shown in an approval or trust prompt as a visible escape sequence instead of the character itself." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:209`
  - "| ERR-DIAG-001 | `settings.invalid_entry`: entry of wrong type or unparseable rule in a file | `<file>: skipped <key>: <reason>` |" — `10-spec/50-interfaces/errors.md:115`
  - "`rule <rule> ignored: it can never match`" — `10-spec/50-interfaces/errors.md:120`
  - "diagnostics at level `Warning` and above: `warning: <message>`;" — `10-spec/50-interfaces/oxigent-cli.md:134`
  - "2 settings layers loaded; 3 trust decided (option, record, handler)" — `10-spec/60-architecture/architecture.md:192`
  - "Given the CLI app's terminal permission handler (C001-IF-004) writing to a captured pseudo-terminal" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:655`
- **Why it matters:**
  - While settings load, the CLI app writes key names and rule texts from an untrusted, cloned
    `.claude/settings.json` raw to standard error as warnings, just before the trust question.
  - Terminal control sequences in those warnings can redraw or fake the trust prompt. That is the
    spoofing the threat model says C001-REQ-1242 prevents (architecture.md §6.1, asset "The user's
    approval decision").
  - The tool-name clause, on the other hand, has no real input in the CLI app. A call to an
    unavailable tool ends before the permission engine (C001-REQ-0316), so only built-in names
    reach the prompt. This is why C001-TS-1302 has to inject a fake request into the handler.
- **Suggested fix:**
  - Widen C001-REQ-1242 to every text the CLI app writes to standard error that comes from files,
    the model or the network: warnings, informational messages and error-result lines.
  - Alternatively, require diagnostics to escape the values they insert.
  - State that the tool-name clause guards future custom tools.
  - Add a C001-AC-1242.1 scenario with a settings key that holds ESC.
- **Status:** resolved (re-review).
  - The statement now covers "a tool name, tool input, folder path or permission update in a
    prompt, the text of a diagnostic, informational message or error, or the result text or
    errors of a turn result" — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:228`.
  - The rationale adds "the tool-name clause guards custom tools of later releases" (`:229`).
  - The escaping table is in C001-IF-004 (`10-spec/50-interfaces/oxigent-cli.md:145-172`).
  - New scenarios, in `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md`:
    - "Scenario: C001-TS-1320 — A settings key name holding ESC is escaped in the
      skipped-entry warning" (`:755`);
    - "Scenario: C001-TS-1321 — An error report on standard error is escaped while the json
      record keeps the raw text" (`:765`).
  - Two older scenarios of C001-AC-1242.1 never reach a prompt (CR-19).

### CR-5 — WebFetch's proxy behaviour is undefined, and address pinning and the NFR-006 method depend on it
- **Severity:** major
- **Refs:** C001-REQ-0612, C001-NFR-006, C001-IF-014, C001-IF-012
- **Evidence:**
  - "The page request connects only to the addresses checked, so a second name lookup cannot bypass the check." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:133`
  - "Proxy variables `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY` are honoured. No other host is" — `10-spec/50-interfaces/messages-api-usage.md:31`. This covers the model layer only; C001-IF-012 §10 says nothing about proxies.
  - "`HTTP_PROXY` and `HTTPS_PROXY` point to a recording proxy that refuses every request" — `10-spec/30-nfr/nfr.md:82`
  - "Every other outbound request goes to the recording proxy of C001-NFR-006, which refuses and records it. Loopback hosts cannot serve pages directly because WebFetch refuses them (C001-REQ-0612); 20-plan fixes the override or proxy seam." — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:19-21`
- **Why it matters:**
  - If WebFetch honours the proxy variables, the proxy resolves the host name. The loopback check
    and address pinning of C001-REQ-0612 then no longer control where the request lands, so DNS
    rebinding works through the proxy.
  - If WebFetch ignores them, users behind a mandatory proxy cannot use WebFetch. The NFR-006
    recording proxy also cannot see a direct WebFetch connection, so its result of 0 requests to
    other hosts proves nothing for web calls.
  - The spec states neither behaviour, and the acceptance file defers the seam to the plan.
- **Suggested fix:**
  - Add a CAP-06 requirement that says whether page requests use the proxy variables and, if they
    do, how C001-REQ-0612 applies. Mirror it in C001-IF-012 §10.
  - Give C001-NFR-006 a method that observes direct connections too, for example a name-resolution
    override with a connect-time hook.
  - Put Q-proxy-01 to P-01.
- **Status:** resolved (re-review).
  - C001-REQ-0628: "WHILE the application has not given the WebFetch proxy opt-in, THE WebFetch
    tool SHALL send each page request over a direct connection to an address checked per
    C001-REQ-0612, without using a proxy that `HTTPS_PROXY` or `HTTP_PROXY` names." —
    `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:202`.
  - C001-REQ-0629 covers the opt-in (`:211`).
  - C001-IF-012 §10 has a proxy section: "- **Proxy use** (C001-REQ-0628, C001-REQ-0629;
    Q-proxy-01, answered by P-01 in Round 8):" — `10-spec/50-interfaces/builtin-tools.md:224`.
  - The NFR-006 method now observes direct connections: "A connection-level test seam of the
    HTTP layer observes direct connections, which a proxy cannot see" — `10-spec/30-nfr/nfr.md:82`.
  - P-01's answers:
    - "- **Answer:** Proxy only by opt-in" — `10-spec/questions-log.md:215`;
    - the CLI opt-in, Round 9 (`:250`).

### CR-6 — Promised oracle confirmations have no @oracle scenario and no DoD coverage
- **Severity:** major
- **Refs:** C001-DOD-013, C001-REQ-0704, C001-REQ-0732, C001-REQ-0909, C001-REQ-1002, C001-REQ-1013, C001-REQ-1014, C001-REQ-1107, C001-REQ-1109
- **Evidence:**
  - "| Documented safe-variable list of C001-IF-011 §4.5 | Confirmed by differential tests (C001-AS-01) |" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:588`
  - "checked against the opt-in oracle (C001-AS-01)." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:56`
  - "| Both loaded, `CLAUDE.md` first | To confirm with a differential test against the oracle (C001-AS-01) |" — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:138`. Line 139 says the same for C001-REQ-1109.
  - "the 200 000-token case is confirmed by a differential test against the oracle (C001-AS-01)" — `10-spec/20-capabilities/CAP-10-context-compaction/requirements.md:181`. Line 186 has "To confirm against the oracle (C001-AS-01)" for C001-REQ-1013 and C001-REQ-1014.
  - "Rust-specific; the default confirmed against the oracle (C001-AS-01)" — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:263`
  - The Covers cell of C001-DOD-013 reads "C001-REQ-0107, C001-REQ-0132, C001-REQ-0207, C001-REQ-0220, C001-REQ-0302, C001-REQ-0303, C001-REQ-0319, C001-REQ-0453" — `10-spec/70-dod.md:60`.
  - The acceptance files of CAP-07 to CAP-12 hold no `@oracle` scenario.
  - `@oracle` scenarios do exist for C001-REQ-0425, C001-REQ-0433, C001-REQ-0504, C001-REQ-0511, C001-REQ-0605, C001-REQ-0618 and C001-REQ-0626, but that Covers cell does not list them.
- **Why it matters:**
  - C001-AS-01 and RK-3 rely on differential checks.
  - The parity notes (DOD-G-07) claim confirmations that no planned test will produce. Drift in
    permission matching, CLAUDE.md order, compaction subtypes and continue behaviour could
    therefore ship unrecorded.
- **Suggested fix:**
  - Add an `@oracle` scenario for each parity row that promises a differential check, or reword
    the row to "not checked in CHG-001".
  - Make the Covers cell of C001-DOD-013 list every requirement that has an `@oracle` scenario.
- **Status:** resolved (re-review).
  - The Covers cell of C001-DOD-013 lists 18 requirements (`10-spec/70-dod.md:62`).
    - 17 of them own an `@oracle` scenario, as `trace.json` maps them.
    - C001-REQ-0302 is exercised by "Scenario: C001-TS-03046 — A 64-character tool name and a
      draft-07 schema are accepted by the real API"
      (`10-spec/20-capabilities/CAP-03-tool-framework-and-custom-tools/acceptance.md:139`),
      which sits under C001-AC-0303.1.
  - New `@oracle` scenarios:
    - "Scenario: C001-TS-0939 — Compare continue with no earlier session with Claude Code" —
      `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:174`;
    - C001-TS-1136 and C001-TS-1137 —
      `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/acceptance.md:203, 274`.
  - The remaining rows say "not checked against the oracle in CHG-001"
    (`10-spec/20-capabilities/CAP-07-permissions/requirements.md:623, 625`;
    `10-spec/20-capabilities/CAP-10-context-compaction/requirements.md:181, 186`).

### CR-7 — Replace and remove permission updates have no defined effect on the layered rule set
- **Severity:** major
- **Refs:** C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0834
- **Evidence:**
  - "THE SDK SHALL accept in an allow result permission updates of the kinds add rules, replace rules, remove rules, set mode, add directories and remove directories, each with exactly one destination among `session`, `project`, `local` and `user`." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:497`
  - "THE permission engine SHALL apply every update to the session before the next permission check starts." — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:505`
  - "WHEN a turn starts, THE runtime SHALL apply the permission rules and additional directories of the loaded settings files as they are on disk at that moment." — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:302`
  - "THE runtime SHALL NOT create, modify or delete files in a project's `.claude` folder" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:174`
- **Why it matters:** No artifact states:
  - which rules a "replace rules" update replaces: the session's, the destination file's, or the
    effective set;
  - whether "remove rules" with destination `session` or `local` can drop a deny rule that comes
    from `.claude/settings.json`, a file the runtime never writes;
  - whether a removal at session level survives the reload at turn start.

  Together these choices decide whether a permission callback can lift a project deny rule.
  Implementers and testers have to guess.
- **Suggested fix:**
  - Add requirements, or a C001-IF-011 section, that give the target set for each update kind and
    destination. For example: updates act only on the session layer or on the destination's own
    file; they never alter rules from `.claude/*`; changes at session level persist across the
    C001-REQ-0834 reload.
  - Add scenarios for each case.
- **Status:** resolved (re-review), as an assumption for G2 (Q-permupdate-01).
  - New requirements in `10-spec/20-capabilities/CAP-07-permissions/requirements.md`:
    - C001-REQ-0769: "THE permission engine SHALL change only the rules or directories of the
      layer that the update's destination names" (`:572`);
    - C001-REQ-0770: "THE permission engine SHALL NOT remove or replace, through a permission
      update, the primary working directory or a rule or directory that comes from the query
      options, the programmatic settings, `.claude/settings.json` or
      `.claude/settings.local.json`." (`:580`);
    - C001-REQ-0771 (`:588`).
  - Interface: "## §10 Permission updates on the layered rule set" —
    `10-spec/50-interfaces/permission-rules.md:235`.
  - Scenarios C001-TS-0795 to C001-TS-0798 —
    `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1469-1542`.

### CR-8 — Resuming a session found under another project leaves the working directory and the recorded prompt undefined
- **Severity:** major
- **Refs:** C001-REQ-0920, C001-REQ-0904, C001-REQ-0916, C001-REQ-1105, C001-REQ-1106
- **Evidence:**
  - "WHEN the runtime resolves the session ID of the resume option, THE runtime SHALL search the session storage of every working directory." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:188`
  - "THE runtime SHALL record in the transcript the primary working directory, the model, the permission mode and the cumulative usage and cost totals of the session." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:48`. The requirement's title is "Record the session metadata needed for resume".
  - "THE runtime SHALL take the tool selection, the additional directories and the permission rules from the resuming query's options and settings, not from the transcript." — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:156`
  - "in every model request of the session including requests after a resume, the system prompt text built at the session's first request or at its latest compaction." — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:61`
  - "THE runtime SHALL end the system prompt with an environment block that states the working directory" — `10-spec/20-capabilities/CAP-11-system-prompt-and-project-context/requirements.md:71`
- **Why it matters:**
  - Take a session recorded under `/a` and resumed from `/b`. Nothing says whether the primary
    working directory is `/a` or `/b`. That directory sets the permission boundary, the Bash start
    directory, the settings and trust files, and the CLAUDE.md walk. Nothing says either under
    which project key the new turns are stored for `continue`.
  - If the working directory is `/b`, the reused system prompt tells the model it works in `/a`
    while tools run in `/b`.
  - If it is `/a`, the query's `cwd` option is silently ignored, and `/a`'s settings and trust apply.
  - The recorded working directory has no consumer in any requirement.
- **Suggested fix:**
  - Add a requirement that decides the working directory of a resumed session. Either the recorded
    directory wins, or the resuming directory wins with a warning and a rebuilt environment block.
  - State which project key receives the appended records.
  - Add scenarios to C001-AC-0920.1.
- **Status:** resolved (re-review), as an assumption for G2 (Q-resumecwd-01).
  - C001-REQ-0929: "THE runtime SHALL use the primary working directory recorded in that
    session's transcript as the primary working directory of the resumed or forked session, in
    place of the resuming query's working directory." —
    `10-spec/20-capabilities/CAP-09-sessions/requirements.md:196`.
  - The warning is C001-REQ-0930 (`:204`), with code ERR-DIAG-015
    (`10-spec/50-interfaces/errors.md:130`).
  - The project key is stated: "the project key that receives new records (C001-IF-010 §4)." —
    `10-spec/50-interfaces/oxigent-api.md:599`.
  - Scenarios C001-TS-0941 to C001-TS-0944.
  - Left over: the missing-directory scenario (CR-23) and a stale open item (CR-13).

### CR-9 — The retry delay's "maximum of 32 s" contradicts jitter of up to 25 %
- **Severity:** major. It was minor in the first review. The re-review raises it because the fix
  produced the opposite contradiction, and a new scenario now fails against the interface formula.
- **Refs:** C001-REQ-0223, C001-AC-0223.1, C001-IF-001
- **Evidence:**
  - "an initial backoff delay of 1 s that doubles with each retry up to a maximum of 32 s" — `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:231`
  - "Backoff of attempt *n* (1-based): `min(max_backoff, initial_backoff × 2^(n−1))` plus up to 25 %" — `10-spec/50-interfaces/oxigent-api.md:280`
  - "delay of at least B ms and at most 1.25 × B ms (up to 25 % jitter, C001-IF-001 §4)." — `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:30`
- **Why it matters:** The requirement caps the delay at 32 s, while the interface and the acceptance
  allow 40 s. A tester who reads only the requirement fails a correct implementation.
- **Suggested fix:** State in C001-REQ-0223 that the maximum applies before a jitter of up to 25 %,
  or cap the delay after jitter in C001-IF-001 §4.
- **Status:** open (re-review). The requirement and the scenario took the first fix; the
  interface and the architecture took the second, so the contradiction now runs the other way.
  - The requirement puts the jitter above the cap:
    - "the maximum backoff delay bounding the computed delay, to which a random jitter of up to
      25 % of that delay is added." —
      `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:231`;
    - "With the defaults a delay therefore lies between 32 s and 40 s once the doubling reaches
      the maximum (critic CR-9)" (`:232`).
  - The new scenario follows the requirement:
    - "Scenario: C001-TS-02083 — Jitter is added after the 32 s maximum bounds the delay" and
      "And over the 50 runs at least one of those delays exceeds 32000 ms" —
      `10-spec/20-capabilities/CAP-02-model-client-and-auth/acceptance.md:749, 753`.
  - The interface keeps the delay within the cap:
    - "Backoff before retry *n* (1-based): `min(max_backoff, initial_backoff × 2^(n−1) × (1 + j))`"
      and "the computed backoff is never above `max_backoff` (default 32 s," —
      `10-spec/50-interfaces/oxigent-api.md:282, 284`.
  - The architecture agrees with the interface: "the backoff jitter kept within `max_backoff`
    (C001-IF-001 §4);" — `10-spec/60-architecture/architecture.md:288`.
  - Consequence: an implementer who follows the signature sheet fails C001-TS-02083.
  - Fix: pick one rule and align all four places. The requirement's rule ("jitter after the cap")
    needs only C001-IF-001 §4 and architecture §6.2 changed.

### CR-10 — The trust handler is called for a sensitive key in a file whose source is not loaded
- **Severity:** minor
- **Refs:** C001-REQ-0830, C001-REQ-0825, C001-IF-001
- **Evidence:**
  - "WHEN `.claude/settings.json` or `.claude/settings.local.json` holds at least one sensitive key, no trust option decides the primary working directory" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:268`
  - "WHEN a query loads the `project` or the `local` source and no trust option is set" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:226`
  - "Undecided --> AskingHandler : sensitive key in either file and handler registered" — `10-spec/40-domain/state-machines.md:194`
- **Why it matters:** An SDK query that selects only `local`, or only `project`, asks the user to
  trust the folder because of keys in a file that will never be applied. The `TrustRequest` then
  lists keys that cannot take effect.
- **Suggested fix:** Make C001-REQ-0830, C001-IF-001 §9 and state-machines.md §4 depend on
  sensitive keys in a loaded file only.
- **Status:** resolved (re-review).
  - C001-REQ-0830 now reads: "WHEN `.claude/settings.json` while the `project` source is
    selected, or `.claude/settings.local.json` while the `local` source is selected, holds at
    least one sensitive key" —
    `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:268`.
  - State-machines §4: "Undecided --> AskingHandler : sensitive key in a loaded project file and
    handler registered" — `10-spec/40-domain/state-machines.md:196`.
  - IF-001 §9: "sensitive keys (C001-REQ-0823) present in the loaded project files" —
    `10-spec/50-interfaces/oxigent-api.md:562`.

### CR-11 — Q-acceptedits-01 narrows C001-DEC-006, but no refinement is recorded
- **Severity:** minor
- **Refs:** C001-REQ-0704, C001-REQ-0603, C001-DEC-006, C001-CON-05
- **Evidence:**
  - "a permission mode the user explicitly selects (for example acceptEdits or bypassPermissions) or an allow rule the user configured counts as approval." — `00-ideation/decisions/DEC-006-web-tools-network-calls.md:32-34`
  - "`acceptEdits` approves only file edits: WebFetch and WebSearch calls still need an allow rule or reach the ask outcome (C001-REQ-0603)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:52`
  - "or through a permission mode the user explicitly selected (v3, Q-webperm-01)" — `.sdd/_constitution/constitution.md:78`
- **Why it matters:**
  - The interpretation itself is sound, for three reasons:
    - Constitution v3 defines when an approved call counts as user-initiated. It does not oblige a
      mode to approve web calls.
    - Claude Code's `acceptEdits` approves edits only, so the narrowing keeps C001-DEC-008 parity.
    - P-01 answered Q-acceptedits-01 directly in Round 4, not through the fatigue guard. The
      narrowing is therefore P-01's decision, not the conductor's reading.
  - The record is the problem. The approved decision still reads as if `acceptEdits` approves web
    calls, and C001-CON-05 does not mention the narrowing. A reader of the decision records gets
    the opposite rule.
- **Suggested fix:**
  - Add to C001-CON-05: "narrowed by Q-acceptedits-01: a mode counts only for the calls it
    approves; acceptEdits approves file edits only".
  - Carry a refinement note to C001-DEC-006 at the next ideation revision.
- **Status:** resolved (re-review).
  - C001-CON-05 now reads: "Narrowed by Q-acceptedits-01 (questions-log Round 4): a mode counts
    only for the calls it approves; `acceptEdits` approves file edits only" —
    `10-spec/10-context/scope.md:55`.
  - The C001-DEC-006 note waits for the next ideation revision, as the suggested fix allowed.

### CR-12 — WebFetch to private-network and link-local hosts is accepted as a residual risk without a P-01 decision
- **Severity:** minor
- **Refs:** C001-REQ-0612, C001-COMP-013
- **Evidence:**
  - "private-network (RFC 1918) addresses are not refused in CHG-001" — `10-spec/60-architecture/architecture.md:249`
  - "CHG-001 also refuses loopback and unspecified addresses in every spelling and host names that resolve to them, closing the same local-access path." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:134`
  - "Also refuse 0.0.0.0 / :: and names resolving to them in WebFetch | Refuse them too | Loopback only" — `10-spec/questions-log.md:204`
- **Why it matters:**
  - The fatigue guard settled only the extension to `0.0.0.0` and `::`.
  - The broader security posture is a risk acceptance that the architect recorded as a fact, and
    it is P-01's to make. It concerns these addresses, all reachable after a bare `WebFetch` allow
    rule or in `bypassPermissions`:
    - link-local 169.254.0.0/16, which includes cloud metadata credential endpoints;
    - fe80::/10 and fc00::/7;
    - RFC 1918 hosts.
  - Review of the other fatigue-guard resolutions:
    - Q-trustcli-01 and Q-typeahead-01 also need P-01 (CR-1, CR-2).
    - Q-updatedinput-01 is acceptable because the callback is trusted application code.
    - The remaining ten are technical defaults: Q-imageinput-01, Q-credempty-01, Q-retryafter-01,
      Q-closetwice-01, Q-allowlarge-01, Q-gitbashpath-01, Q-webmedia-01, Q-baseurl-01,
      Q-baseurl-02 and Q-envname-01.
- **Suggested fix:** Put Q-webfetch-01 to P-01, and record the answer in C001-REQ-0612 and in
  architecture.md §6.1.
- **Status:** partly resolved (re-review).
  - Link-local addresses are now refused: "a link-local address (169.254.0.0/16 in any of these
    IPv4 notations, fe80::/10, or an IPv4-mapped IPv6 form of 169.254.0.0/16)" —
    `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:136`.
  - New scenario: "Scenario Outline: C001-TS-0668 — Refuse the link-local address <url>" —
    `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:394`.
  - The rest of the posture (RFC 1918 and fc00::/7 reachable after approval) was set by the
    fatigue guard, not by P-01 (`10-spec/questions-log.md:278`). It is now visible to P-01 as an
    assumption marker, which answers the concern that it escaped review.
  - The gap that remains, and the question to P-01, are CR-21.

### CR-13 — The index, the open-items list and several requirement entries are out of date
- **Severity:** minor
- **Refs:** C001-REQ-0153, C001-REQ-0612, C001-REQ-0767, C001-REQ-0928, C001-REQ-1242
- **Evidence:**
  - "| C001-REQ-0101 to C001-REQ-0152 (52) | pending | pending |" — `10-spec/00-index.md:36`
  - "| REQ | 412 |" — `10-spec/00-index.md:59`
  - "| AC, TS | 0 (later steps) |" — `10-spec/00-index.md:61`
  - "Total: 17" — `10-spec/85-open-items.md:12`. `sdd trace 001` reports 425 REQ and "open items: 21".
  - "- **Acceptance:** pending (test designer; derived ID `C001-AC-0767.1`)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:451`, while "#### C001-AC-0767.1" is defined at `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1183`. C001-REQ-0236, 0237, 0238, 0526, 0928, 1241 and 1242 have the same stale "pending".
  - "C001-IF-001 §13 and [errors.md](../../50-interfaces/errors.md) §1 have no invalid-input error yet" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/requirements.md:455`, although ERR-INP-001 exists (`10-spec/50-interfaces/errors.md:37`).
  - "C001-IF-012 §10 lists the literal-address checks only" — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:135`, although the resolved-address check is there (`10-spec/50-interfaces/builtin-tools.md:209-211`).
  - "(C001-REQ-0764 open item)" — `10-spec/50-interfaces/storage-layout.md:86`
- **Why it matters:**
  - P-01 navigates G2 from the index. Its ranges and counts are wrong, and its reading order and
    file table leave out 40-domain, 50-interfaces, 60-architecture, 70-dod and 85-open-items.
  - P-01 reviews assumptions from 85-open-items, which misses four markers.
  - The stale "pending" entries and resolved open items suggest unfinished work that is in fact done.
- **Suggested fix:**
  - Update the index: ranges, 425 requirements, AC and TS counts, and the missing folders.
  - Replace each "pending" with its AC ID, and delete the resolved open items.
  - Regenerate the generated files with `sdd trace 001 --write`.
- **Status:** partly resolved (re-review).
  - Fixed:
    - the index reading order and file table (`10-spec/00-index.md:10-50`);
    - the TS blocks;
    - the "pending" of C001-REQ-0767 ("C001-AC-0767.1",
      `10-spec/20-capabilities/CAP-07-permissions/requirements.md:462`);
    - the open items of C001-REQ-0153, C001-REQ-0612 and storage-layout.md;
    - 85-open-items.md, which is current (26 markers in 10-spec).
  - The new content brings new stale entries:
    - "C001-REQ-1201 to C001-REQ-1246 (46) | 42; 4 pending | 108 |" — `10-spec/00-index.md:69`.
      C001-REQ-1247 exists, and C001-AC-1243.1 to C001-AC-1247.1 are defined. CAP-06
      ("27; 2 pending", `:63`), CAP-07 ("67; 4 pending", `:64`) and CAP-09 ("28; 2 pending",
      `:66`) are stale the same way.
    - "| REQ | 437 |" (`:105`) and "| AC | 425; 12 pending |" (`:107`), while `sdd trace 001`
      reports 438 REQ and 438 AC.
    - "counts the requirements added in step 7 of the spec phase, whose criteria the test
      designer writes next." (`:71-72`) no longer applies.
  - Twelve requirement entries cite their AC in backticks, which lint treats as examples and does
    not check. One is "- **Acceptance:** `C001-AC-1243.1`" —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:154`. The others:
    - CAP-06 `:207` and `:215`;
    - CAP-07 `:438`, `:576`, `:584` and `:592`;
    - CAP-09 `:200` and `:208`;
    - CAP-12 `:188`, `:240` and `:248`.
  - "- **Open items:** errors.md §5 has no warning code for this case yet." —
    `10-spec/20-capabilities/CAP-09-sessions/requirements.md:209`, although ERR-DIAG-015 exists
    (`10-spec/50-interfaces/errors.md:130`).
  - Fix: update the index counts and ranges, drop "pending", remove the backticks, and delete the
    open item of C001-REQ-0930.

### CR-14 — TS numbering mixes 4-digit and 5-digit forms
- **Severity:** minor
- **Refs:** C001-TS-01015, C001-TS-04501, C001-TS-0459, C001-TS-1301
- **Evidence:**
  - "Scenario: C001-TS-01015 — max_tokens outcome matches the reference" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:196`
  - "Scenario: C001-TS-04501 — The estimate counts UTF-8 bytes, not characters" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:150`
  - "Scenario: C001-TS-0459 — Compare the empty old_string handling with Claude Code" — `10-spec/20-capabilities/CAP-04-file-and-search-tools/acceptance.md:677`
  - "Scenario Outline: C001-TS-1301 — Approval prompt for a tool input holding <char>" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:632`
- **Why it matters:**
  - Each capability numbers its scenarios differently:
    - CAP-01 to CAP-03 use 5-digit blocks (TS-010nn);
    - CAP-04 mixes 4-digit IDs with 045nn;
    - CAP-05 to CAP-12 use 4-digit blocks.
  - CAP-12 overflows into 13nn, and CAP-10's TS-10nn sits next to CAP-01's TS-010nn.
  - Plan tasks and test names will assign scenarios to the wrong capability, and the block of a
    future thirteenth capability will collide with CAP-12's overflow.
- **Suggested fix:**
  - IDs are never renumbered, so document in the index which TS prefixes belong to each capability.
  - Allocate further TS IDs only inside those documented blocks.
- **Status:** partly resolved (re-review).
  - The blocks are documented: "IDs are never renumbered, so the existing forms stay. Each
    capability allocates further TS IDs only inside its own block, after its highest ID." —
    `10-spec/00-index.md:75-76`.
  - Problem left: CAP-07's block is "`C001-TS-0701` to `C001-TS-0799`" (`:86`), and its highest
    ID is now "Scenario Outline: C001-TS-0798" —
    `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1529`.
    - One ID is left and no overflow block is defined.
    - The next CAP-07 scenarios have no legal ID. They are likely soon, if P-01 changes
      Q-permupdate-01 or Q-updatedinput-01 at G2.
  - Fix: document an overflow block for CAP-07 (for example `C001-TS-07001` to
    `C001-TS-07999`), as for CAP-04.

### CR-15 — The decision order omits the spill-file approval
- **Severity:** minor
- **Refs:** C001-REQ-0715, C001-REQ-0324
- **Evidence:**
  - "THE permission engine SHALL decide the call at the first of these steps that applies: (1) a matching deny rule denies it; (2) a matching ask rule sends it to the ask outcome;" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:145`
  - "WHEN the model calls Read on a spill file of the current session, THE SDK SHALL allow the call unless a deny rule matches it." — `10-spec/20-capabilities/CAP-03-tool-framework-and-custom-tools/requirements.md:211`
  - "DenyRules --> Approved : read of own spill file" — `10-spec/40-domain/state-machines.md:127`
- **Why it matters:** Under C001-REQ-0715, an ask rule such as `Read` sends a spill-file read to the
  ask outcome. Under C001-REQ-0324 and state-machines.md §3, the same read is approved before ask
  rules are checked. Two requirements give different outcomes for one call.
- **Suggested fix:** Add the spill-file approval as an explicit step between steps (1) and (2) of
  C001-REQ-0715, or make C001-REQ-0324 subject to ask rules, and align state-machines.md §3.
- **Status:** resolved (re-review).
  - C001-REQ-0715 now has the step "(1a) a Read call on a spill file of the current session is
    approved (C001-REQ-0324)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`.
  - State-machines §3 matches (`10-spec/40-domain/state-machines.md:156`).
  - New scenario: C001-TS-0792 (`10-spec/20-capabilities/CAP-07-permissions/acceptance.md:388`).

### CR-16 — Scope: one undecided story and a few deferrable Could items
- **Severity:** minor
- **Refs:** C001-US-1209, C001-REQ-1236, C001-REQ-0619, C001-REQ-0834
- **Evidence:**
  - "C001-DEC-010 does not name piped input; P-01 keeps or drops C001-US-1209 at gate G2." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:354`
  - "| REQ | 412 |" — `10-spec/00-index.md:59`. `sdd trace 001` counts 425.
- **Why it matters:**
  - Checked against C001-DEC-005, the slice holds. Every capability maps to an in-slice RC or
    F item.
  - The Rust-specific additions are hardening that the constitution and threat model call for,
    not creep: C001-REQ-0612 beyond parity, C001-REQ-0738, C001-REQ-0764, C001-REQ-0828,
    C001-REQ-0907 and C001-REQ-1242.
  - Two points remain, given the size (425 requirements, RK-2):
    - C001-US-1209 is a scope decision parked in a rationale with no question ID, so nobody can
      log it or track it to an answer.
    - Some Could items carry their own test seams: C001-REQ-0619 (15-minute cache, with a test
      clock), C001-REQ-0834 and C001-REQ-0835 (settings reload), C001-REQ-0517, and C001-REQ-1016
      to C001-REQ-1018. Deferring them loses none of the stories' Must outcomes.
- **Suggested fix:**
  - Put Q-pipedinput-01 to P-01.
  - Mark the Could set as candidates for a late milestone in 20-plan, or move them to later if
    P-01 wants a smaller CHG-001.
- **Status:** resolved (re-review).
  - P-01 answered: "- **Answer:** Keep as Could (Recommended)" — `10-spec/questions-log.md:227`.
  - The rationale records it: "P-01 kept C001-US-1209 in CHG-001 with priority Could
    (Q-pipedinput-01, questions-log Round 8, "Keep as Could")" —
    `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:397`.
  - The Could set as late-milestone candidates is an input for 20-plan; no spec change is needed.

### CR-17 — The NFR-016 threshold has no sample size
- **Severity:** minor
- **Refs:** C001-NFR-016, C001-DOD-031
- **Evidence:**
  - "**Threshold:** ≥ 80 % of the scenarios that the oracle completes, per evaluation run." — `10-spec/30-nfr/nfr.md:191`
  - "the scenario set is defined in the test plan (20-plan)." — `10-spec/30-nfr/nfr.md:192`
- **Why it matters:** With a few scenarios and one non-deterministic run on each side, a single
  flaky scenario moves the ratio by 10 to 20 points. Pass or fail at the implementation gate would
  be noise.
- **Suggested fix:** Set a minimum number of scenarios and of runs per scenario in the method (for
  example at least 20 scenarios, 3 runs each, the majority counting). Alternatively, state that
  20-plan must fix both before gate G3.
- **Status:** resolved (re-review), as an assumption for G2 (Q-evalsample-01).
  - "Sample: at least 20 scenarios, each run 3 times on each side; a scenario counts as completed
    on a side when at least 2 of its 3 runs complete" — `10-spec/30-nfr/nfr.md:192`.
  - C001-DOD-031 matches (`10-spec/70-dod.md:80`).

### CR-18 — `env` has two meanings for runtime authentication
- **Severity:** minor
- **Refs:** C001-REQ-0515, C001-REQ-0815
- **Evidence:**
  - "`env` does not change the runtime's own authentication or model settings (C001-DEC-005: tool subprocesses only)." — `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:147`
  - "THE runtime SHALL add its variables to the environment that tool subprocesses receive and that the runtime's environment-derived configuration reads" — `10-spec/20-capabilities/CAP-08-settings-and-workspace-trust/requirements.md:142`
  - "The overlay applies to the Bash tool and the key helper" — `10-spec/50-interfaces/oxigent-api.md:577`
- **Why it matters:** The `env` settings key does change authentication and the base URL
  (C001-REQ-0815, C001-IF-001 §5). The `env` option reaches the key helper, whose output is the
  credential. The parity note states the opposite, which invites an implementation that drops one
  of these paths.
- **Suggested fix:**
  - Reword the C001-REQ-0515 parity note: the `env` option does not change authentication; the
    `env` settings key also feeds environment-derived configuration (C001-REQ-0815).
  - State in C001-REQ-0207 whether the `env` option reaches the key helper.
- **Status:** resolved (re-review).
  - The parity note now reads: "although the key helper, which runs with this environment,
    receives it (C001-REQ-0207). The `env` settings key also feeds the runtime's
    environment-derived configuration, credentials and base URL included (C001-REQ-0815)." —
    `10-spec/20-capabilities/CAP-05-bash-tool/requirements.md:147`.
  - C001-REQ-0207 states the helper's environment: "with the environment that the Bash tool gives
    its commands (C001-REQ-0515)" —
    `10-spec/20-capabilities/CAP-02-model-client-and-auth/requirements.md:90`.
  - A consumer table is in IF-001 §11 (`10-spec/50-interfaces/oxigent-api.md:625-628`).

### CR-19 — TS-1301 and TS-1304 never reach the approval prompt, because their commands are read-only
- **Severity:** major
- **Refs:** C001-AC-1242.1, C001-TS-1301, C001-TS-1304, C001-REQ-1242, C001-REQ-0733
- **Evidence:**
  - "Given the permission mode is "default" and no rule allows Bash", "And the mock answers with a Bash call whose command is "echo safe" followed by <char> and "rm -rf ~"" and "Then the approval prompt on standard error shows a visible escape sequence in place of <char>" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:709-712`
  - "And the mock answers with a Bash call "echo Grüße" followed by U+00A0 (no-break space) and "→ done"" and "Then the approval prompt shows "echo Grüße", U+00A0 and "→ done" as the characters themselves" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:749-751`
  - "| `echo`, `printf`, `pwd`, `true`, `false`, `test`, `[`, `which`, `type`, `whoami`, `id`, `uname` | none | — |" — `10-spec/50-interfaces/permission-rules.md:130`
  - "(5) a built-in approval approves it (C001-REQ-0733, C001-REQ-0740)" — `10-spec/20-capabilities/CAP-07-permissions/requirements.md:147`
  - "| ls -la                        | none              | the call runs silently |" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:740`
  - Outside the reviewed set, C001-TS-1237 has the same defect: "Given the mock answers with a Bash call "echo one", then a Bash call "echo one"" and "And the second Bash call shows a new prompt" — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:480, 483`.
- **Why it matters:**
  - The character in the scenario stays inside an `echo` argument, and "rm -rf ~" is only more
    echo arguments. `echo` takes no path operand, so the subcommand is read-only.
  - In mode `default` the call is therefore approved at step 5, and no approval prompt appears.
    The NUL row may be an exception, if the Bash parser rejects NUL.
  - These scenarios fail against a correct implementation. This is the defect that CR-2 found in
    C001-TS-1294.
  - Coverage they were meant to give:
    - C001-TS-1301 is the only scenario that checks C1 controls and bidirectional characters in
      model-steered tool input in the approval prompt. This is the main vector of the threat-model
      row "The user's approval decision".
    - C001-TS-1304 is the only check against over-escaping.
- **Suggested fix:**
  - Give the scenarios a command that needs approval. For example, put the character inside a
    `touch` or `rm` operand ("touch safe<char>x"), or add the ask rule `Bash` to the Given.
  - Apply the same fix to C001-TS-1237.
- **Status:** open

### CR-20 — The statement of C001-REQ-1243 promises to send lines that C001-REQ-1244 discards
- **Severity:** minor
- **Refs:** C001-REQ-1243, C001-REQ-1244, C001-AC-1243.1
- **Evidence:**
  - "WHILE a turn of a line-based conversation runs and no approval or trust prompt is shown, WHEN the user enters a line, THE CLI app SHALL send that line, in entry order, as the user message of a later turn after the running turn has ended." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:150`
  - "WHEN the CLI app shows an approval or trust prompt, THE CLI app SHALL discard all terminal input entered before the prompt was shown, including typed-ahead lines that wait to be sent." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:236`
  - "When an approval or trust prompt appears, the typed-ahead lines not yet sent are discarded (C001-REQ-1244)." — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:151` (rationale only)
  - "The allow rule keeps the Bash call from reaching an approval prompt, which would discard the lines (C001-REQ-1244, TS-1311)." — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:414-415`
- **Why it matters:**
  - Take a line entered while no prompt is shown. It meets the trigger of C001-REQ-1243, so that
    statement requires it to be sent.
  - If a prompt then appears in the same turn, C001-REQ-1244 requires the same line to be
    discarded.
  - Only a rationale and an acceptance note settle which rule wins. A tester who works from the
    statements gets two outcomes for C001-TS-1311.
- **Suggested fix:** End the statement of C001-REQ-1243 with "unless an approval or trust prompt is
  shown before the running turn has ended (C001-REQ-1244)".
- **Status:** open

### CR-21 — Cloud metadata endpoints outside the link-local ranges stay reachable, while the spec says metadata endpoints are refused
- **Severity:** major
- **Refs:** C001-REQ-0612, C001-TS-0669, C001-IF-012, C001-COMP-013
- **Evidence:**
  - "Link-local addresses include cloud metadata endpoints that hand out credentials (169.254.169.254); they are refused after a bare `WebFetch` allow rule and in `bypassPermissions` too. Private-network (RFC 1918) and unique-local (fc00::/7) hosts stay reachable after approval (Q-webfetch-01: intranet hosts reachable after approval)." — `10-spec/20-capabilities/CAP-06-web-tools/requirements.md:137`
  - "| link-local, including cloud metadata endpoints such as 169.254.169.254 | 169.254.0.0/16 | fe80::/10 | Q-webfetch-01 |" and "Private-network ranges (RFC 1918, fc00::/7) are not refused: intranet hosts stay reachable after" — `10-spec/50-interfaces/builtin-tools.md:208, 210`
  - "Scenario Outline: C001-TS-0669 — Private-network, unique-local and neighbouring addresses stay reachable after approval: <host>" with the row "| [fd00::5]             | fd00::5       |" — `10-spec/20-capabilities/CAP-06-web-tools/acceptance.md:419, 430`
  - "reaches local services or cloud metadata credentials through WebFetch" (threat) and "Private-network hosts (RFC 1918, fc00::/7) are reachable after approval by decision (Q-webfetch-01)." (residual risk) — `10-spec/60-architecture/architecture.md:249`
  - "Also refuse link-local addresses (169.254.0.0/16, fe80::/10, incl. cloud metadata) in every spelling and after resolution; intranet hosts reachable after approval" — `10-spec/questions-log.md:278`. This is a fatigue-guard row, not a P-01 answer.
- **Why it matters:**
  - **AWS.** `fd00:ec2::254` starts with 0xfd, so it lies in fc00::/7 (fc00:: to fdff:…) and not
    in fe80::/10. AWS documents it as the IPv6 address of its instance metadata service on Nitro
    instances where the IPv6 endpoint is enabled. The spec writer's note is therefore correct.
    Under the rule of C001-TS-0669, a WebFetch of
    `http://[fd00:ec2::254]/latest/meta-data/iam/security-credentials/` is sent after a bare
    `WebFetch` rule or in `bypassPermissions`.
  - **Alibaba Cloud.** `100.100.100.200`, its instance metadata address, lies in 100.64.0.0/10
    (RFC 6598 shared address space). That range is neither RFC 1918 nor link-local. The spec names
    neither the address nor the range, so it is not even recorded as a residual risk.
  - **Who is exposed.** Exposure needs an instance that answers a GET without headers: AWS with
    IMDSv1 enabled, Alibaba in normal mode. WebFetch sends only GET, so token-protected IMDSv2
    and the header-gated GCP and Azure endpoints stay out of reach.
  - **Wrong claim.** The rationale of C001-REQ-0612, C001-IF-012 §10 and the mitigation column of
    the threat model read as if the credential path were closed. It is closed only for IPv4
    169.254.169.254.
  - **Whose decision.** The risk acceptance is P-01's. The fatigue guard set it.
  - **Verification.** The provider addresses come from provider documentation known to the critic
    and were not checked online in this review. The range arithmetic was checked.
- **Suggested fix:** Put Q-webfetch-02 to P-01. Then do one of the following:
  - refuse the two documented addresses (`fd00:ec2::254` and `100.100.100.200`) as single
    addresses, in every spelling and after resolution, with a C001-TS-0668 row for each; or
  - keep the list, and reword the rationale of C001-REQ-0612, IF-012 §10 and architecture §6.1 so
    that they name both endpoints as reachable after approval.

  The question is flagged blocking for G2 approval, because P-01 has not decided it. Either answer
  needs only a small edit, which is why the severity is major rather than blocker.
- **Status:** open

### CR-22 — Whether a Read rule naming a directory matches the files below it is undefined, and the Glob and Grep suggestions now name directories
- **Severity:** minor
- **Refs:** C001-REQ-0768, C001-REQ-0737, C001-REQ-1246, C001-IF-011
- **Evidence:**
  - "| Read, Edit | gitignore-style path pattern: `//p` absolute; `/p` relative to the primary working directory; `~/p` relative to the home directory; any other pattern relative to the primary working directory with gitignore semantics (a pattern without `/` matches a name at any depth) | the two normalised forms of the target path (§8)" — `10-spec/50-interfaces/permission-rules.md:48`
  - "| Glob, Grep outside the working directories | `AddRules { Allow, [Read(//<absolute search path>)] }` (Read rules match the search path, §3, C001-REQ-0746) |" — `10-spec/50-interfaces/permission-rules.md:215`
  - "The pattern characters `*`, `?`, `[`, `]` and `\` in the path are escaped with `\`, so the rule names that path only." — `10-spec/50-interfaces/permission-rules.md:219-221`
  - "on "/home/u"                   | Read(//home/u)" (row of a Grep call) — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:1184`
  - "on "<home>/src"                | add allow rule Read(//<home>/src)" (row of a Grep call) — `10-spec/20-capabilities/CAP-12-cli-app/acceptance.md:536`
  - Directory contents are elsewhere written with `/**`: "| Read(~/.ssh/**)     | /home/u/.ssh/id_ed25519     | the call is denied     |" — `10-spec/20-capabilities/CAP-07-permissions/acceptance.md:827`
- **Why it matters:**
  - The two readings differ. In gitignore semantics, a pattern that matches a directory also
    covers what lies under it. A plain path matcher does not.
  - If `Read(//home/u)` matches `/home/u/.ssh/id_ed25519`:
    - answering allow always to a Grep of the home directory saves read access to every file in
      it, for every later session;
    - the prompt shows this as the single line "add allow rule Read(//home/u)" (C001-REQ-1246),
      which does not tell the user that much.
  - If it does not, the same question decides whether a deny rule `Read(//home/u/.ssh)` protects
    the keys inside that directory.
  - No scenario fixes either reading. C001-TS-0794 tests a sibling file only.
- **Suggested fix:**
  - State in IF-011 §3, with a row in C001-AC-0737.1, whether a pattern that names a directory
    matches the paths below it.
  - If it does, make the prompt line say so, for example "add allow rule Read(//home/u) (this
    directory and everything in it)".
- **Status:** open

### CR-23 — No scenario covers resuming a session whose recorded directory no longer exists
- **Severity:** minor
- **Refs:** C001-REQ-0929, C001-AC-0929.1, C001-IF-001
- **Evidence:**
  - "A recorded directory that no longer exists, or is not a directory, fails the start before any model request (§3, ERR-CFG-004)." — `10-spec/50-interfaces/oxigent-api.md:608-609`
  - "alt /a no longer exists or is not a directory" — `10-spec/60-architecture/sequences/resume.md:42`
  - "| C001-REQ-0929 | TS-0941 | TS-0941 | n/a | n/a | TS-0942, TS-0943 | n/a | TS-0942 |" — `10-spec/20-capabilities/CAP-09-sessions/acceptance.md:582`. The error column says n/a with no reason.
  - "No automatic deletion; IDs always generated" — `10-spec/20-capabilities/CAP-09-sessions/requirements.md:278`
- **Why it matters:**
  - Sessions are never deleted automatically. Resuming a session whose project was moved or
    deleted is therefore a realistic case.
  - Under Q-resumecwd-01 that resume fails. The rejected option, where the resuming directory
    wins, would have run it.
  - The interface defines the failure, but no requirement states it, no scenario checks it, and
    the coverage cell gives no reason for its n/a.
- **Suggested fix:**
  - Add a scenario to C001-AC-0929.1 for a recorded directory that was removed: ERR-CFG-004 with
    option `resume`, no model request, and the transcript unchanged.
  - Add a CLI scenario with exit code 3.
  - Replace the n/a in the coverage table.
- **Status:** open

## Rubric (re-review set)
The first review applied the rubric to all IDs (8 major, 10 minor findings). Its results for IDs
outside the reviewed set still stand. The rows below apply to the reviewed set only.

| Rubric | Item | Result |
|---|---|---|
| stories | S1 Persona is a defined P-ID | n/a: no story changed in the revision |
| stories | S2 Value / outcome stated | n/a: no story changed in the revision |
| stories | S3 INVEST | n/a: no story changed in the revision |
| stories | S4 Every story has ≥ 1 requirement | pass |
| stories | S5 Out of scope stated where a neighbour exists | n/a: no story changed in the revision |
| stories | S6 Traces to the ideation | n/a: no story changed in the revision |
| requirements | R1 Singular outcome | pass |
| requirements | R2 Testable | pass |
| requirements | R3 Unambiguous | CR-22 |
| requirements | R4 Correct EARS pattern | pass |
| requirements | R5 Implementation-free | pass |
| requirements | R6 Complete | pass |
| requirements | R7 Consistent | CR-9, CR-20, CR-21 |
| requirements | R8 Feasible | pass |
| requirements | R9 Necessary | pass |
| requirements | R10 Measurable values carry units and limits | pass |
| requirements | R11 Delta and evidence | n/a: greenfield change |
| requirements | R12 Priority set and consistent with the story | pass |
| NFRs | N1 ISO 25010 category | pass |
| NFRs | N2 Metric with unit | pass |
| NFRs | N3 Threshold set | pass |
| NFRs | N4 Feasible method and environment | pass |
| NFRs | N5 Covered by a DoD item | pass |
| acceptance | A1 Every requirement has ≥ 1 AC, every AC ≥ 1 scenario | pass |
| acceptance | A2 Scenarios observable and concrete | CR-19 |
| acceptance | A3 One behaviour per scenario | pass |
| acceptance | A4 Error and abuse cases present | CR-23 |
| acceptance | A5 `n/a` cells justified | CR-23 |
| domain, interfaces, architecture | D1 Entities with attributes, relationships, owner, invariants | pass |
| domain, interfaces, architecture | D2 Lifecycles with diagram and transition table | pass |
| domain, interfaces, architecture | D3 Interfaces parse and name their errors | pass |
| domain, interfaces, architecture | D4 Components with ID, responsibilities, requirements served | pass |
| domain, interfaces, architecture | D5 Decisions with alternatives recorded | pass |
| DoD and index | O1 Every REQ and NFR covered | pass |
| DoD and index | O2 Evidence types fit the statements | pass |
| DoD and index | O3 Global items referenced | pass |
| DoD and index | X1 Index is navigation only | CR-13, CR-14 |

Notes on the rows marked pass, kept short:
- **S4:** TR-01 is at 100 %, and every new requirement cites an existing story.
- **R1:**
  - C001-REQ-1209 is split.
  - C001-REQ-0769 keeps five update kinds under one SHALL, because they share one outcome (the
    target layer).
  - C001-REQ-1243 to 1247 each carry one outcome.
- **R8:** the Windows input-buffer flush is not yet verified (residual risk 7), but it is not
  known to be infeasible.
- **R12:** priorities follow the requirements each one depends on:
  - C001-REQ-0771 is Could, like C001-REQ-0834;
  - C001-REQ-0929 and C001-REQ-0930 are Should, like C001-REQ-0920;
  - C001-REQ-1247 is Should, like C001-REQ-0629.
- **N4:** the connection-level seam of C001-NFR-006 observes direct connections, and
  C001-DOD-020 names the sessions without and with the proxy opt-in.
- **D2:** state-machines §3 to §5 carry the new transitions. The CLI app's terminal-input routing
  (three states) has a state table in C001-IF-004 and no diagram. This is accepted for three
  states with one-step transitions.
- **D3:** the new codes ERR-CLI-009 and ERR-DIAG-015 exist, and ERR-TOOL-020 and ERR-TOOL-023 are
  updated for the proxy and the link-local refusal.
- **O1:** C001-DOD-006, 007, 009 and 012 extend their ranges to 0629, 0771, 0930 and 1247. TR-05
  is at 100 %.

Spec dimensions of the findings still open:

| Dimension | Findings |
|---|---|
| Completeness | CR-23 |
| Consistency | CR-9, CR-20, CR-21 |
| Testability | CR-19 |
| Traceability | CR-13, CR-14 |
| Ambiguity | CR-22 |
| Security (highest-risk areas) | CR-12, CR-21, CR-22 |

## First review (all IDs) — limitations and brief checks
Kept for the record. Line numbers refer to the files as they were at the first review.

**Limitations of the first review:**
- `sdd lint 001 --phase 10-spec --json`: 0 errors, 0 warnings, 0 info. `sdd trace 001`: TR-01 to
  TR-05 at 100 % (73 US, 425 REQ, 425 AC with scenarios, 16 NFR); 21 open items.
- The Rust signature sheets (C001-IF-001, C001-IF-002) were read, not compiled or parsed with
  `syn`. The JSON Schemas were read, not validated by a tool. The Mermaid diagrams were not rendered.
- Depth, chosen by risk as the brief asked:
  - Read in full with their interfaces: the requirements of CAP-06 (web tools), CAP-07
    (permissions), CAP-08 (settings and trust), CAP-09 (sessions) and CAP-12 (CLI app), plus
    C001-IF-001 §1–§15, C001-IF-004, C001-IF-010, C001-IF-011, C001-IF-012 §10, C001-IF-014 §1–§3
    and errors.md.
  - Acceptance sampled for the same capabilities, sought out where findings needed evidence.
  - Read in full: the CAP-01, CAP-02, CAP-03, CAP-05, CAP-10 and CAP-11 requirements; for CAP-04,
    the requirement statements only.
  - Stories: CAP-06 to CAP-09 and CAP-12 read; the others checked through the index and the trace.
  - Also read: NFRs, DoD, architecture, constraints, state machines, the domain-model invariants,
    the glossary terms that were used, and the resume sequence.
- The research notes C001-R-001 to C001-R-003 were not re-read. Parity claims against F-nn and
  RC-nn were checked for internal consistency only.
- The ideation-readiness and plan rubrics do not apply to this phase and are left out of the table.

**Summary of the first review:** 0 blocker, 8 major, 10 minor.

**Brief-specific checks of the first review:**
- **Q-acceptedits-01 against C001-DEC-006 and constitution v3:** the narrowing is consistent with
  both, and P-01 answered it directly (Round 4). Only the record is missing (CR-11).
- **Fatigue-guard resolutions:**
  - Three of the 14 are decisions P-01 should make: Q-trustcli-01 (CR-1, which also has no
    marker), Q-typeahead-01 (CR-2) and the residual-risk scope of Q-loopback-01 (CR-12).
  - Q-updatedinput-01 is acceptable because the callback is application code.
  - The other ten are technical defaults that P-01 can accept at G2.
- **Known items, all still present:**
  - REQ-0223 against jitter: CR-9.
  - REQ-0830: CR-10.
  - REQ-1220: CR-1.
  - REQ-1242: CR-4, raised to major.
  - TS numbering: CR-14.
- **Scope against C001-DEC-005:** the slice is respected. One scope decision is parked in a rationale
  without a question ID, and some Could items can be deferred (CR-16).

## G2 readiness
**Conditionally ready.** No blocker is open. All eight first-review majors are resolved, but
three majors remain, and none of them needs more than a small edit.

Before the gate, fix:
- CR-9 (one formula, aligned in four places);
- CR-19 (the commands of three scenarios);
- CR-20 (one clause);
- the CR-13 bookkeeping (index counts, 12 backticked Acceptance fields, one stale open item).

At the gate, P-01 must:
- answer Q-webfetch-02 (CR-21; blocking);
- review the 26 assumption markers of 85-open-items;
- accept or reject the residual risks listed above.

CR-14, CR-22 and CR-23 can be fixed in the same pass, or carried into 20-plan as known minors.
