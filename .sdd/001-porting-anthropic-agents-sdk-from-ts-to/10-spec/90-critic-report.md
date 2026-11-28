---
id: "C001-SPEC-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 10-spec
status: draft
reviewed_ids: [C001-REQ-0207, C001-REQ-0223, C001-REQ-0515, C001-REQ-0612, C001-REQ-0628, C001-REQ-0629, C001-REQ-0704, C001-REQ-0715, C001-REQ-0732, C001-REQ-0749, C001-REQ-0757, C001-REQ-0758, C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771, C001-REQ-0830, C001-REQ-0909, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930, C001-REQ-1002, C001-REQ-1013, C001-REQ-1014, C001-REQ-1107, C001-REQ-1109, C001-REQ-1209, C001-REQ-1214, C001-REQ-1216, C001-REQ-1220, C001-REQ-1228, C001-REQ-1232, C001-REQ-1236, C001-REQ-1242, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1247, C001-AC-0223.1, C001-AC-0612.1, C001-AC-0628.1, C001-AC-0629.1, C001-AC-0715.1, C001-AC-0768.1, C001-AC-0769.1, C001-AC-0770.1, C001-AC-0771.1, C001-AC-0920.1, C001-AC-0929.1, C001-AC-0930.1, C001-AC-1209.1, C001-AC-1214.1, C001-AC-1216.1, C001-AC-1220.1, C001-AC-1242.1, C001-AC-1243.1, C001-AC-1244.1, C001-AC-1245.1, C001-AC-1246.1, C001-AC-1247.1, C001-TS-02083, C001-TS-0661, C001-TS-0662, C001-TS-0663, C001-TS-0664, C001-TS-0665, C001-TS-0666, C001-TS-0667, C001-TS-0668, C001-TS-0669, C001-TS-0792, C001-TS-0793, C001-TS-0794, C001-TS-0795, C001-TS-0796, C001-TS-0797, C001-TS-0798, C001-TS-0939, C001-TS-0941, C001-TS-0942, C001-TS-0943, C001-TS-0944, C001-TS-1136, C001-TS-1137, C001-TS-1294, C001-TS-1295, C001-TS-1301, C001-TS-1304, C001-TS-1310, C001-TS-1311, C001-TS-1312, C001-TS-1313, C001-TS-1314, C001-TS-1316, C001-TS-1317, C001-TS-1318, C001-TS-1319, C001-TS-1320, C001-TS-1321, C001-TS-1322, C001-TS-1323, C001-NFR-006, C001-NFR-016, C001-DOD-006, C001-DOD-007, C001-DOD-009, C001-DOD-012, C001-DOD-013, C001-DOD-020, C001-DOD-031, C001-IF-001, C001-IF-004, C001-IF-010, C001-IF-011, C001-IF-012, C001-IF-014, C001-CON-05, C001-CON-16, C001-COMP-005, C001-COMP-007, C001-COMP-013, C001-COMP-015, C001-US-0601, C001-US-0706, C001-US-0707, C001-US-0903, C001-US-1203, C001-US-1204, C001-US-1205, C001-US-1206, C001-US-1207, C001-US-1209]
---
# Critic report — CHG-001 10-spec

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
