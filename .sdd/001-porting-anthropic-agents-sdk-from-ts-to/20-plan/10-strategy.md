---
id: "C001-PLAN-STRATEGY"
artifact: plan/strategy
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Strategy

## 1. Approach

The workspace is built bottom-up along the one-way crate direction of C001-CON-13
(protocol ← model ← core ← tools ← facade ← cli), with the test seams first, so that every
acceptance scenario becomes an automated test as soon as its requirement is implemented.

- **One implementer, strictly serial milestones (Q-staffing-01, questions-log Round 6).** A milestone
  starts only when the previous one meets its exit criterion (§3) and its pre-release is tagged
  (`75-rollout.md`). Inside a milestone the implementer follows the order of `handoff.md`. The
  critical path of `40-work-breakdown.md` is a dependency view only; the calendar is the sum of the
  estimates (§6).
- **Verify before build.** Every ADR was decided without web access. C001-T-003 checks all their
  "to verify" items and the pseudo-terminal candidates. Three spikes and gates run in M-01: the
  brush-parser construct spike (C001-T-004, C001-ADR-002), the htmd robustness gate (C001-T-005,
  C001-ADR-005) and the pseudo-terminal and Windows console-event spike (C001-T-103, input to
  C001-ADR-011, which the architect writes). Every failed check applies the outcome rule of its §5
  row: a named fallback, "stop and raise to P-01", or an accepted residual risk with a parity note.
  No task picks a new library on its own.
- **One spec revision after Foundation (Q-specrev-01).** C001-T-100 closes M-01: with the crate
  facts, the spikes and the gate settled, P-01 revised the spec once for every item of §4 (10-spec
  questions-log Rounds 11 to 16), decided the sub-cases of §4.2 and confirmed the 26 spec
  assumptions; G2 was approved again on 2026-11-29. The tasks whose behaviour a revised item changes depend on C001-T-100; the others
  cite it. C001-T-100 never slips into a later milestone.
- **Seams first.** The mocked model client (C001-T-009), the mock Messages API server on a paused
  clock (C001-T-012), the connection seam with the `test-connector` feature and the recording proxy
  (C001-T-011, C001-ADR-009), the test tools and the delayed-tool hook (C001-T-021) and the PTY-based
  CLI harness (C001-T-077) come before the features that need them. Facade and CLI tests use the
  public base-URL option against the mock server, so no hidden test API enters `oxigent`.
- **Early evidence for late risks.** The C001-NFR-001 benchmark starts at the end of M-02
  (C001-T-104, information only) and an opt-in smoke run against the real Messages API checks the
  mock at the M-02 tag (C001-T-105); the same harness checks server-side WebSearch before M-04
  closes (C001-T-065, C001-AS-04).
- **Releasable increments (RK-2).** Each milestone ends in a tagged pre-release of the workspace
  whose scenarios pass in CI on Linux, macOS and Windows (with and without Git Bash). Nothing is
  published to crates.io before the RK-1 review (C001-CON-11).
- **Quality bar from the first commit.** C001-T-002 makes `cargo fmt --check`,
  `cargo clippy -- -D warnings`, doctests, the three-OS matrix, the Windows job without Git Bash,
  the root job, the MSRV job and `cargo deny` (licences, bans, advisories) required checks;
  C001-T-102 adds the `nfr`, `bench`, weekly `audit` and `slow-tests` jobs. Every task's "Done when"
  carries DOD-G-01 to DOD-G-03 through its scenarios and the CI gates; DOD-G-04 is the `deny` job;
  DOD-G-05 and DOD-G-07 are kept current per milestone and finished in C001-T-099; DOD-G-06 is
  `sdd trace 001`.
- **A scenario runs where all its parts exist (plan critic CR-12; `60-test-plan.md` §8).** The task
  that builds a rule keeps module-level checks of it; the scenario as written runs in the first task
  whose `depends_on` closure has every part its steps need. Where that task would exceed the L cap,
  the scenarios move to a scenario task that depends on it (C001-T-113 to C001-T-118 in C001-M-02,
  C001-T-119 to C001-T-121 in C001-M-03, C001-T-122 to C001-T-124 in C001-M-04 and C001-M-05, and
  C001-T-125 to C001-T-132 in C001-M-04 for the spec revision of 2026-12-02, §4.4). No task depends
  on a task of a later milestone.
- **Late scope in the last milestone (Q-cliplacement-01).** The CLI session additions that P-01
  added after the C001-M-06 tag (§4.6) are built in C001-M-07 by C001-T-140 to C001-T-144, SDK
  first, before the documentation and review tasks that cover them. The D-052 investigation
  (C001-T-139) keeps the Windows CLI terminal tests in a non-blocking job while D-052 is open and
  runs its search now, before C001-T-140; its counted runs follow C001-T-144 (§4.7, §4.8). Its
  search named D-057, the cause, which P-01 chose to fix in the repository: C001-T-145 and
  C001-T-146 come after C001-T-144, and C001-T-139's closing count and counted runs after them
  (§4.9).
  C001-T-096 is started too (edd6dfe): its remaining D-054 work and its operator runs need the real
  API and the operator, not the Windows test step, so it may finish before or after C001-T-139
  (`handoff.md`, rule "Defects D-052, D-053 and D-054").
- **Oracle and evaluation stay opt-in.** `@oracle` scenarios (C001-T-096, C001-T-107, C001-T-108)
  and the C001-NFR-016 evaluation (C001-T-097, C001-T-109 to C001-T-112) run only in manual jobs with
  secrets; each functional task leaves its `@oracle` scenario to them. C001-T-112 is a time-boxed
  prompt rework slot, used only when the evaluation falls short. Every test that calls the real
  Messages API follows the `handoff.md` rule "Real-API test names (D-051)", which keeps it out of
  the `slow-tests` job (C001-T-138; Q-d051-01).

## 2. Sequencing rationale
| Decision | Reason | Source |
|---|---|---|
| One implementer, strictly serial milestones | P-01's answer; no milestone overlap, no parallel tracks | Q-staffing-01 (questions-log Round 6) |
| Dependency verification, both ADR gates and the pseudo-terminal spike in the first milestone | A failed check changes a crate before any code depends on it; the outcome rules are in §5; a dead end of the CLI harness surfaces five milestones before the CLI work | C001-ADR-001 to C001-ADR-010; critic CR-6 |
| Spec revision at the end of the first milestone, ordered right after the last spike | The revised items name crates and fallbacks that only C001-T-003 to C001-T-005 and C001-T-103 settle; one revision instead of one per item; its critic review and re-approvals run while C001-T-006 to C001-T-008 are built | Q-specrev-01 (questions-log Round 4) |
| Archive task last | `sdd archive 001` runs only when every other task is done | Planning skill |
| Protocol types before every other crate | All crates and the JSON schemas depend on them; C001-CON-12 keeps them free of other crates' types | C001-COMP-001, C001-CON-13 |
| Mocked model client before the agent loop | Agent-loop scenarios and the C001-NFR-001 benchmark run without network or subprocess | C001-IF-014 §1, C001-REQ-0102 |
| Tool dispatch with an interim permission gate in the agent-loop milestone | CAP-01 tool-use scenarios need dispatch before the permission engine exists; C001-T-043 replaces the gate | C001-COMP-004 depends on C001-COMP-005 |
| Early benchmark and real-API smoke run in the agent-loop milestone | C001-NFR-001 and the mock drift of C001-RISK-007 get evidence six milestones earlier | Critic CR-10; C001-RISK-026 |
| Permissions, settings and trust before the built-in tools | Built-in tools rely on rules, working directories, the Bash analysis and the case rule | C001-COMP-011, C001-COMP-012 depend on C001-COMP-005 |
| Inside the permissions milestone: the permission rules, the engine and the callback (C001-T-037 to C001-T-045) before the settings, trust and sensitive-key tasks (C001-T-032 to C001-T-036), then updates, the permission scenario tasks and the reload | The settings, trust and web-rule scenarios observe permission outcomes through stand-in tools ("the call is denied", "the callback is asked"), which need the engine and the callback; the rule, path, Bash and mode scenarios read settings files and trust and end in such outcomes, so they run in C001-T-119 to C001-T-121 after both lines (edges C001-T-032 → C001-T-045, C001-T-044 → C001-T-045, C001-T-046 → C001-T-035, C001-T-047 → C001-T-036, C001-T-119 → C001-T-044); scenarios that need the merge, trust, the filter, session updates or the reload run in the first task that has them (C001-T-035, C001-T-036, C001-T-046, C001-T-047) | Ordering gaps found by the test designer; `60-test-plan.md` §8 rule 3; plan critic CR-19 |
| Scenario tasks after the task that first has every part | A scenario as written cannot run in the task that builds its rule when its steps need parts built later (the facade, the turn loop, the engine, the callback, a real tool); splitting them off keeps each task within the L cap | Plan critic CR-12, CR-14 |
| Sessions, compaction and prompts after the tools | Compaction re-injects recent files from Read and Write; project context loads on Read's directory touch | C001-REQ-1008, C001-REQ-1110 |
| CLI app last among features | The app uses only the public crates and exercises them end to end | C001-DEC-004, C001-NFR-013 |
| Prompt-level CLI scenarios in the tasks that build the prompts | Escaping and terminal-state scenarios need the prompts; C001-T-082 and C001-T-083 verify at module level | Critic CR-3 |
| Unattended CLI flag runs in C001-T-087, after C001-T-085 | C001-TS-1253, C001-TS-1257 and C001-TS-1335 run the binary without a terminal and observe the no-terminal denial (C001-T-085), the SDK warning on standard error and the exit status (C001-T-087); the edge C001-T-085 → C001-T-087 gives one task both, off the critical path | Q-clistarrule-01; `60-test-plan.md` §11 item 67 |
| Fix of defects D-012 and D-013 (C001-T-133) at the end of the sessions milestone, after its own spec revision | In the CLI milestone the app saves the suggested updates on "allow always" (C001-T-085). A suggestion that does not approve the call would then save a rule that never takes effect. The revision runs while the sessions milestone is built, so its gates overlap that work; the edge C001-T-133 → C001-T-085 keeps the CLI prompts after the fix | Q-redirfix-01 (20-plan questions-log Round 7); Q-bashassignsuggest-01 (10-spec Round 24); plan critic CR-23 |
| The further Bash-analysis defects in two more tasks after C001-T-133, path resolution (C001-T-134) before read paths (C001-T-135), all before the CLI milestone | P-01 split C001-T-133 and opened a new task for the read paths; both tasks change `wrapper_len`, `read_only_operands` and `operand_path` (C001-IF-011 §11 "Shared code"), and C001-T-135 builds on the adapter, the `~` and the mount rules of C001-T-134; scenarios of both expect the redirection-target rules of C001-T-133. The CLI saves suggestions that both change, hence their edges to C001-T-085 | Q-t133split-01, Q-readonlypaths-01, Q-bashgapsfix-01 (10-spec Rounds 33 to 35); `60-test-plan.md` §11 item 72 |
| NFR evidence, oracle and evaluation in the last milestone | Their methods need the full runtime and the binary | `30-nfr/nfr.md` |
| The CLI session additions in the last milestone, right after C001-T-093 and C001-T-094 and before C001-T-139 step 4, the oracle drivers, the evaluation, C001-T-098 and C001-T-099; the SDK functions (C001-T-140, C001-T-141) before the CLI tasks (C001-T-142 to C001-T-144) | P-01 added them to CHG-001 after C001-M-06 was tagged; the CLI app uses only the public SDK, so the two functions come first; placed before the evaluation and the reviews so that the alpha.7 binary, its docs and its review records hold them; placed before C001-T-139 step 4 because the CI legs stay red until C001-T-142 lands (D-055, §4.7) | Q-cliplacement-01, Q-sessionhelpers-01 (10-spec questions-log Rounds 48 and 50); C001-DEC-004; Q-d055-01 (20-plan questions-log Round 24) |
| The D-052 investigation (C001-T-139): step 1 early in the last milestone (built, its Linux and macOS evidence due in run R); the Windows CLI job and steps 2 and 3 now, before C001-T-140; step 4, the restoring commit and the counted runs, after C001-T-144, with the edge C001-T-144 → C001-T-139 binding step 4 only and no edge to the three CLI tasks; C001-T-096, also started (edd6dfe, 5edbe6c), is not held behind it | A hanging CLI test stops the Windows test step and hides the Windows evidence of every later test binary; step 1 gave the hang report and `--no-fail-fast` before the new CLI scenarios ran in the same harness. The hang recurred on main's code, so it is real and its cause must be found; the non-blocking Windows CLI job cuts the CI cost of hangs at once and keeps them out of the blocking legs while the search runs. The counted runs need green legs, which only come after C001-T-142 (D-055), and run after C001-T-144 on the restored configuration, so they also cover the new terminal tests. C001-T-096's operator runs use the real API, not the Windows test step, so they may come before or after C001-T-139 | Q-d052-01 (20-plan questions-log Round 21); plan critic CR-90; Q-d055-01 (Round 24); Q-t139early-01 (Round 25; critic CR-97, CR-98); Q-d052recur-01 (Round 26); Q-d052windows-01 (Round 27) |
| The D-057 fix after C001-T-144 and before C001-T-139's closing count: C001-T-145 (a key-helper run ends on interrupt or cancel) before C001-T-146 (every Git Bash start off the runtime's console) | A key helper started off the console that waits on its own console has no time limit, so its run must be stoppable before any commit starts it that way; the 100 Windows jobs of the full test step under load (Q-d057count-01) confirm the inferred cause only on a commit with the fix, and the `cli_*` targets leave `test-windows-cli` only after that count; placed after C001-T-144 because C001-T-143 is under way and the session tasks rely on `test-windows-cli` meanwhile | P-01 ruling on D-057 ("Fix in repo: revise spec", mailbox cnd-0014); Q-winconsole-01, Q-winconsole-02 (10-spec questions-log Round 53); Q-helperinterrupt-01 (Round 54); C001-ADR-013 |

## 3. Milestones
Exit criteria name the test cases of the "Test cases" column of `60-test-plan.md` §8, which are the
test-case ranges of §4 plus the test cases numbered outside them (C001-TC-102 to C001-TC-105,
C001-TC-107 to C001-TC-124) and the extensions that tasks of the same milestone add. A test case meets
the exit only when its extending tasks of that milestone are done. A scenario that one milestone's
capability defines but a later task runs (for example C001-TS-0762 in C001-TC-059, C001-TS-0811 in
C001-TC-080, the Bash-output steps of C001-TS-0856 and C001-TS-0857) is part of the later
milestone's exit. If this table and §8 disagree, §8 wins and the planner corrects this table.

| ID | Name | Goal | Exit criterion | Tasks |
|---|---|---|---|---|
| C001-M-01 | Foundation | A building, gated workspace with protocol types, settled dependencies and a revised spec | CI is green on Linux, macOS, Windows and the Windows job without Git Bash with every pull-request gate of C001-T-002, and the jobs of C001-T-102 pass with their skip notices; C001-TC-001 to C001-TC-006 pass, C001-TC-003, C001-TC-005 and C001-TC-006 with their module-level checks (C001-TC-001 on `linux` for the message enum); C001-TC-105 passes on the three platforms (D-001); `docs/dependencies.md` records an outcome for every ADR check, every pseudo-terminal candidate, both spikes and the gate, each failed check with its §5 outcome rule applied; C001-T-100 is done (G2 and G3 approved again, C001-ADR-011 accepted) | C001-T-001, C001-T-002, C001-T-102, C001-T-003, C001-T-004, C001-T-005, C001-T-103, C001-T-100, C001-T-006, C001-T-007, C001-T-008 |
| C001-M-02 | Model client and agent loop | `query()` and `Client` run multi-step custom-tool loops against the mocked model client and the mock Messages API server | C001-TC-007 to C001-TC-028, C001-TC-103 and C001-TC-107 pass in CI on the three platforms, each with its extensions of this milestone (C001-T-023, C001-T-024, C001-T-029, C001-T-030 and C001-T-113 to C001-T-118); the `bench` report of C001-T-104 names the p95 of scenarios (a) and (b) (information only); the `api-smoke` run of C001-T-105 passed once against the real API | C001-T-009, C001-T-010, C001-T-011, C001-T-012, C001-T-013, C001-T-014, C001-T-015, C001-T-016, C001-T-017, C001-T-018, C001-T-019, C001-T-020, C001-T-021, C001-T-022, C001-T-023, C001-T-113, C001-T-024, C001-T-025, C001-T-026, C001-T-027, C001-T-114, C001-T-028, C001-T-115, C001-T-116, C001-T-029, C001-T-117, C001-T-118, C001-T-030, C001-T-104, C001-T-105 |
| C001-M-03 | Permissions, settings and workspace trust | The permission engine decides every call in the order of C001-REQ-0715; settings layers and trust apply; updates save atomically | C001-TC-029 to C001-TC-045 pass on the three platforms with their extensions of this milestone (C001-T-036 and C001-T-046 for C001-TC-029, with C001-TS-0809 and C001-TS-0837; C001-T-035 and C001-T-036 for C001-TC-030 and C001-TC-031; C001-T-036 for C001-TC-032 and C001-TC-033; C001-T-047 for C001-TC-034, with C001-TS-0831 and without the key-helper parts, which count in C001-M-04, and for C001-TC-044, with C001-TS-0798; C001-T-119 to C001-T-121 for C001-TC-035 to C001-TC-042, C001-T-119 with C001-TS-0608 and C001-TS-0609 for C001-TC-042; C001-T-046 for C001-TC-043, with C001-TS-0764, C001-TS-0788 and C001-TS-0794), and the C001-T-120 extension of C001-TC-005 passes; the `@case-insensitive-fs` blocks on Windows and macOS and the `@case-sensitive-fs` blocks on Linux, C001-TS-0714 and the root row of C001-TS-0721 in `test-linux-root`; built-in tools of the permission scenarios as stand-ins (`60-test-plan.md` §8 rule 3); the interim gate is removed | C001-T-031, C001-T-037, C001-T-038, C001-T-039, C001-T-040, C001-T-041, C001-T-042, C001-T-043, C001-T-045, C001-T-044, C001-T-032, C001-T-033, C001-T-034, C001-T-035, C001-T-036, C001-T-046, C001-T-119, C001-T-120, C001-T-121, C001-T-047 |
| C001-M-04 | Built-in tools | The eight built-in tools are offered by default with their C001-IF-013 schemas | C001-TC-046 to C001-TC-067, C001-TC-102, C001-TC-104 and C001-TC-108 pass on the three platforms (C001-TS-0762 in C001-TC-059 included), each with its extensions of this milestone (C001-T-122 for C001-TC-052, C001-T-123 for C001-TC-065 and C001-TC-108, C001-T-130 for C001-TC-043, C001-T-131 for C001-TC-065 to C001-TC-067 and C001-TC-108); the C001-T-125 to C001-T-132 extensions of C001-TC-002, C001-TC-004, C001-TC-013 and C001-TC-022 (C001-T-125), C001-TC-008 (C001-T-126), C001-TC-012 (C001-T-127), C001-TC-014 (C001-T-128), C001-TC-016 (C001-T-132, C001-TS-01087 on Linux in the `doc` job) and C001-TC-035 (C001-T-129) pass; the C001-T-053 extension of C001-TC-045 (C001-TS-0856 and C001-TS-0857 with their Bash-output steps), the C001-T-064 extension of C001-TC-006 and the C001-T-050 extensions of C001-TC-015 and C001-TC-034 (the key-helper parts of C001-TS-0830, C001-TS-0832 and C001-TS-0848, with a real script helper) pass; C001-TC-047 and the shell-not-found runs pass in the job without Git Bash; C001-TC-051 and C001-TC-064 pass in the latest `slow-tests` run; the real-API WebSearch run of C001-T-065 is recorded or its defect raised; after the spec revision of 2026-12-02 (§4.4), before C001-M-05 starts: C001-T-018, C001-T-030, C001-T-046, C001-T-050 and C001-T-051 are done against the revised text, C001-T-125 to C001-T-132 are done with their scenarios passing on the three platforms (C001-TS-01087 on Linux), the `metadata` job's schema check passes with the revised `model-table.schema.json` copied by C001-T-126 and the revised `message.schema.json` copied by C001-T-125 (D-014), D-014 and D-015 are closed, and the pre-release `v0.1.0-alpha.4.1` is tagged (`75-rollout.md`) | C001-T-048, C001-T-049, C001-T-050, C001-T-051, C001-T-053, C001-T-052, C001-T-122, C001-T-054, C001-T-055, C001-T-056, C001-T-057, C001-T-058, C001-T-059, C001-T-060, C001-T-061, C001-T-062, C001-T-063, C001-T-064, C001-T-123, C001-T-065, C001-T-066, C001-T-125, C001-T-126, C001-T-127, C001-T-128, C001-T-129, C001-T-130, C001-T-131, C001-T-132 |
| C001-M-05 | Sessions, compaction and prompts | Sessions persist and resume; compaction works end to end; system prompt and project context are built | C001-TC-068 to C001-TC-077 pass in CI on the three platforms with their extensions of this milestone (C001-T-124 for C001-TC-074), and the C001-T-124 extension of C001-TC-024 passes. Before C001-M-06 starts, C001-T-133, C001-T-134 and C001-T-135 are done (§4.5): the spec revision for D-012, D-013 and D-019 to D-037 and its Round 39 revision for D-038 to D-041 are done with G2 and G3 approved again; the C001-T-133 extension of C001-TC-043 (C001-TS-07509 to C001-TS-07514, without the rows that C001-TC-112 runs) passes on the three platforms; C001-TC-109 to C001-TC-113 (C001-T-134, with the rows of C001-TS-0711, C001-TS-0712, C001-TS-0732, C001-TS-0747, C001-TS-07511 and C001-TS-07512 that `60-test-plan.md` §4 gives them) and C001-TC-114 to C001-TC-116 (C001-T-135) pass on their platforms, C001-TC-110 also in its release-build step of the `test` job; the C001-T-135 extension of C001-TC-039 (the two D-034 rows of C001-TS-0756) passes; C001-TS-0743 passes in C001-TC-037 with its rows 6 and 7 (C001-T-133, critic CR-93); C001-TS-0764, C001-TS-07504, C001-TS-07505 and C001-TS-07507 still pass; the report of C001-T-134 records the outcomes of the D-023 and D-031 confirmation runs (each shell named with its version; nesting kind and form × build × outcome), of the session-query format and `/cygdrive` check on `win-gb` (critic CR-36) and of the D-037 test-first check, and the analysis times of D-040 (8 nested `case` commands and 7 steps of `( case x in a) …;; esac )`, debug and release; C001-RISK-032), and the report of C001-T-135 the test-first run of C001-TS-07533; and the conductor has closed D-012, D-013 and D-019 to D-041 (Q-redirfix-01). For defects D-016 to D-018 (§4.4): C001-T-067 is done against the revised text, C001-TS-0909 and C001-TS-0946 pass in C001-TC-070, C001-TS-0906 passes there as its smoke run in the `test` job and with its 200 runs per platform in the latest `nfr` run (critic CR-32), the compaction-summary part of C001-TS-0908 passes in C001-T-074, and the conductor has closed D-016, D-017 and D-018 | C001-T-067, C001-T-068, C001-T-069, C001-T-070, C001-T-071, C001-T-072, C001-T-073, C001-T-074, C001-T-124, C001-T-075, C001-T-076, C001-T-133, C001-T-134, C001-T-135 |
| C001-M-06 | CLI app | The `oxigent` binary meets C001-IF-004 on the public crates only | C001-TC-078 to C001-TC-090 pass against the binary through the PTY harness on the three platforms (C001-TS-0811 in C001-TC-080 and C001-TS-0823 in C001-TC-088 included; C001-TC-079, C001-TC-084 and C001-TC-085 with every extending task done, C001-TC-079 extended by C001-T-079, C001-T-081 and C001-T-087; C001-TC-080 extended by C001-T-081, C001-T-084 and C001-T-087, and C001-TC-081 by C001-T-087, rule D-042 in `handoff.md`; C001-TC-083 extended by C001-T-084 (C001-TS-1216), C001-T-085 (C001-TS-1224), C001-T-087 (the standard-error steps of C001-TS-1215 and C001-TS-1223 and the exit-status step of C001-TS-1215) and C001-T-088 (the interrupted-turn run), rule D-043; C001-TC-086 extended by C001-T-085, C001-T-086 and C001-T-106, rule "Placement sweep" in `handoff.md`), the Windows leg of the `test` job starting `cargo test` from PowerShell (C001-ADR-011 rule 5), C001-TC-081 in the job without Git Bash; C001-TS-1326 to C001-TS-1331 and C001-TS-1333 on Linux and macOS (`@unix`, D-044), and on Windows checks (4) and (5) of the note under C001-TS-1332 passing in `win-gb` with every write point covered by C001-T-083, C001-T-084, C001-T-086, C001-T-087 (`<F>` and status 3), C001-T-088 and C001-T-106 (C001-DOD-037); C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 on Linux and macOS (`@unix`, D-045), and on Windows the escaping check of the note under C001-TS-1321 passing in `win-gb` with every input covered by C001-T-106 (C001-TS-1301, C001-TS-1302, C001-TS-1318), C001-T-086 (C001-TS-1303) and C001-T-087 (C001-TS-1320, C001-TS-1321) (C001-DOD-037); the ConPTY probe of C001-T-083 recorded (a2a3d48: parts (a) and (c) passed, part (b) raised D-045, answered by Q-ctrlwindows-01); 100 % of the `json` and JSON-lines records validate, the line-based and the interrupted-turn runs of C001-NFR-011 included (C001-DOD-026); the metadata check passes (C001-DOD-028); D-043 to D-048 closed; C001-T-136 done: the turn-start proxy merge follows the Windows name rule of C001-IF-014 §2, its unit tests pass on the three platforms and its regression test on Windows (C001-TC-045 extension); C001-TS-1302 and C001-TS-1328 pass as `#[cfg(unix)]` handler unit tests on Linux and macOS and D-050 is closed (Q-d050-01, `handoff.md` rule "Handler tests of D-050"); C001-T-137 done: the CLI harness sets the canonical `<home>` and answers end_turn "OK" after a run's script, and the 14 CAP-12 scenarios revised at G2 065fd8e that done tasks hold pass as revised on the three platforms (Q-sweepcli-01); C001-T-138 done before the merge of the milestone pull request and the tag: the `slow-tests` job skips every `real_api_` test (Q-d051-01) and every `nfr_loop` test (Q-slownfr-01), and a run dispatched on the milestone branch is green on the three platforms with C001-TS-0506, C001-TS-0508 and C001-TS-0631 passed and no real-API or NFR loop test run; the 200-run loop of C001-TS-0906 carries `nfr_loop` in its name, and a dispatched `nfr` run is green on the three platforms with it; D-051 is closed | C001-T-077, C001-T-078, C001-T-079, C001-T-080, C001-T-081, C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-106, C001-T-087, C001-T-086, C001-T-088, C001-T-136, C001-T-137, C001-T-138 |
| C001-M-07 | Hardening, NFR evidence, CLI session additions and release readiness | Every NFR and DoD item has its evidence; sessions can be listed and resumed with their last exchanges shown, from the SDK and the CLI; on Windows no Git Bash start of the runtime shares the runtime's console | C001-TC-091 to C001-TC-101 have recorded evidence, C001-TC-092 with the Windows CLI variants run from PowerShell in ConPTY mode (C001-T-090); the C001-T-095 extension of C001-TC-003 (C001-TS-01055) passes; C001-T-093 is done with the Bash spill file written owner-only and D-053 closed; C001-T-093, C001-T-094, C001-T-140 and C001-T-141 are reported done on the first `ci` run after C001-T-142 landed in which every blocking leg is green, by run ID, or by "run ID / attempt" when it is a green rerun attempt of a run whose blocking leg hung (Q-d055evidence-01, §4.7; Q-d052windows-01 and Q-d052blocking-01, §4.8); the Windows evidence of every scenario of C001-T-142 to C001-T-144 that runs in a `cli_*` target of `oxigent-it` is a green attempt of `test-windows-cli` on the task's commit, by "run ID / attempt", while the `oxigent-cli` unit tests (C001-TS-1339, the Windows check of C001-TS-1374) count in the blocking Windows leg of `test` (§4.8); C001-T-145 is done: C001-TC-123 passes on the three platforms (C001-TS-02101 to C001-TS-02103), with no public signature changed; C001-T-146 is done: C001-TC-124 passes on `win-gb` in the blocking Windows step of `test` after its step "Build the console-check helper program" (C001-TS-0570 to C001-TS-0573, C001-TS-02100, C001-TS-07546), with the test-first runs in its report, the `deny`, `fmt` and `clippy` jobs covering `tools/console-check/`, the job check and the Windows loop of C001-NFR-002 recorded in `docs/dependencies.md` (C001-ADR-013, C001-ADR-014; §4.9); C001-T-139 is done: a timed-out CLI test writes its hang report on every timeout path, both Windows test steps run with `--no-fail-fast`, the temporary reproduction workflow is removed, and one of two outcomes holds: the cause is named and fixed, with a regression test where the cause allows one (for D-057 the fix of C001-T-145 and C001-T-146), 100 green Windows jobs of the full test step under CPU load on its count commit, under its count rule, before the restoring commit (Q-winconsole-02, Q-d057count-01, task file "Closing count"), its restoring commit has brought the `cli_*` targets back into the Windows leg of `test` and removed `test-windows-cli`, and 10 counted runs on the counted-run commit (that restoring commit, made after C001-T-144 is reported done, or the head after a reset, or the fix commit of an external cause, the count spanning both commits; Q-d055-01, Q-d052windows-01; §4.11) count under the counted-run rule: every job green, both Windows legs included, and no CLI test reaching its harness timeout (one `ci` attempt at a time, a new run or a re-run of all jobs, recorded as "run ID / attempt"; task file, "Counted runs"; Q-cievidence-01; critic CR-111; C001-NFR-015, C001-DOD-030; the red `deny` leg of run 10, an external cause, waived by P-01 under Q-countedyank-01, §4.11); or a defect names a cause outside the repository and P-01 has ruled how CI treats it, CI and the C001-DOD-030 evidence following that ruling (Q-d052recur-01); D-052 and D-057 are closed, as fixed or as P-01's ruling on that defect states (a stop at the end of C001-T-139's time box closes nothing); D-059 is closed with the ERR-DIAG-015 text fixed under C001-T-143 (Q-d059-01, 20-plan questions-log Round 30); D-053 and D-058 are closed (2026-12-07); D-055 is closed (at the G3 approval of the D-055 plan revision, Q-d055close-01); C001-T-096 has run the C001-TS-01015 driver with the gateway's `max_tokens` cap of 16 and the `thinking` parameter removed on both sides (Q-d054-02), its outcome recorded as a match, a parity note or "precondition not reached", and D-054 is closed; the CLI session additions (§4.6) pass: C001-TS-0949 to C001-TS-0977 against the public functions on the three platforms, the `@unix` examples on Linux and macOS, C001-TS-0977 on Linux and C001-TS-0974 as a unit test (C001-T-140, C001-T-141; C001-DOD-009), and C001-TS-1336 to C001-TS-1383 as their task files state (C001-T-142 to C001-T-144; C001-DOD-012), the session-list records validating against C001-IF-016 (C001-DOD-026) and the Windows check of C001-TS-1374 passing in `win-gb` (C001-DOD-038); D-065 and D-066 are closed, with the follow-ups of §4.12 reported, each with its commits and a green `ci` run: the D-066 rows of C001-T-072 (C001-TC-125 passing on its platforms, the C001-CON-15 done-check), the O1 and O2 rows of C001-T-018, the URL user-info runs of C001-T-091 and the C001-DOD-032 re-review of C001-T-099; C001-DOD-009, C001-DOD-012 and C001-DOD-013 to C001-DOD-038 each have recorded evidence; every library crate has ≥ 80 % line coverage; `sdd trace 001` shows every requirement traced to a passing test; the change is archived (C001-T-101) | C001-T-089, C001-T-090, C001-T-091, C001-T-092, C001-T-093, C001-T-094, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144, C001-T-145, C001-T-146, C001-T-139, C001-T-095, C001-T-096, C001-T-107, C001-T-108, C001-T-097, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-098, C001-T-099, C001-T-101 |

## 4. Spec-revision items (recorded by C001-T-100)
Under Q-specrev-01 one spec revision, C001-T-100 at the end of C001-M-01, records every item below.
P-01 ran it on 2026-11-29 (10-spec questions-log Rounds 11 to 13, and Rounds 14 to 16 for the critic fix pass) with the C001-T-003, C001-T-004,
C001-T-005 and C001-T-103 outcomes in hand (`docs/dependencies.md`). Every item is now recorded in
the spec at the references of the "Recorded in" column; the task files cite those references.
"Depends" means the task waits for C001-T-100 being done (G2 and G3 approved again); "cites" means
the ADR already bound the task and the revision only records the rule. Status on 2026-11-29: the
spec critic review is done, G2 is approved again, the conductor closed D-001 and the architect items
of §4.3 are written; C001-T-100 stays open until G3 is approved again. The "Affects" columns name
the building task; where the plan re-review split the scenarios into a scenario task, that task is
named too.

### 4.1 Decided by P-01 or bound by an approved ADR — recorded
| # | Item and decision | Source | Answer | Recorded in | Affects | Link to C001-T-100 |
|---|---|---|---|---|---|---|
| 1 | Bash final working directory through a per-command report file named in `OXIGENT_CWD_FILE`, not file descriptor 3 (which needed `unsafe` `pre_exec` on Unix, C001-CON-16, and failed with Git Bash); file removed in every outcome; variable beyond the reach of `env` inputs; simultaneous sessions kept apart | C001-ADR-003 | Q-bashcwd-01 (20-plan Round 4) | C001-IF-012 §9 "Directory report file", C001-IF-001 §11, C001-REQ-0510 to C001-REQ-0513, C001-REQ-0528 to C001-REQ-0530; C001-TS-0561 to C001-TS-0563 | C001-T-052, C001-T-053, C001-T-099 | C001-T-052 depends (and on C001-T-053 for the overlay); C001-T-053 cites |
| 2 | WebFetch page body capped at 10 485 760 bytes on the direct and the proxy path; `too_large` error result; reading stops at the cap | C001-ADR-005, C001-ADR-009 | Q-webfetchbody-01 (Round 4) | C001-IF-012 §10 "Body cap", C001-REQ-0630, C001-REQ-0631, `errors.md` §2; C001-TS-0672 to C001-TS-0676 | C001-T-064, C001-T-123 | depends (C001-T-123 through C001-T-064) |
| 3 | WebFetch decodes accepted text with `encoding_rs` from the declared `charset`; invalid sequences become U+FFFD | C001-ADR-009 | Q-webfetchcharset-01 (Round 4) | C001-IF-012 §10 "Character encoding", C001-REQ-0632, C001-REQ-0633, C001-REQ-0618; C001-TS-0677, C001-TS-0681, rows of C001-TS-0636 | C001-T-064, C001-T-123 | depends (C001-T-123 through C001-T-064) |
| 4 | A proxy variable that is not an `http` or `https` URL is the configuration error ERR-CFG-021 naming the variable, never its value, never retried; the CLI exits 3 (ERR-CLI-003) | C001-ADR-001 | Q-proxyscheme-01 (Round 5) | C001-IF-014 §2, C001-REQ-0239, `errors.md` §1; C001-TS-02085 to C001-TS-02089, C001-TS-1334 | C001-T-011 (rule), C001-T-013, C001-T-034, C001-T-087; start-check scenarios in C001-T-115 | C001-T-011 depends |
| 5 | The same check at every evaluation of the shared proxy rule function: after a turn-start reload that introduces the value (that turn fails) and on WebFetch's opt-in path (no `network_failure`) | C001-ADR-001 point 4 and amendment; C001-ADR-009 point 4 (superseded on this point, §4.3) | Q-proxyscheme-02 (Round 6) | C001-REQ-0240, C001-REQ-0634, C001-REQ-0629; C001-TS-02090, C001-TS-02091, C001-TS-0682, C001-TS-0683; revised C001-TS-0661, C001-TS-0664, C001-TS-0665 | C001-T-011, C001-T-047, C001-T-062, C001-T-063 | C001-T-011 depends; C001-T-047 and C001-T-063 depend through it |
| 6 | Under mintty without a pseudo console, a failed console-mode query on a terminal handle counts as interpreting control sequences; the input flush is best-effort | C001-ADR-010 | Q-mintty-01 (Round 5) | C001-IF-004 "Terminal state", "Terminal input"; note under C001-TS-1332; architecture §6.1 | C001-T-083 | depends |
| 7 | JSON Schema `$ref` resolved in memory only; an external `$ref` fails ERR-CFG-009 without network or file access | C001-ADR-004 item 5 | Q-specrev-01 (Round 4) | C001-IF-012 §2 "References", C001-REQ-0325; C001-TS-03050, C001-TS-03051 | C001-T-020 (rule); scenarios in C001-T-116 (C001-TC-107) | depends |
| 8 | A `pattern` or `patternProperties` value with look-around or backreferences fails ERR-CFG-009 naming it (parity note) | C001-ADR-004 item 6 | Q-specrev-01 | C001-IF-012 §2 "Patterns", C001-REQ-0326; C001-TS-03052 to C001-TS-03054 | C001-T-020 (rule), C001-T-099; scenarios in C001-T-116 (C001-TC-107) | depends |
| 9 | One explicit rustls provider per configuration; no process-wide `CryptoProvider`; `aws-lc-sys` banned while ring is the provider | C001-ADR-001 points 2, 8 | Q-specrev-01 | C001-CON-19, C001-NFR-004 metric and method (a), (b) | C001-T-002, C001-T-011 | C001-T-002 cites (done before the revision); C001-T-011 depends and adds method (b) |
| 10 | Third-party parser types stay inside the Bash-analysis adapter (`brush-parser` adopted by C001-T-004) | C001-ADR-002 | Q-specrev-01 | C001-COMP-005, architecture §6.2 item (2) | C001-T-039 | depends |
| 11 | Process-tree residual risks (`setsid` escape, uninterruptible sleep, no Unix group clean-up when the host dies); Job Object assignment by suspended start, no residual risk on that point | C001-ADR-003; C001-T-003 outcome | Q-specrev-01 | Architecture §6.1 "Host machine resources" | C001-T-049, C001-T-099 | cites |
| 12 | `.gitignore` honoured outside git repositories, unlike ripgrep's default (parity note) | C001-ADR-006 | Q-specrev-01 | C001-REQ-0449 "Parity" | C001-T-060, C001-T-099 | C001-T-060 depends; C001-T-099 cites |
| 13 | On Windows the CLI's stdin reader keeps no cooked console read pending while a turn runs; event-level drain of the console input buffer | C001-ADR-010; C001-T-003 outcome | Q-specrev-01 | C001-IF-004 "Terminal input" | C001-T-083, C001-T-084 | cites (C001-T-084 depends through C001-T-083) |
| 14 | The 26 `[ASSUMPTION: …]` markers of the approved spec | `10-spec/85-open-items.md`; critic CR-9 | Q-assumptions-01 (10-spec Round 12): all confirmed as written | The requirements citing Q-assumptions-01; no marker left | Tasks building an assumption (C001-T-046, C001-T-065, C001-T-069 and others) unchanged | done; C001-RISK-017 |
| 15 | HTML-to-Markdown converter: htmd failed the robustness gate; the runtime's own converter on the `html5ever` tokenizer replaces it | C001-ADR-005; C001-T-005 outcome | §5 fallback row | C001-REQ-0608 (names no converter, records the outcome); C001-ADR-012, which supersedes C001-ADR-005 | C001-T-005, C001-T-064 | C001-T-064 depends |

### 4.2 Sub-cases decided during C001-T-100
The three open sub-cases of the plan and the questions the revision raised, each decided by P-01 with
the recommended option (10-spec questions-log), plus the two critic fixes of the revision re-review
that added a requirement without a P-01 question (CR-30, CR-31).

| # | Case | Decision (question, round) | Recorded in | Affects |
|---|---|---|---|---|
| O-1 | Bash directory report when none is written: the command ended before the epilogue, ended with `exit` (row "cd sub && exit 0" of C001-TS-0519), or deleted or emptied the file; or the runtime terminated the call | Start directory kept, no notice, whatever the exit code (Q-bashcwdnone-01, Round 11) | C001-REQ-0527, C001-IF-012 §9 step 4; C001-TS-0557, C001-TS-0558 | C001-T-052 |
| O-2 | WebFetch charset: no label, an unknown label, a byte-order mark against the header label, an HTML `<meta charset>` | UTF-8 for no or an unknown label; the byte-order mark wins; `<meta charset>` not read (Q-webfetchcharset-02, Round 11) | C001-REQ-0632 and its parity note; C001-TS-0678 to C001-TS-0680 | C001-T-123 |
| O-3 | A proxy value without a scheme, such as `proxy.local:3128` | The same configuration error ERR-CFG-021 (Q-proxyscheme-03, Round 11) | C001-REQ-0239, C001-REQ-0240, C001-REQ-0634; rows of C001-TS-02086, C001-TS-02090, C001-TS-0682, C001-TS-1334 | C001-T-011, C001-T-047, C001-T-063, C001-T-087 |
| — | A report file that names no existing directory by an absolute path | Reset to the working directory with the notice (Q-bashcwdbad-01, Round 13) | C001-REQ-0512, C001-REQ-0513, C001-IF-012 §9 step 3; C001-TS-0559, C001-TS-0560 | C001-T-052 |
| — | Can a turn-start reload change proxy variables although C001-REQ-0834 kept `env` fixed? | A turn start re-applies only the six proxy variables of the `env` key (Q-proxyreload-01, Round 13) | C001-REQ-0836 (the proxy reload, split from C001-REQ-0834 by critic CR-31; C001-REQ-0834 keeps the rules and directories); C001-TS-0856, C001-TS-0857 | C001-T-047, C001-T-013, C001-T-053 (Bash-output steps) |
| — | WSL app-execution alias `%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe` (found by C001-T-002) | Never used, also as a configured path (Q-wslalias-01, Round 12) | C001-REQ-0522, C001-REQ-0520, C001-REQ-0523, C001-IF-012 §9 "Shell"; C001-TS-0564 | C001-T-048 |
| — | macOS `case_rule_at` without `_PC_CASE_SENSITIVE` in the pinned `nix` | Stay on `Unknown`; accepted residual risk (Q-macoscase-01, Round 12) | C001-IF-011 §6, architecture §6.1 "User files outside the project" | C001-T-038, C001-T-099 |
| — | Windows: a parent that ignores Ctrl+C passes the flag on, so Ctrl+C does not interrupt a turn (C001-ADR-011 rule 8) | Accepted residual risk on C001-REQ-1239; no `unsafe`, no new crate; Ctrl+Break still ends the run (Q-ctrlcinherit-01, Round 14) | C001-ADR-011 rule 8; note under C001-TS-1290; architecture §6.1 | C001-T-088, C001-T-099; C001-RISK-028 |
| — | A Messages API request answered with a 3xx redirect (reqwest follows up to 10 by default) | Never follow: redirect policy none; a 300–399 answer is ERR-API-009, not retried, naming the status (Q-apiredirect-01, Round 14) | C001-REQ-0241, C001-IF-014 §2 "Redirects" and §7, `errors.md` ERR-API-009; C001-TS-02092 to C001-TS-02094 | C001-T-011 (rule), C001-T-013, C001-T-015, C001-T-028 (C001-TC-103), C001-T-064 (C001-TS-02094) |
| — | The session's current directory no longer exists when the next Bash command starts | Start in the working directory with the notice `Shell cwd was reset to <dir>` (Q-bashcwdgone-01, Round 15) | C001-REQ-0531, C001-REQ-0513, C001-IF-012 §9 "Start-directory check"; C001-TS-0566, C001-TS-0567, revised C001-TS-0561 | C001-T-122 (split from C001-T-052) |
| — | JSON form of `PermissionRule`, `RuleBehavior`, `PermissionUpdate` and `UpdateDestination` (defect D-001, found by C001-T-007) | snake_case field names and enum values, update kind tagged by `type`; parity note against the reference's camelCase (Q-permjson-01, Round 15) | C001-IF-003 `$defs`, C001-IF-002 §6 and its JSON naming rule, C001-REQ-0757; C001-TS-07501, C001-TS-07502 | C001-T-007, C001-T-008 (C001-TC-105); D-001 closed by the conductor after G2 |
| — | The query's working directory itself no longer exists when a Bash command starts | Error result `not_found` (ERR-TOOL-009) naming the working directory, command not run, no notice; the query goes on (Q-bashwdgone-01, Round 16) | C001-REQ-0531, C001-IF-012 §9 "Working directory gone too", `errors.md` ERR-TOOL-009; C001-TS-0568 | C001-T-122 (split from C001-T-052) |
| — | Page body with a content coding (critic CR-30) | No `Accept-Encoding` sent; a non-empty `Content-Encoding` other than `identity` gives `unsupported_media_type` naming the coding, before the body (spec revision, no P-01 question) | C001-REQ-0635, C001-IF-012 §10 "Content coding"; C001-TS-0684 to C001-TS-0686 | C001-T-123 (split from C001-T-064) |
| — | Proxy variables of the `env` key at a turn start (critic CR-31 split of Q-proxyreload-01) | Re-applied to the proxy rules only; tool subprocesses and the key helper keep the query-start values | C001-REQ-0836, C001-REQ-0834; C001-TS-0857 to C001-TS-0860 | C001-T-047 |

### 4.3 Architect follow-ups (written before the G3 re-approval of C001-T-100)
- C001-ADR-009 point 4 still gives `network_failure` for an unsupported proxy scheme; Q-proxyscheme-02
  replaced that outcome (item 5, C001-REQ-0634). A superseding note records it.
- C001-ADR-012 (accepted), superseding C001-ADR-005: the own converter on the `html5ever` tokenizer (item 15).
- C001-ADR-011 (accepted): pseudo-terminal backend (`portable-pty`) and Windows console control
  events for the CLI test harness, from the C001-T-103 spike. Its rule 8 keeps the binary's
  inherited Ctrl+C processing; P-01 accepted the residual risk (Q-ctrlcinherit-01, Round 14;
  C001-RISK-028). C001-T-077
  depends on C001-T-103 and starts only with C001-ADR-011 accepted and C001-T-100 done.
- Notes on the ADRs whose checks changed a name or applied a §5 rule: C001-ADR-001, C001-ADR-002,
  C001-ADR-003, C001-ADR-004, C001-ADR-008, C001-ADR-010 (outcomes in §5).

Revising the approved spec put 20-plan in the stale state; C001-T-100 includes this plan update and
the G3 re-approval (risk C001-RISK-014).

### 4.4 Spec revision of 2026-12-02 (after C001-M-04)
After the C001-M-04 tag P-01 paused before C001-M-05 for one more spec revision, from the
implementer hand-off `docs/handoffs/chg-001-spec-revision-handoff.md` (10-spec questions-log
Rounds 17 to 20, then Round 21 from the architect's ADR check, Round 22 with the critic findings
CR-43 to CR-51 of `10-spec/90-critic-report.md`, Round 23, raised by the architect while
applying CR-46, and Round 24 with the critic findings CR-52 and CR-55; the plan-side timing of
defect D-012 is 20-plan questions-log Round 7). Rounds 25 and 26 then answered defects D-014 and
D-015, which C001-T-125 and C001-T-127 raised, and critic CR-57 and CR-58. Rounds 27 and 28
answered defects D-016, D-017 and D-018, which C001-T-067 raised in C001-M-05, with the critic
findings CR-61 to CR-75 of the re-review (G2 approved again on 2026-12-03). The tasks below carry it. Rule: a blocked task resumes against the revised
text; where the owning task is done, the change and the new or changed scenarios go to a new task
in C001-M-04 that depends on it, and the changed scenario leaves the done task's `verified_by`, so
each scenario runs once, in a task whose dependency closure has every part (§1). All of them run
before C001-M-05 (§3, exit of C001-M-04), except the fix of defects D-012 and D-013. That fix needed
one more spec revision, which ran on 2026-12-04 (§4.5), and runs as C001-T-133 at the end of C001-M-05, followed by
C001-T-134 and C001-T-135, before C001-M-06 (Q-redirfix-01). The D-016 to D-018 rows run inside C001-M-05. C001-T-067 is blocked on these defects with
its code built at `6b9b7b8`. It resumes first, against the revised text, with the code changes
of its file (steps 1 to 6). The other tasks of those rows, except C001-T-117 (done), are not
started yet and take their changes as they are built.

| Decision | Spec reference | Code change | Task |
|---|---|---|---|
| D-003: one error enum over the items defined in `oxigent`; protocol errors convert with `From` (Q-errscope-01) | C001-IF-001 §13, `errors.md` ERR-INP-002; C001-TS-01087, C001-TS-01109 | `Error::Protocol`, `From<ProtocolError>`; `From<RuleParseError>` | C001-T-018 (resumes, keeps C001-TS-01086); C001-T-132 (both scenarios, after the facade and the grammar) |
| D-005: spent-budget row of C001-TS-01074 dropped (Q-budgetrow-01); D-004 plan edit | C001-TS-01074, C001-TS-01026 | none | C001-T-030 (resumes; C001-TS-01026 moved in from C001-T-028) |
| D-006, D-007: rows 2 and 4 of C001-TS-0788 reach the callback (Q-callbackrows-01, Q-callbackrows-02) | C001-TS-0788 | none | C001-T-046 (resumes) |
| D-009: slow key-helper warning names the credential source (Q-keyhelpertext-01) | `errors.md` ERR-DIAG-009; C001-TS-02020 | warning text | C001-T-050 (resumes) |
| D-010: `env` stripped for the exit-code rule only (Q-envexit-01) | C001-IF-012 §9; C001-TS-0511, C001-TS-0512 | exit-code classification | C001-T-051 (resumes) |
| D-002: price tiers, disabled-thinking rule and review date in the model table (Q-modeltable-01) | C001-IF-015; C001-REQ-0219, C001-REQ-0232; C001-TS-02095 to C001-TS-02099 | table data and types; request assembly; per-request pricing; the copy of the revised schema in `schemas/v1/model-table.schema.json`, byte-identical for the `metadata` job (plan critic CR-22) | C001-T-126 (the copy first, ahead of the resumed tasks), C001-T-127, C001-T-128 |
| D-008: a suggestion holds one rule per path form (Q-suggestforms-01) | C001-IF-011 §9 "Both forms"; C001-TS-07504, C001-TS-07505 | `permission/suggest.rs` | C001-T-130 |
| Ratified as built (Q-ratifycode-01): media-type text first, secondary-request failure kinds, session ledger, deny filter after registration, allow-star check before the grammar, WebSearch tool version | C001-IF-012 §1, §10, §11; C001-IF-011 §2; C001-TS-0687 to C001-TS-0691, C001-TS-0725, C001-TS-0729 | none | C001-T-131; C001-T-129 (C001-TS-0729) |
| Recorded as built (Q-serdeasbuilt-01, Q-diagserde-01, Q-ruleparens-01, Q-modechangemsg-01) | C001-IF-002 §1, §4, §7; C001-IF-011 §2; C001-TS-01033, C001-TS-01110, C001-TS-01111, C001-TS-0734, C001-TS-07503 | none | C001-T-125; C001-T-129; C001-T-007 text |
| D-011: update locks wait in the OS lock queue (fixed in `f254486`); critic CR-48: no fairness claim, order of waiters not specified | storage layout §5 "Guarantee", "Decision", C001-IF-010 §5; C001-TS-0790 revised per Q-ts0790-01 (row below) | comment of `lock_with_retry` in `store/atomic.rs` only | C001-T-031 (done), C001-T-046 (runs C001-TS-0790, rewords the comment) |
| Q-clistarrule-01 (Round 21): the CLI's star check on `--allowed-tools` before the rule grammar; C001-ADR-007 rule 2 amended | C001-IF-004 "Rule values", C001-IF-011 §2; C001-REQ-1224, C001-REQ-1235; C001-TS-1282 (two rows), C001-TS-1335 | parse step of `oxigent-cli` (not built yet) | C001-T-078 (star check, unit test of the parse step, C001-TS-1282 rows); C001-T-087 (C001-TS-1335, with C001-TS-1253 and C001-TS-1257, after C001-T-085) |
| Q-websearcherr-01 (Round 22, critic CR-43): results kept beside error blocks; an error block without any result is `network_failure` naming the first `error_code`; `server_tool_unavailable` for HTTP 400 only | C001-IF-012 §11, ERR-TOOL-020, ERR-TOOL-025; C001-REQ-0620, C001-REQ-0625, C001-REQ-0627; C001-TS-0690 (three new rows, one changed) | `oxigent-tools/src/web_search.rs` (response reading) | C001-T-131 (code change and scenarios; C001-T-065 stays done) |
| Critic CR-50: the WebFetch proxy failure text and the pinned web search tool version get scenarios | ERR-TOOL-020, C001-IF-014 §6; C001-REQ-0629, C001-REQ-0620; C001-TS-0692, C001-TS-0693 | none | C001-T-131 |
| Critic CR-46, CR-47: no approving suggestion promised for a call an ask rule sent to the callback; text of both path forms, rule texts compared under the case rule, anchors of relative patterns | C001-REQ-0749, C001-IF-011 §8 "Text of the forms", "Absolute patterns", "Anchors of relative patterns", §9 | `permission/suggest.rs` (with D-008) | C001-T-130 |
| Q-askrulesuggest-01 (Round 23, critic CR-46): a call whose decision reason is `AskRule` carries no suggestion, as for `ProtectedPath` | C001-IF-011 §9 "Ask rules and protected paths"; C001-REQ-0772, C001-REQ-0749; C001-TS-07507 | `permission/engine.rs` › `Inner::suggestions` (one more variant in the early return) | C001-T-130 |
| Q-bashredirsuggest-01 (Round 23): Bash calls that ask only because of a redirection or `tee` target keep their as-built suggestion for now (defect D-012) | C001-IF-011 §9 as approved on 2026-12-02 (the revision of §4.5 removed the interim exclusion); C001-REQ-0749 | none in C001-M-04 | C001-T-130 leaves these calls as built; C001-T-133 fixes them (rows below) |
| Q-bashassignsuggest-01 (Round 24, critic CR-52): a subcommand with a leading assignment that no allow rule can match (C001-REQ-0732) gets a suggestion that does not approve the call; folded into D-012 as defect D-013 | C001-IF-011 §9 (as-built behaviour recorded); C001-REQ-0749, C001-REQ-0732 | none in C001-M-04 | C001-T-133 (with D-012) |
| Q-redirfix-01 (20-plan Round 7, plan critic CR-23): D-012 and D-013 are fixed before the CLI milestone, after a spec revision, which ran on 2026-12-04 (§4.5) | C001-REQ-0749, C001-IF-011 §9 and C001-IF-001 §8, as that revision stated them; the scenarios it added under C001-AC-0749.1 | Bash branch of `permission/engine.rs` › `Inner::suggestions`; doc comment of `PermissionRequest::suggestions` | C001-T-133 (C001-M-05, before C001-T-134 and C001-T-135; edge C001-T-133 → C001-T-085; C001-RISK-029); the revision itself is §4.5 |
| Q-ts0790-01 (Round 24, critic CR-55): a save may end with the lock-timeout warning; no update is lost silently | C001-TS-0790; C001-IF-010 §5, ERR-DIAG-007 | none (test only) | C001-T-046 (resumes; asserts saved rules plus warnings count 100) |
| D-014: `ping` among the known stream event types of the message schema (Q-pingevent-01, Round 25); critic CR-57: a later stream event type is forwarded unchanged, `ping` is not emitted, and the schema accepts any type except `error` (Q-streamevent-01, Round 26); critic CR-59: with partial messages on, an `error` event is not emitted as a stream event | C001-IF-003, C001-IF-014 §5, §7; C001-REQ-0123, C001-REQ-0117; C001-TS-01111 (as written), C001-TS-01112, C001-TS-01113, C001-TS-01114 (C001-TC-013, `retry_http.rs`) | the copy of the revised schema in `schemas/v1/message.schema.json`, byte-identical for the `metadata` job; none in the session code (forwarding as built by C001-T-024) | C001-T-125 (resumes; the copy first) |
| D-015: C001-TS-02096 counts at module level (Q-ts02096level-01, Round 25; critic CR-58) | C001-REQ-0219, C001-IF-015; C001-TS-02096 (`@unit`) | none (test location only) | C001-T-127 (resumes; C001-TS-02096 in `crates/oxigent-model/tests/request.rs`) |
| D-016: the scenarios that need a resume or compaction leave C001-T-067 (Q-sessionscenarios-01, Round 27) | C001-TS-0906, C001-TS-0909 (texts unchanged; kill-point note under C001-TS-0906); C001-TS-0908 (C001-T-067 without its compaction summary, C001-T-074 for that part) | none in the session code; a kill-and-resume child mode in the tests of C001-T-069 | C001-T-067 (resumes), C001-T-069, C001-T-074 |
| D-017: a new session's files, its lock included, are created at the first turn's setup; a failure there is `turn_setup_failed`, and later setups retry; `Error::Storage` at start only for a storage directory that cannot be resolved (Q-transcriptcreate-01, Round 27; critic CR-61, CR-64, CR-65, CR-69) | C001-IF-010 §1, §5; `errors.md` ERR-STO-001; architecture §6.2; C001-REQ-0901, C001-REQ-0145; C001-TS-01088 (as written), C001-TS-0947, C001-TS-0948 | storage directory resolved first with a home-resolver seam (`start.rs`, `store/dir.rs`); files, lock and transcript at setup, retried step by step | C001-T-067 (resumes; the new session's lock too) |
| D-017, critic CR-70, CR-73, CR-74: the prompt record before the history; a file that is no transcript is replaced at setup and found by no lookup; a cut final line removed before each append | C001-IF-010 §1, §4; C001-IF-009; architecture §6.2 | `session/mod.rs` turn setup; `store/transcript.rs` `create_blocking` and `append_blocking`; `store/lookup.rs`; the copy of the revised `transcript-record.schema.json` (its description) in `schemas/v1/`, byte-identical for the `metadata` job | C001-T-067; C001-T-068 (lookup); C001-T-069 (first append after a resume, C001-TS-0909) |
| Q-resumestorage-01 (Round 28; critic CR-63, CR-75): at the start of a resume or a continue that found its transcript, a lock-file I/O failure or a failed append of the interrupted-call result is `Error::Storage`, the lock released; the lock is taken whether persistence is on or off; a lookup I/O failure is no match | C001-IF-010 §1, §4, §5; ERR-STO-001; C001-REQ-0917, C001-REQ-0919; C001-TS-0946 | start steps of a resumed or continued session (`start.rs`) | C001-T-068 (lock and lookup), C001-T-069 (C001-TS-0946) |
| D-017, critic CR-61: a fork's copy is written at the first turn's setup, and a partial copy is retried for the missing records | C001-IF-010 §1, §4 "Fork" | `store/fork.rs`, fork setup | C001-T-070 (S raised to M; a fork that ends before the retry is a residual point, C001-RISK-030) |
| Critic CR-62: the kill points of C001-NFR-008 start after the child's first reported record | C001-NFR-008 Method; note under C001-TS-0906 | none (test method) | C001-T-069 (C001-TS-0906), C001-T-093 (C001-TC-096) |
| D-018: C001-TS-01099's Given gains "session persistence is off" (Q-unrouteddiag-01, Round 27); critic CR-68: the CAP-01 test harness defaults to persistence off, as the CAP-01 test conventions say | C001-TS-01099; CAP-01 test conventions | test only: `crates/oxigent-it/tests/diagnostics.rs` sets persistence off (applied in `6b9b7b8`); the CAP-01 option builders default to persistence off | C001-T-067 (C001-T-117 stays done: the Then of C001-TS-01099 is unchanged, its new Given is the CAP-01 convention, and its test changed under C001-T-067 in `6b9b7b8`; C001-T-067 checks that it still passes) |
| Critic CR-44: `From` only from `ProtocolError` and `RuleParseError`, not `IdParseError` | C001-REQ-0144, C001-IF-001 §13 | none beyond D-003 | C001-T-018, C001-T-132 |
| Critic CR-45, CR-49, CR-51: price-tier wording, bare deny rules added after the start, index counts and one citation | C001-REQ-0232, C001-REQ-0717, C001-REQ-0834; `00-index.md`; note under C001-TS-0788 | none | C001-T-128, C001-T-131 (C001-TS-0725), C001-T-046: no task change |

The hand-off §5 file and target corrections (C001-T-064, C001-T-065, C001-T-066, C001-T-123) are
recorded in those task files; they change no scope. The test locations of `60-test-plan.md` §11
item 65 are in the Targets of C001-T-125 (`schema_messages.rs`) and C001-T-132 (the `doc` job
check). C001-TS-0673 and the proxy row of C001-TS-0686 stay with C001-T-123, which ran them in
`web_fetch_proxy_paths.rs` as built.

The follow-up of Round 23 also placed the flag scenarios of C001-T-078 that need a real run, as was
done for C001-TS-1253, C001-TS-1257 and C001-TS-1335: each now runs in the first task whose
`depends_on` closure has every part, in `crates/oxigent-it/tests/cli_args.rs` as an extension of
C001-TC-079. C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 run in C001-T-079 (new edge
C001-T-029 → C001-T-079 for the max-turns limit); C001-TS-1259 in C001-T-081; C001-TS-1252,
C001-TS-1258, C001-TS-1260 and C001-TS-1263 in C001-T-087 (new edge C001-T-073 → C001-T-087 for
project context). C001-T-078 keeps the usage-error scenarios and the parse-step unit tests of every
moved flag. No scenario changes; only the task that runs it.

### 4.5 Spec revision of 2026-12-04 (defects D-012, D-013 and D-019 to D-037) and its Round 39 revision of 2026-12-05 (D-038 to D-041)
The revision for D-012 and D-013 that Q-redirfix-01 foresaw ran on 2026-12-04 (10-spec
questions-log Rounds 29 to 35). The architect's walks of the Bash analysis found D-019 to D-036 on
the way, and the critic's re-review (CR-76 to CR-91, Rounds 36 to 38) found D-037; P-01 scheduled
every one before C001-M-06 (Q-revisionbound-01: "Keep going in this revision"). C001-IF-011 §11
gives each defect its sections and task; the scenarios are C001-TS-07508 to C001-TS-07544, two
rows of C001-TS-0756 and the re-review rows of C001-TS-0711, C001-TS-0712, C001-TS-0732 and
C001-TS-0747 (`60-test-plan.md` §11 item 72, §12). The revision changes no schema file. All three
tasks run in C001-M-05 after C001-T-076, in the order C001-T-133, C001-T-134, C001-T-135, and
write their tests first. The revision of 2026-12-05 (10-spec questions-log Round 39) adds the
defects D-038 to D-041 that C001-T-134 raised from its step 1 confirmation runs and its tests; they
stay with C001-T-134, and the last row of the table holds them.

| Decision | Spec reference | Defects | Task |
|---|---|---|---|
| Q-t133split-01 (Round 33): split C001-T-133; it keeps the suggestion fixes | C001-IF-011 §9, §11; C001-REQ-0749, C001-REQ-0732, C001-REQ-0726; C001-TS-07509 to C001-TS-07514 | D-012, D-013 (exact rule with the assignment, Q-bashassignrule-01), D-020 (Q-braceescape-01), parenthesis drop (Q-parenpath-02) | C001-T-133 (M) |
| Q-t133split-01: a path-resolution task takes path resolution and matching; Q-gitbashmap-01, Q-tildehome-01, Q-readonlyeval-01, Q-analysisgaps-01, Q-evalallow-01, Q-evalwords-01, Q-redirmatchtext-01, Q-denyrewrite-01 and Q-bashgapsfix-01 items 1, 3, 4 and 5 add to it | C001-IF-011 §2, §4.1 to §4.4, §4.6, §5, §7, §8, §9; C001-REQ-0726 to C001-REQ-0730, C001-REQ-0733, C001-REQ-0734, C001-REQ-0736, C001-REQ-0773; C001-TC-109 to C001-TC-113 | D-019, D-021 to D-025, D-027, D-028, D-030, D-031, D-032, D-036; confirmation runs for D-023 and D-031 and the session-query format and `/cygdrive` check on `win-gb` (critic CR-36) before any fix | C001-T-134 (L) |
| Q-t134size-01 (Round 36): C001-T-134 stays one task and is split only on overrun | C001-RISK-031 | — | C001-T-134 (L; overrun rule of C001-RISK-031) |
| Q-dupredirect-01 (Round 37, critic CR-76): `>&WORD` decided on the value of WORD, a write of the file WORD unless it is a duplication | C001-IF-011 §4.6 "`>&WORD` and duplications", §9 item 2; C001-REQ-0736, C001-REQ-0749; C001-TS-07508 row 5, C001-TS-07511 row 7, C001-TS-07512 row 4, C001-TS-07534 row 11, C001-TS-0747 row 7 | D-037, test first | C001-T-134 |
| Q-subscripttest-01 (Round 37, critic CR-79): the subscript test of §4.2 item 3 only for builtins that take a name | C001-IF-011 §4.2; C001-REQ-0727; C001-TS-07515 rows 13 and 14, C001-TS-07516 row 7 | D-027 | C001-T-134 |
| Q-bypassunresolved-01 (Round 38, critic CR-77): in `bypassPermissions` an unparseable or over-nested command and an unresolvable target are approved unless a deny or ask rule matches, as built | C001-IF-011 §4.6 "In every mode but `bypassPermissions`"; C001-REQ-0706, C001-REQ-0729, C001-REQ-0736; C001-TS-0711 rows 4 and 5, C001-TS-0712 rows 3 and 4 | none: no code change in `engine.rs` › `Inner::bash_call` | C001-T-134 (the rows only) |
| Critic CR-78, CR-80, CR-82, CR-83, CR-90 and check 3 (Round 37 fix pass) | C001-REQ-0774, C001-REQ-0723, C001-REQ-0729, C001-REQ-0728; C001-IF-011 §3, §4.1, §4.4, §8, §11; C001-TS-07543, C001-TS-07544 (split from C001-TS-07540 and C001-TS-07541), C001-TS-07520 rows 16 and 17, C001-TS-0732 rows 5 and 6, C001-TS-0747 rows 8 and 9, the C001-TC-112 rows of C001-TS-07511 and C001-TS-07512, the `<U>` prefix of C001-TC-113 | D-019, D-021, D-031 | C001-T-134; C001-T-133 keeps the D-013 text and C001-TS-07509 row 2 (critic CR-90) |
| Critic CR-84, CR-85, CR-86 | C001-IF-011 §5 "Repository check" items 3 and 5; C001-REQ-0735; C001-TS-07532 rows 8 and 10 to 12, C001-TS-07533 (`core.worktree`) | D-035 | C001-T-135 |
| Q-readonlypaths-01 (Round 34): a new read-path task; Q-gitconfig-01 and Q-bashgapsfix-01 items 2, 6 and 7 add to it | C001-IF-011 §4.3, §5, §6, §7, §8; C001-REQ-0730, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0738, C001-REQ-0740, C001-REQ-0742, C001-REQ-0749; C001-TC-114 to C001-TC-116, C001-TC-039 extension | D-026, D-029, D-033, D-034, D-035 | C001-T-135 (L) |
| Order of the two new tasks (planner, C001-IF-011 §11 "Shared code") | `model.rs` › `wrapper_len`, `readonly.rs` › `read_only_operands`, `engine.rs` › `Inner::operand_path` changed by both | — | C001-T-134 before C001-T-135 (edge C001-T-134 → C001-T-135) |
| Q-mountparse-01, Q-casenesting-01 and Q-ts07518rows-01 (Round 39; facts of the step 1 (c) run recorded by the conductor, critic CR-97): each mount line read from the right with an ambiguous line refused, `/tmp` as the table gives it (`usertemp`) and no `/cygdrive` drive form; each `case` counts 8 levels; `$(make)` in rows 2 and 3 of C001-TS-07518; D-039 reworded to "may evaluate" with the rule unchanged (P-01's request) | C001-IF-011 §4.1 "Nesting bound", §4.2 "Evaluating subcommands" item 3, §8 "Git Bash paths without a drive" items 3, 4 and 6; C001-REQ-0728, C001-REQ-0729, C001-REQ-0773, C001-REQ-0774; C001-AC-0773.1, C001-AC-0774.1; C001-NFR-009; C001-TS-07518 rows 2 and 3, C001-TS-07520 rows 18 and 19, C001-TS-07537 rows 6 and 7, C001-TS-07545 (`60-test-plan.md` §11 item 73, §12) | D-038, D-040, D-041; D-039 without code change | C001-T-134 (L; overrun rule of C001-RISK-031; C001-RISK-032 for the `case` parse time) |

### 4.6 Spec revision of 2026-12-06 (CLI session additions, D-054) and the plan answers for D-052 and D-053
After a manual try of the alpha.6 CLI, P-01 asked for three CLI additions and put them in CHG-001
(10-spec questions-log Round 48, Q-cliplacement-01, "Revise CHG-001 now"); Rounds 50 and 51 settled
the spec-writer, architect and test-designer questions. Round 49 answered defect D-054, which
C001-T-096 raised. The plan answers of 20-plan questions-log Round 21 settle D-053 and D-052, which
C001-T-093 and the CI runs of C001-M-07 raised. The spec critic's re-review of that revision
(CR-127 to CR-139) was fixed with 10-spec questions-log Round 52 (Q-cliexitid-03, Q-d054-02), and
20-plan questions-log Round 22 (Q-cievidence-01) settled the clean runs of C001-T-139; the
rows from Q-cliexitid-03 on hold them. 20-plan questions-log Round 23 (Q-d052repro-01) settled
the outcome of C001-T-139 when the hang does not reproduce, from the plan critic's re-review
(CR-89 to CR-96); the last row holds it, and Q-d052recur-01 (Round 26, §4.8) has dropped and
superseded it since the hang recurred. The revision adds one schema file,
`cli-session-list.schema.json` (C001-IF-016), copied by step 1 of C001-T-142 as the first commit
after G3 (`handoff.md`, rules "Schema copies" and "CLI session additions").

| Decision | Spec reference | Code change | Task |
|---|---|---|---|
| Q-sessionhelpers-01 (Round 50): two public SDK functions, `list_sessions` and `recent_exchanges`, brought forward from the session helpers of C001-DEC-005 | C001-IF-001 §10, C001-IF-010 §4 "Listing" and "Exchanges", C001-IF-002 (ERR-DIAG-016), errors.md; C001-REQ-0931 to C001-REQ-0944; C001-TS-0949 to C001-TS-0976 | `oxigent/src/sessions.rs`, `oxigent-core/src/store/reading.rs`, the shared continue candidates of `store/lookup.rs`, one `DiagnosticCode` variant | C001-T-140 (content, order, the listing's warning, the lookup failures of `recent_exchanges`; C001-TC-117 and C001-TC-118, 22 scenarios, L) and C001-T-141 (reads-only guarantees and the two start checks; C001-TC-119, 6 scenarios, M): 28 scenarios, above the split threshold of §6 |
| Q-clilist-01 (Round 48) and Q-clilistjson-01 (Round 51): `--list-sessions`, text lines and C001-IF-016 records, no side effects | C001-IF-004 "Session list", "Signals", "Exit codes"; C001-IF-016; C001-REQ-1258 to C001-REQ-1267, revised C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236; C001-NFR-011 method; C001-TS-1336, C001-TS-1337, C001-TS-1340 to C001-TS-1342, C001-TS-1356 to C001-TS-1371, C001-TS-1378, C001-TS-1380 | `oxigent-cli` flag, dispatch, `sessions.rs`; schema copy | C001-T-142 (23 scenarios, L; 24 after the critic row below) |
| Q-clireplay-01 (Round 48) and Q-clireplay-02 (Round 50): the resume display, prompts and replies shown whole | C001-IF-004 "Resume display"; C001-REQ-1254 to C001-REQ-1257, C001-REQ-1270, revised C001-REQ-1242; C001-TS-1338, C001-TS-1339, C001-TS-1343 to C001-TS-1355 | `oxigent-cli/src/resume.rs` and the start of each run kind | C001-T-143 (15 scenarios, L) |
| Q-cliexitid-01 (Round 48) and Q-cliexitid-02 (Round 51): the session line at the end of a conversation with a transcript | C001-IF-004 "Session line"; C001-REQ-1268, C001-REQ-1269; C001-TS-1372 to C001-TS-1377, C001-TS-1379; the Windows check of C001-TS-1374 (C001-DOD-038) | conversation ends and the termination path of `oxigent-cli` | C001-T-144 (7 scenarios and the Windows check, M; 9 scenarios after the Q-cliexitid-03 row) |
| Q-d054-01 (Round 49, "Gateway caps it"): C001-TS-01015's Given sets `max_tokens` 16 through the recording gateway on both sides | C001-TS-01015 | `oracle/gateway` rewrite mode, the driver field and a runner check | C001-T-096 (no estimate change) |
| Q-d053-01 (20-plan Round 21, "Extend C001-T-093"): the Bash spill file is written owner-only | C001-REQ-0907, C001-NFR-007 | `oxigent-tools/src/bash/output.rs` › `bounded` through `private_file_options` | C001-T-093 (no estimate change) |
| Q-d052-01 (20-plan Round 21, "Investigation task"): Windows CLI tests that hang | C001-NFR-015; C001-TS-0823, C001-TS-1237 | hang report in the harness, `--no-fail-fast` on both Windows test steps, the fix at the fault | C001-T-139 (M) |
| Q-cliexitid-03 (Round 52, "Follow exactly"; critic CR-127, CR-131): a new session gets the session line only when `recent_exchanges(&options, &id, 0)` succeeds at the end; the fifth end, an SDK error after the start with exit 3 | C001-IF-004 "Session line"; C001-REQ-1268, C001-REQ-1269; C001-TS-1381, C001-TS-1383 | read-back check and the session ID on the session trait of `conversation.rs`; `conversation_end_` unit tests | C001-T-144 (9 scenarios, keeps M; edges C001-T-140 → C001-T-144 and C001-T-143 → C001-T-144) |
| Q-d054-02 (Round 52, "Gateway drops thinking"; critic CR-130): the gateway's `max_tokens` mode also removes `thinking` on both sides; a side without a `max_tokens` response is "precondition not reached" | C001-TS-01015 | second body rewrite in `oracle/gateway`, required-stop-reason driver field, runner check | C001-T-096 (keeps L) |
| Critic CR-128, CR-129, CR-137, CR-139 (fixed within Rounds 48 to 52): C001-TS-1343, C001-TS-1344, C001-TS-1349, C001-TS-1350 `@unix` with rows of the C001-TS-1351 capture as their Windows check; the Linux lock watch (C001-TS-0977, C001-TS-1382) and file modes in the tree snapshots; the whole-line check of C001-TS-1380; sorted keys in a tool line | C001-IF-004 "Resume display", C001-IF-010 §5; `60-test-plan.md` §11 item 86 | the `inotify` feature of the pinned `nix` as a Linux dev-dependency of `oxigent-it` (no new crate); the display's key sort | C001-T-141 (7 scenarios, M), C001-T-142 (24, L), C001-T-143 (15, L) |
| Q-cievidence-01 (20-plan Round 22, "10 runs"): the clean CI runs that close D-052 | D-052 | none | C001-T-139 (Done-when unchanged at 10 runs) |
| Q-d052repro-01 (20-plan Round 23, "Done, close as not reproduced"; plan critic CR-89): **superseded by Q-d052recur-01 (Round 26, §4.8); no longer applies.** It had let C001-T-139 end as "not reproduced" after 60 loop iterations without a hang | D-052 | none | C001-T-139 (the counted-run rule of its Intent stays; the counted-run commit redefined in §4.7 and §4.8) |

### 4.7 D-055 reorder (Rounds 24 and 25)
Defect D-055 (head 875fd5e, `ci` run 47747510186) showed that the plan order could not proceed
after spec G2 9da6ea8, which changed the C001-IF-004 synopsis (`--list-sessions`) and the
signature sheet. The `args.rs` help test is red on every test leg until C001-T-142 lands, the
`doc` job is red until C001-T-140 lands, and on Linux and macOS cargo stops at `args.rs`, so
`oxigent-it` never runs there. C001-T-142 to C001-T-144 depended on C001-T-139, whose step 4
needs 10 counted runs with green Windows legs; C001-T-093 and C001-T-094 had no Linux or macOS
evidence. C001-T-139's step 1 is built (a48f47a, green on Windows; its Linux and macOS evidence is
due in run R, the first `ci` run after C001-T-142 lands) and its step 2 is done (no hang in 60
iterations, runs 47743950464 and 47745963084; loop removed in 8107426) (superseded by §4.8: step 2
runs again since Round 26; the counted-run commit is the restoring commit since Round 27). P-01 answered in 20-plan
questions-log Round 24, and in Round 25 on the plan critic's re-review (CR-97 to CR-102); no spec
reference changes. The rule that binds the implementer is `handoff.md`, "D-055 order and evidence
(20-plan questions-log Round 24)".

| Decision | Plan change | Task |
|---|---|---|
| Q-d055-01 (option A, "session tasks first") | Order C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144, then C001-T-139 step 4. The edges C001-T-139 → C001-T-142, C001-T-143 and C001-T-144 are removed; the three tasks rely on C001-T-139 steps 1 and 2. The edge C001-T-144 → C001-T-139 is added: the counted runs run on the commit that reports C001-T-144 done, and any commit on the branch before the 10th counted run restarts the count on the new head (superseded by §4.8: step 2 runs again since Round 26; the counted-run commit is the restoring commit since Round 27). A hang of a done task's test in a CI run of C001-T-140 to C001-T-144 is added to D-052 and sends C001-T-139 back to step 2 (Round 25 refines this below). N = 10 (Q-cievidence-01) stays; the not-reproduced outcome is dropped since Round 26 (§4.8); D-052 closes when C001-T-139 is done | C001-T-139, C001-T-142, C001-T-143, C001-T-144 (no estimate change) |
| Q-d055evidence-01 ("First all-green run") | C001-T-093 (D-053), C001-T-094, C001-T-140 and C001-T-141 are reported done in the first `ci` run after C001-T-142 lands in which every leg is green and their tests passed on Linux and macOS (Windows too where they run there), by run ID; no dedicated run. The place of C001-T-093 and C001-T-094 before C001-T-140 is not a wait | C001-T-093, C001-T-094, C001-T-140, C001-T-141 (Intent and Done when) |
| Consequence of Q-d055-01, option A (critic CR-99) | Start before `done`: C001-T-141 may start when C001-T-140, and C001-T-142 when C001-T-140 and C001-T-141, have all their commits and pass their tests locally and in the CI legs that reach them, because their `done` run comes only after C001-T-142 lands; it holds for nothing else (C001-T-143 waits for C001-T-140 and C001-T-141 done) and waives no red leg | C001-T-141, C001-T-142, C001-T-143 (Preconditions) |
| Q-t139early-01 (Round 25, "Yes, at once"; critic CR-97, CR-98) | Two named exceptions to the list order: C001-T-139 commits under its own ID before C001-T-144 when its step-1 code fails on Linux or macOS in run R, and runs steps 2 and 3 at once when a hang recurs on a done task's test so that no all-green run comes; its counted runs still follow C001-T-144, and the edge C001-T-144 → C001-T-139 binds step 4 and the `done` report only. A timeout in a test that the task in progress added is that task's own failure, not added to D-052 (critic CR-106 keeps P-01's word "added" and adds a hang report that points to the task's own changes, §4.8). Case (b) applies since Round 26 (§4.8) | C001-T-139 (Order, hang rule, Preconditions), C001-T-142 to C001-T-144 (D-055 bullet), C001-RISK-021 |
| Q-d055close-01 (Round 25, "At this G3 approval"; critic CR-102) | The conductor closes D-055 when G3 approves this revision. C001-T-139 is `blocked` ("waits for C001-T-144 (step 4)") until C001-T-144 is done, except in an early-commit case (superseded by §4.8: step 2 runs again since Round 26; the counted-run commit is the restoring commit since Round 27); since Round 27 its restoring commit moves it to `in-progress` for step 4 and is the first counted-run commit (§4.8) | C001-T-139 (Status), `handoff.md` C001-M-07 gate row, `75-rollout.md` |
| Critic CR-101 | C001-T-096's operator runs and their commits may come before or after the session tasks; its `done` report names the first all-green `ci` run after its last commit, so it comes no earlier than C001-T-142 landing | C001-T-096 (Intent, Done when) |
| Q-oracleroute-01 ("CI route") | The operator runs of C001-T-096 go through `oracle.yml`: P-01 adds the repository secret `ANTHROPIC_API_KEY`; the implementer brings `oracle.yml` to `main` in a pull request that carries only that file and dispatches it on the milestone branch; the workflow already installs Claude Code 2.1.332 and `rg` 14.1.1 | C001-T-096 (Intent "Oracle route", Preconditions, step 5, Verification) |

The reorder changes no estimate, and the Round 25 answers change no edge and no estimate. The
critical path falls from 44.5 to 43.5 days (§6 and
`40-work-breakdown.md`); the calendar, the sum of the estimates, stays at about 200 working days,
and the counted runs cost CI time, not implementer time.

### 4.8 D-052 recurrence (Rounds 26 to 29)
The D-052 hang recurred on main's code: PR #13, `ci` run 47769870441 attempt 1, `test
(windows-latest)`, C001-TS-0823 timed out with no output and no hang report (main has none of
C001-T-139 step 1); the job was rerun as attempt 2. The 60 isolated loop iterations of
C001-T-139's first reproduction round had given no hang. P-01 answered in 20-plan questions-log
Rounds 26 and 27, then in Round 28 on the planner's question and in Round 29 on the plan critic's
re-review (CR-103 to CR-109); no spec reference changes. The rule that binds the implementer is
`handoff.md`, "D-052 recurrence and the Windows CLI job (20-plan questions-log Rounds 26 to 29)";
C001-T-139 holds the details.

| Decision | Plan change | Task |
|---|---|---|
| Q-d052recur-01 (Round 26, option 1, "No, find the cause") | The "not reproduced" outcome is dropped; Q-d052recur-01 supersedes Q-d052repro-01 (§4.6). Run 47769870441 attempt 1 is recorded as D-052 evidence in C001-T-139 and in the hand-off rule, because the CLI cannot amend the defect. C001-T-139 runs steps 2 and 3 now, under its own ID, before C001-T-140 (case (b) of Q-t139early-01, §4.7). Step 2 triggers the hang the way CI does: the full Windows test step from PowerShell, repeated, with hang reports, in place of the isolated loop. The time box of one working day for steps 2 and 3 covers the reproduction attempts. The task is done when the cause is fixed (regression test where possible, then the 10 counted runs), or when a defect names a cause outside the repository and P-01 rules how CI treats it. When the time box ends without a cause, the stop rule applies: `blocked`, P-01 decides, D-052 stays open. D-052 closes as fixed or as P-01's ruling states | C001-T-139 (Intent, Preconditions, steps 2 to 5, Done when; L), C001-T-099, C001-RISK-021, `75-rollout.md` |
| Q-d052windows-01 (Round 27, "Targeted: CLI tests apart") | While D-052 is open, the blocking Windows `test` leg skips only the `cli_*` test targets of `oxigent-it`; the non-blocking job `test-windows-cli` runs them from PowerShell with `--no-fail-fast` and the hang-report artifact; no test is marked ignored. `test-windows-no-gitbash` is not split: its only `cli_*` test runs without a pseudo-terminal. The split is C001-T-139's first commit now; the `cli_*` targets rejoin the blocking leg in its last commit (the restoring commit, after C001-T-144 is reported done), before the counted runs. Evidence: "all-green run" and run R mean the blocking legs; the Windows evidence of a scenario in a `cli_*` target is a green attempt of `test-windows-cli` on the same commit, by "run ID / attempt"; the `oxigent-cli` unit tests (C001-TS-1339, the Windows check of C001-TS-1374) stay in the blocking leg; every hung attempt is recorded as D-052 evidence; a timeout in a test that the task in progress added, or whose hang report points to the task's own changes, stays that task's own failure, while a timeout in a done test changed in its assertions only stays D-052 evidence (critic CR-106). The plan reads "the CLI tests rejoin the leg when D-052 closes" as "in the restoring commit whose counted runs close D-052"; a hang during the count restores the split by a commit of C001-T-139 until it is back at step 4 (critic CR-105) | C001-T-139 (Targets), C001-T-093, C001-T-094, C001-T-096, C001-T-140 to C001-T-144 (evidence), `handoff.md` C001-M-07 gate row, `75-rollout.md`, `78-observability.md` (C001-NFR-015) |
| Order of the counted runs when the cause is fixed early (planner; settled by Q-d055-01 option A and Q-t139early-01) | The counted runs still follow C001-T-144. Before C001-T-142 lands, the `args.rs` help test keeps every test leg red. Between C001-T-142 and C001-T-144 they would freeze the branch for C001-T-143 and C001-T-144 and miss their terminal tests. Meanwhile `test-windows-cli` keeps running the `cli_*` targets, so the fix gets non-blocking evidence through C001-T-140 to C001-T-144 | C001-T-139 (Order) |
| Q-d052order-01 (Round 28, "Go on with T-140"; critic CR-104) | C001-T-140 starts when C001-T-139's step 3 has ended: the fix committed, an outside-cause defect raised, or the time box used. It does not wait for P-01's decision on a stop or a defect: the Windows CLI job keeps a hang of the Windows `cli_*` targets out of the blocking legs, and a hang in a blocking leg is rerun under Q-d052blocking-01 (next row) | C001-T-139 (Order, stop rule), C001-T-140 (Preconditions), `handoff.md` rule "D-052 recurrence and the Windows CLI job", point 2 |
| Q-d052blocking-01 (Round 29, "Keep blocking, rerun counts"; critic CR-103) | The Windows CLI runs of `nfr002_latency` (its smoke run in the Windows step of `test`, its 50-run loop in the `nfr` job) are no `cli_*` targets and stay blocking, as do the Linux and macOS `cli_*` targets in `test`, `msrv` and `coverage`; "keeps a hang out of the blocking legs" holds for the Windows `cli_*` targets only. A hung attempt of a blocking leg is recorded in D-052 with its run ID and hang report and rerun by hand; its green rerun attempt counts as the all-green run or the `nfr` evidence of the other tasks, by "run ID / attempt", as for `test-windows-cli`. The counted runs of C001-T-139 keep their own rule, the counted-run rule of C001-T-139 "Counted runs" (critic CR-111): a CLI test that reaches its harness timeout in any job of a counted attempt resets the count and sends the task back to step 2, any other red leg resets it too (since Round 35 except a leg with an external cause and every test green, §4.11), and a re-run of failed jobs only is never a counted attempt. The `nfr008_kill` and `ts_0906` steps of `nfr` run even when `nfr002_latency` fails (`!cancelled()`), set by C001-T-093 in its step 5, a commit made at its place in the list before C001-T-140, after which its `done` run comes (critic CR-112), because the condition is no part of the split and stays after D-052 closes. Critic CR-107, CR-108 and CR-110 add the trigger and end of the temporary reproduction workflow (a `push` to the milestone branch with `paths` limited to its own file, as in f4e23e7, since a workflow off the default branch cannot be dispatched; new attempts by a re-run or a push that changes the file; removed when step 3 ends, after a stop too) and the list of the every-target check | C001-T-093 (Targets, step 5, Done when), C001-T-139 (Windows CLI job, Counted runs, Targets, stop rule), C001-RISK-021, `handoff.md` rule "D-052 recurrence and the Windows CLI job", points 3 to 5, `78-observability.md` (C001-NFR-002, C001-NFR-015) |

C001-T-139 rises from M to L: the Windows CLI job and its restore are new work, and the search of
steps 2 and 3 now has to end in a cause or a stop and repeats the full Windows test step (task file,
"Size"). No edge changes. The critical path returns to 44.5 days (§6, `40-work-breakdown.md`).
Rounds 28 and 29 change no edge and no estimate: the reruns cost CI time, the `!cancelled()`
condition is one line in a step C001-T-093 already changes, and re-adding the split after a hang
during the count reuses the first commit of C001-T-139.

### 4.9 D-057 fix (10-spec Rounds 53 to 55; 20-plan Rounds 30 and 31)
C001-T-139's steps 2 and 3 ended on 2026-12-07 with D-057: Git Bash, started on the runtime's
console, can take a console input record typed right after a Bash call. P-01 ruled "Fix in repo:
revise spec" (mailbox cnd-0014). The 10-spec revision (Rounds 53 and 54; G2 approved 2026-12-07)
added C001-REQ-0242, C001-REQ-0243, C001-REQ-0532 and C001-REQ-0775, and Round 55 answered D-058.
The architect recorded the mechanism in C001-ADR-013 and the test helper in C001-ADR-014. The rules
that bind the implementer are in `handoff.md`, "Defects D-052, D-053 and D-054" and "D-052
recurrence and the Windows CLI job".

| Decision | Plan change | Task |
|---|---|---|
| Q-winconsole-01 (Round 53, "All three"): Bash commands, key-helper runs and the session query start off the runtime's console | One rule in the process runner: `CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` with `JobObject`, feature `creation-flags`, no new crate (C001-ADR-013); the console checks of C001-TC-124 | C001-T-146 (L) |
| Q-helperinterrupt-01 (Round 54, "Interrupt ends it") | An interrupt or cancel stops a key-helper run and its tree; the turn's token reaches the setup hook through the internal `TurnStart` seam; a stopped run is no failed attempt | C001-T-145 (M), before C001-T-146 |
| Q-consoletest-01 (Round 54, "Safe flags + outside helper") | The console probe, reader and wrapper are one standalone package `tools/console-check/` with no dependency, built by a Windows-only step of `test` and by the test support, covered by extra `deny`, `fmt` and `clippy` commands (C001-ADR-014) | C001-T-146 |
| Q-winconsole-02 (Round 53, "100 under load") | Closing count of D-057 and D-052: 100 Windows jobs under CPU load without a hang on a commit with C001-T-146, before the restoring commit; then the 10 counted runs (`60-test-plan.md` §7, D-052 note). Edge C001-T-146 → C001-T-139. D-052 and D-057 close together when C001-T-139 is done | C001-T-139 (keeps L) |
| Q-d057count-01 (20-plan Round 31, "Full step, like the repro"; critic CR-113 to CR-116) | Each count job runs the full Windows test step under the CPU load of d052-repro (`cargo test --workspace --all-targets --no-fail-fast`, features of `test`, default threads, `cli_*` targets included), so a job without the fix would hang at the measured rate. The count counts green jobs; a hang, or a failing CLI test with no cause other than unread input shown, resets it; runner faults and cancelled jobs neither count nor reset. The count commit is the head a push changing `d057-count.yml` starts; the freeze of the count binds every task, C001-T-096 included; a return to step 2 removes the count workflow and uses the 2 h 01 min left of the time box (C001-T-139, "Closing count", "Time box and stop rule") | C001-T-139 (keeps L; about one working day of CI time) |
| Q-t141deviation-01 (20-plan Round 30, "Record in plan revision") | The Linux lock watch is declared in each test file that uses it (`#[cfg(target_os = "linux")]` with `#[path]`), not in `tests/support/mod.rs` (442d0b9) | C001-T-141, C001-T-142 (done; Targets corrected) |
| Q-d059-01 (20-plan Round 30, "Fix under T-143") | The ERR-DIAG-015 text of `start.rs` follows errors.md; one line, any old-text test brought along, named D-059 | C001-T-143 (Targets row; keeps L) |
| Q-d058-01 (10-spec Round 55, "Fix the scenario row") | Spec only; the C001-TS-1340 row 4 test fixed under C001-T-142 (6f5a6e7); D-058 closed 2026-12-07 | C001-T-142 (done) |

The revision adds two tasks (+3 person-days) and the edges C001-T-030, C001-T-049, C001-T-050 →
C001-T-145; C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-134, C001-T-145 → C001-T-146;
and C001-T-146 → C001-T-139. The critical path stays at 44.5 days (§6).

### 4.10 The Windows reader and the follow-ups of 2026-12-08 (20-plan Rounds 32 to 34; 10-spec Round 56)
The first attempt of C001-T-139's closing count was reset by a hang that D-057 does not explain.
A new step-2 box then gave a reading at the lost read: the CLI's line-mode console read missed
key events that were waiting (C001-T-139, Intent, "The Windows reader"). G2 of 2026-12-08
(a0dcb76) approved C001-IF-004, "Line reading on a Windows console", and C001-TS-0816 (D-062).
C001-ADR-015 records the reader and supersedes the Windows reader part of C001-ADR-010. The rules
that bind the implementer are in `handoff.md`: "Defects D-052, D-053 and D-054", "D-052
recurrence and the Windows CLI job", point 2, and "Mailbox and standing approval".

| Decision | Plan change | Task |
|---|---|---|
| Q-t145retry-01 (Round 32, "Allow under T-145") | `Driver::step` (the private retry driver of `retry.rs`) awaits a cancelled attempt instead of dropping it (bea2bce); a Targets row | C001-T-145 (done; keeps M) |
| Standing approval (Round 32, extracted instruction; mailbox `PROTOCOL.md`, "Who decides what") | The conductor decides small fixes that the approved spec and plan already require; each gets its Targets row in the next touch-up. Applied in cnd-0027 (C001-T-143), cnd-0036 (D-060, D-061 under C001-T-107) and cnd-0044 (C001-T-139) | `handoff.md` rule "Mailbox and standing approval" |
| cnd-0027 (standing approval) | `#[cfg_attr(not(unix), allow(dead_code))]` on the `@unix`-only helpers of `cli_resume_display.rs` (2871070); a Targets row | C001-T-143 (done; keeps L) |
| D-062 (P-01 ruling "Use a priced model", mailbox cnd-0038; spec G2 2026-12-08) | After G2, the C001-TS-0816 test uses "claude-haiku-5-5" and drops the `model.price_missing` filter of e707eae; that commit with a green `ci` run closes D-062 | C001-T-034 (done; one test-only commit) |
| Q-d052stop-02 (Round 33, "One more day of repro") | A new step-2 time box of 8 h for C001-T-139, 05:51Z to 13:51Z on 2026-12-08, used up with a reading at the lost read | C001-T-139 (keeps L; +1 calendar day) |
| Q-d052fix-01 (Round 34, "Rewrite Windows reader") | Step 3 fixes the CLI's Windows reader under C001-T-139, with a type-ahead regression test looped under load; a step-3 box of 2 working days from 2334c95; then the closing count and the counted runs as planned | C001-T-139 (keeps L; +2 calendar days) |
| Q-adr010-01 (Round 34, "Amend ADR-010, poll") | The reader polls the console event count about every 10 ms through the pinned `crossterm_winapi`; no crate, feature, console-mode change or `unsafe` code; the editor extras become a parity note; C001-ADR-015 | C001-T-139 |
| Q-minttyahead-01 (10-spec Round 56, "Read ahead on a pipe") | On Windows, a standard input that is no console reads ahead into the type-ahead queue (287a7ac); C001-RISK-016 updated | C001-T-139 |
| cnd-0044 (standing approval; C001-IF-004) | The line editor adds and echoes nothing for U+007F to U+009F; a unit test | C001-T-139 |

This update adds no task, no edge and no estimate change. C001-T-139's time boxes add about 3
working days to the calendar outside the sum of the estimates (§6).

### 4.11 External causes in counted runs and the defects closed on 2026-12-09 (20-plan Round 35)
C001-T-139's counted run 10 had every test green; only the `deny` job was red, for a crates.io
yank. P-01 waived that leg and asked that the plan let a count recover from an external failure
instead of restarting from 0. The rules that bind the implementer are in `handoff.md`, "D-052
recurrence and the Windows CLI job", points 2 and 4, and in C001-T-139, "Counted runs" and
"Closing count".

| Decision | Plan change | Task |
|---|---|---|
| Q-countedyank-01 (Round 35, option 2; extracted instruction 1) | Run 10 (48149211267 / 10) waived for D-052 and D-057 only; C001-T-139 done on d9de1a5; the lock fix 55881ad (`Cargo.lock` only, serde 1.0.230) green in `ci` 48185019326; D-052 and D-057 closed 2026-12-09 | C001-T-139 (done; Outcome, Targets row) |
| Q-countedyank-01 (extracted instruction 2) | Counted-run rule: a red leg with a cause outside the repository and every test green neither counts nor resets; the implementer classifies it with evidence and reports at once, an unclear case goes to P-01; a needed fix is a separate commit with its own green `ci` that carries the count on; a failing test, a harness timeout or a hang still resets. The full rule, with the P-01 gate for a larger fix, is `handoff.md`, "D-052 recurrence and the Windows CLI job", point 4, bullet "External cause" | C001-T-139, C001-RISK-021, `handoff.md` |
| Planner readings (Round 35) | Readings of the planner, not of P-01's instruction text; the G3 approval of this revision confirms them. (a) An attempt red for an external cause does not count, and does not break "in a row"; run 10 counted only through P-01's one-off waiver. Reason: the counted-run rule counts an attempt only when every job is green, and the waiver names run 10 alone. (b) A fix that needs more than `Cargo.lock` or a CI setup step (a manifest, product code or a test) goes to P-01 before it is committed. Reason: such a fix changes what the count measures, so whether the count may carry on across it is for P-01, not the implementer. (c) The exception extends to the closing count: a job red for an external cause with every test passed neither counts nor resets, and its fix commit carries the count on despite the freeze. Reason: the closing-count jobs meet the same external causes, and its count rule already lets a job without a failing test neither count nor reset; without the reading, only the freeze would reset it | C001-T-139, C001-RISK-021, `handoff.md` |
| cnd-0049 (standing approval; D-063, D-064) | Test-only fixes from the closing count: TS-0572's tree check matches process ID and creation time (a65c371); the concurrent-writers store test reads until both writers end (c32a32a); Targets rows | C001-T-146, C001-T-031 (done) |

This update adds no task, no edge and no estimate change.

### 4.12 D-065, D-066, observations O1 and O2, and the evaluation (20-plan Rounds 36 to 38; 10-spec Round 57)
The evaluation tasks ran on 2026-12-09 and raised D-065; the release reviews of C001-T-099 raised
D-066 (C001-DOD-032 failed) and two observations of the C001-DOD-017 review. The 10-spec revision
for D-066, O1 and O2 was approved at G2 on 2026-12-09 (e4173e5). The rules that bind the
implementer are in `handoff.md`, "Defects D-065 and D-066, observations O1 and O2, and the
evaluation".

| Decision | Plan change | Task |
|---|---|---|
| Q-evalformat-01 (Round 36, "Approve, Haiku 5.5"); API key only (cnd-0058 to cnd-0060) | Format runs on claude-haiku-5-5 on both sides; the runners take `--runs` and stop unless Claude Code reports the API key as its key source (e5a13b7); check choices decided under the standing approval (cnd-0057) | C001-T-109, C001-T-110 (done; Outcome, Targets rows) |
| Q-ev09-01 (Round 37, "Ask for the title"; D-065) | ev09 asks for the title of https://example.com; URL, check, proof and intent unchanged (06694b3); §9 corrected by the test designer; D-065 closes with this touch-up | C001-T-109 (done; keeps L) |
| Q-evcompact-01 (Round 37, "Deny rules + re-run") | ev13 denies Bash and Grep; ev14 denies Bash and asks to read each module in full; checks unchanged (62daf0b); a compact boundary on both sides in eval 48207305689 | C001-T-110 (done; keeps L) |
| Q-evalrun-01 (Round 38, "Approve, worst case $4.50") | One dispatch of 20 scenarios × 3 runs per side: ratio 100 %, eval 48241406090, $1.8575; ledger $2.60 of $80. The `eval.yml` full-history fix goes to `main` as a one-file pull request (cnd-0068) | C001-T-111 (done; Outcome, Targets row) |
| C001-T-112 step 1 (cnd-0064) | Closed `done` with "no rework needed"; its 2 days are not used | C001-T-112 (done) |
| Q-d066-01 (10-spec Round 57, "Route through the runner"; D-066) | The OS-version lookup goes through the process runner as the fourth start of C001-DOD-032: `cmd /D /C ver`, `unknown` for blank output, the first completed lookup reused and a stopped one not kept (C001-REQ-1113 to C001-REQ-1115); the lookup async on the caller's runtime, with no runtime and no thread of its own (C001-CON-15 rework, cnd-0068, standing approval; its visible change is the last row); the lookup seam as a non-default feature with `CommandExt::raw_arg`; C001-TS-1138 to C001-TS-1142 in C001-TC-125. fe20914 is the first commit. C001-T-099 re-runs the C001-DOD-032 review after the fix | C001-T-072 (done until the fix is reported; M to L: 17 scenarios and the async rework); C001-T-099 (re-review row) |
| Q-dod017obs-01 (10-spec Round 57, "Fix both"; O1, O2) | O1: errors.md "URLs in texts", rule 1 masks the ERR-CFG-016 value across the whole value, rule 2 (`://`) every other text in scope, `Debug` of `Options` masked by rule 2 (C001-IF-001 §3; cnd-0071), tool output unchanged. O2: the scrubber's secret list takes values added later, each key-helper key included. C001-NFR-003 adds URL user-info canary runs | C001-T-018 (done until the rows are reported; keeps M); C001-T-091 (same; keeps M) |
| Q-dodreview-01 (10-spec Round 57, "AI reviewers are fine") | Independent AI review agents count as reviewers other than the implementer for the DoD review records | C001-T-099 |
| Conductor decision under the standing approval (cnd-0068); for P-01 to confirm at G3 | After the C001-CON-15 rework of D-066, the first poll of a `query()` stream returns Pending; a start error still arrives as the stream's first item. No public signature and no spec statement changes; named in `CHANGELOG.md` [Unreleased]. P-01 confirms it with the G3 approval of this touch-up | C001-T-072 |

This update adds no task and no edge. C001-T-072 rises from M to L (+1 person-day): with
C001-TS-1138 to C001-TS-1142 it holds 17 scenarios, above the M bound of the sizing rule (§6), and
the rework touches the session start of the facade. C001-T-018 and C001-T-091 keep M. The
critical path stays at 44.5 days (`40-work-breakdown.md`).

## 5. Outcome rules for the "to verify" items
Every to-verify item of C001-ADR-001 to C001-ADR-010 and of the pseudo-terminal spike has a row. A
check that fails applies its rule; a failed check without a row stops the task (`blocked`) and goes
to the architect. A fallback applied before C001-T-100 runs is reflected in the wording of the
revised items. Kinds: **fallback** (applied by the implementer, architect writes the superseding
ADR or note), **stop: P-01** (task `blocked`, P-01 decides), **residual risk** (accepted with a
parity note and an architecture §6.1 entry, confirmed by P-01 at C001-T-100).

**Outcomes (C001-T-003, C001-T-004, C001-T-005, C001-T-103, all done on 2026-11-29).** The
evidence per check is in [`docs/dependencies.md`](../../../docs/dependencies.md) (repository root);
the "Outcome" sentence added to a row below names what was applied. Rows without one passed. In
short: every ADR crate passed except three checks — htmd failed the C001-T-005 gate (fallback
applied), `crossterm_winapi` has no flush method (fallback applied), and `nix` lacks the macOS
variant (residual risk accepted by P-01, Q-macoscase-01) — and `expectrl` dropped out of the
pseudo-terminal candidates on a RustSec advisory. The workspace MSRV is 1.98 (the `grep-*` crates
need at least 1.96).

**Dependency policy decided by P-01 during C001-T-003** (`docs/dependencies.md` "Decisions by
P-01"): (1) the `MIT-0` licence is allowed (permissive, OSI-approved; needed by `borrow-or-share`
under `jsonschema`), so C001-ADR-004 stands and `deny.toml` lists it; (2) a crate that declares no
`rust-version` passes the MSRV check when it builds on the MSRV toolchain, which job `msrv` checks
on every pull request. Both apply to every later crate addition.

**Crates added after C001-T-003** (recorded in `docs/dependencies.md`): `rcgen` 0.14.10 with the
ring backend, a dev-dependency of `oxigent-it` for the TLS page server, added by C001-T-064. The
architect's 2026-12-02 note under C001-ADR-009 (test root certificate) records this choice, so it
is an ADR choice like the others (plan critic CR-27). It passed the checks of the rows below.

| Check | Outcome rule | Kind | P-01 decision needed | Affects |
|---|---|---|---|---|
| Any pinned crate: `rust-version` above the workspace MSRV | Pin the newest version within the MSRV; if none exists, stop | stop: P-01 if no version fits (C001-NFR-010, C001-CON-17) | only if no version fits | every ADR crate |
| Any pinned crate: no `rust-version` declared | Passes when it builds on the MSRV toolchain (job `msrv`). **Outcome:** applied to htmd, lexopt, `crossterm_winapi`, `winapi-util`, `conpty` (P-01 decision 2) | policy | no (decided) | every ADR crate |
| Any crate: licence outside the allow list or copyleft | Architect supersedes the ADR with the next candidate of its options analysis; a permissive licence that P-01 adds to the allow list keeps the ADR. **Outcome:** `MIT-0` allowed (P-01 decision 1); no copyleft found | fallback | only if no candidate remains | every ADR crate |
| Any crate: open RustSec vulnerability or unmaintained advisory | Pin a fixed version; otherwise the ADR's named fallback or the next options-analysis candidate | fallback | only if no candidate keeps C001-CON-16 | every ADR crate |
| Any crate: API or feature names differ, behaviour the same | Use the pinned names; record them in `docs/dependencies.md`. **Outcome:** applied to reqwest (`tls_backend_preconfigured`), brush-parser (bash-mode `ParserOptions`), `nix` (`pathconf` behind features `fs` + `feature`) | fallback (no ADR change) | no | every ADR crate |
| Duplicate major versions (`nix`, hyper, rustls, `windows`) | Align versions; if impossible, a `deny.toml` skip naming the reason, architect informed. **Outcome:** one version each in the ADR set; `portable-pty` brings `nix` 0.28 for `oxigent-it` only; no release aligns, so `deny.toml` gets a `skip` entry naming the reason (C001-ADR-011 rules 6 and 7: C001-T-077 pins `portable-pty` 0.9.0 in the workspace manifest and adds the skip; C001-T-003 had recorded it as a candidate, not pinned) | fallback | no | C001-T-003, C001-T-077 |
| C001-ADR-001: ring advisory, or ring fails to build on the Windows MSVC runner | aws-lc-rs provider (RK-11 build cost recorded), `aws-lc-sys` ban lifted | fallback | no | C001-T-002, C001-T-011 |
| C001-ADR-001: `rustls-platform-verifier` unsuitable | `webpki-roots` | fallback | no | C001-T-011 |
| C001-ADR-001: reqwest 0.13 lacks `use_preconfigured_tls`, `dns_resolver`, `Proxy::custom` or `no_proxy` | Architect supersedes C001-ADR-001 with a hyper client on the connection seam, as C001-ADR-009 does for WebFetch | fallback | no | C001-T-011, C001-T-013 |
| C001-ADR-002: brush-parser fails the construct spike or offers no bash mode | `tree-sitter-bash`, superseding ADR by the architect. **Outcome:** not triggered; C001-T-004 adopted brush-parser 0.5.0 (every C001-IF-011 §4.1 construct passed) | fallback | no | C001-T-004, C001-T-039 |
| C001-ADR-003: `process-wrap` assigns the Job Object after spawn instead of starting the child suspended | Start handshake: the runner assigns the job, then writes one line to the child's standard input and closes it; the shell prologue reads it before the command runs; architect's superseding note on C001-ADR-003. If the handshake conflicts with C001-REQ-0502 (empty standard input), stop. **Outcome:** not triggered; `process-wrap` 11.0.0 starts the child suspended (architecture §6.1) | fallback; stop: P-01 on conflict (handshake revision or accepted residual risk) | only on conflict | C001-T-049, C001-T-100 |
| C001-ADR-003: no group signalling on Unix | `nix::sys::signal::killpg` directly (the ADR's own fallback) | fallback | no | C001-T-049 |
| C001-ADR-003: no Job Object wrapper or kill-on-drop | Architect re-evaluates C001-OA-007 with its next candidate | fallback | only if the next candidate needs `unsafe` | C001-T-049 |
| C001-ADR-004: `reqwest` or `resolve-file` reachable with default features off | Architect supersedes with `boon` (C001-OA-010 runner-up) | fallback | no | C001-T-020 |
| C001-ADR-004: no `regex`-crate pattern engine option | Pre-check every `pattern` and `patternProperties` value with the `regex` crate when the schema is compiled; a failure gives ERR-CFG-009 naming the pattern (item 6 outcome unchanged, no new crate). **Outcome:** not triggered; `jsonschema` 0.63.2 offers the option and reaches no resolver feature | fallback | no | C001-T-020 |
| C001-ADR-004: JSON-Schema-Test-Suite smoke failures | In a keyword C001-IF-012 §2 relies on: architect supersedes with `boon`; otherwise a parity note | fallback or residual risk | no | C001-T-020 |
| C001-ADR-004: `boon` proves actively maintained by several people | Near tie in C001-OA-010; architect may supersede | fallback | no | C001-T-020 |
| C001-ADR-005: htmd fails the robustness gate or is unmaintained | Own converter on `html5ever` under the same fixtures. **Outcome:** applied by C001-T-005 — own converter on the `html5ever` tokenizer, no tree, no recursion; C001-ADR-012 supersedes C001-ADR-005 | fallback | no | C001-T-005, C001-T-064 |
| C001-ADR-006: `TypesBuilder` accepts an unknown type silently | Own check of the type name against the type list before building (C001-REQ-0454 outcome unchanged) | fallback | no | C001-T-060 |
| C001-ADR-006: `require_git(false)` does not honour `.gitignore` outside a repository | Register `.gitignore` as a custom ignore file name of `ignore` | fallback | no | C001-T-060 |
| C001-ADR-006: `unsafe` count of the subtree | Record only, for the dependency review of C001-T-099 | record | no | C001-T-099 |
| C001-ADR-007: `lexopt` lacks a form (grouped short flags, `-Cdir`, `--flag=value`, `--`) | Own pre-processing of that form before `lexopt` | fallback | no | C001-T-078 |
| C001-ADR-007: a non-UTF-8 argument fails on Windows | Read that argument from `std::env::args_os` with own handling | fallback | no | C001-T-078 |
| C001-ADR-008: `nix::unistd::PathconfVar` lacks `_PC_CASE_SENSITIVE` on Apple targets | macOS `case_rule_at` returns `Unknown` (stricter outcome) until upstream adds it. **Outcome:** triggered; P-01 decided to stay on `Unknown` (Q-macoscase-01, 10-spec Round 12), recorded in C001-IF-011 §6 and architecture §6.1 | residual risk | decided (Q-macoscase-01) | C001-T-038 |
| C001-ADR-009: `url` parses a spelling of C001-TS-0624 or C001-TS-0652 differently from the C001-IF-012 §10 table | Own refusal of those spellings before parsing | fallback | no | C001-T-062 |
| C001-ADR-009: `idna` without the RUSTSEC-2024-0421 fix | Pin the fixed version (MSRV row if it does not fit) | fallback | no | C001-T-062 |
| C001-ADR-009: hyper offers no `CONNECT` upgrade API | Run the `CONNECT` exchange on the raw stream before TLS, in `web_fetch/proxy.rs`, no new crate | fallback | no | C001-T-063 |
| C001-ADR-009: reqwest 0.13 offers a full custom-connector hook | Candidate B of C001-OA-005 becomes competitive; architect re-evaluates C001-ADR-009 | fallback | no | C001-T-062 |
| C001-ADR-010: `crossterm_winapi` or `winapi` flagged by RustSec | None inside C001-CON-16; needs a constraint revision (C001-OA-009 sensitivity) | stop: P-01 | yes | C001-T-083 |
| C001-ADR-010: `winapi_util::console::mode` missing or not safe | Query the mode through `crossterm_winapi::ConsoleMode` on the standard-error handle; if neither offers a safe query, stop (treating every Windows terminal as "query failed" would write the restore sequence on consoles with virtual terminal processing off) | fallback; stop: P-01 if no safe query | only if no safe query | C001-T-083 |
| C001-ADR-010: `crossterm_winapi::Console` has no flush method | Event-level drain: read console input records until none are pending, counting Enter key-downs; if no safe read exists, stop (C001-CON-16). **Outcome:** triggered; a safe read exists, the event-level drain applies (C001-IF-004 "Terminal input") | fallback; stop: P-01 if no safe read | only if no safe read | C001-T-083 |
| C001-ADR-010: a partial line typed while no read is pending survives the console flush | Use the event-level drain above; if the partial line still survives, stop (accepted residual risk with a parity note, or a revision of C001-REQ-1244 for Windows consoles). **Outcome:** a C001-T-003 probe showed the event-level drain also removes a partial line; C001-T-083 confirms it on the CI runners | fallback; stop: P-01 if it survives | only if it survives | C001-T-083 |
| C001-ADR-010 and Q-mintty-01: `std::io::IsTerminal` does not report MSYS ptys as terminals | Q-mintty-01's premise fails: under mintty the app sees no terminal and denies prompts; stop (accept as a parity note, or revisit the rejected MSYS pty-name detection) | stop: P-01 | yes | C001-T-083 |
| Pseudo-terminal backend (C001-T-103, C001-ADR-011): candidate A `portable-pty` fails on a platform | Candidate B (`nix` `openpty` on Unix, a ConPTY wrapper crate on Windows), then C (`expectrl`); if none works on Windows without `unsafe` in the workspace, stop. **Outcome:** not triggered; `portable-pty` 0.9.0 works on the three runners (candidate B lacks a controlling terminal on Unix without `unsafe`; C fails `cargo deny`) | fallback; stop: P-01 if none works | only if none works | C001-T-077 |
| Windows CTRL_C_EVENT delivery: byte `0x03` on the ConPTY input does not raise it | ConPTY win32-input-mode encoding of Ctrl+C; if that fails, stop. **Outcome:** not triggered; `0x03` works when the test process does not inherit "ignore Ctrl+C" (C001-RISK-028) | fallback; stop: P-01 | only if both fail | C001-T-077, C001-T-088 |
| Windows CTRL_BREAK_EVENT delivery without `unsafe` in the workspace | Win32-input-mode encoding of Ctrl+Break, or a safe crate API; if neither, stop (a test-only helper outside the workspace with a reviewed `unsafe` call needs a C001-CON-16 decision; otherwise the Windows termination scenarios run manually with a recorded result). **Outcome:** the win32-input-mode encoding works (first mechanism; no stop) | fallback; stop: P-01 | only if neither works | C001-T-077, C001-T-088, C001-T-090 |
| C001-ADR-013 rule 2: the `creation-flags` feature of `process-wrap` 11.0.0 adds a crate or a `windows` feature | Stop: a new crate or feature needs a P-01 decision (C001-CON-13); the task is `blocked` and the architect is told | stop: P-01 | yes | C001-T-146 |
| C001-ADR-013 rule 6, items 2 and 3: the job does not empty when the tree ends (the shell's console host included), or the Windows loop of C001-NFR-002 fails with the flag | Rule 7: defect against C001-T-146, task `blocked`; P-01 chooses candidate B of C001-OA-014 (`DETACHED_PROCESS` through the same wrapper) or a stop; the flag is never switched without that decision | stop: P-01 | yes | C001-T-146, C001-T-139 |
| C001-ADR-013 rule 4: Windows ignores `CREATE_NO_WINDOW` together with another flag (Win32 documentation, to verify) | Record only: the runner sets no other flag, so the check confirms rule 4 | record | no | C001-T-146 |
| C001-ADR-014 rule 3: the hand-written `GetConsoleProcessList` declaration is wrong | The must-fail step of C001-T-146 (step 1) shows it; correct the declaration against the Win32 documentation, no dependency added | fallback | no | C001-T-146 |
| C001-ADR-014 rule 6: the `clippy` run with `--target x86_64-pc-windows-msvc` does not work on Linux | Move it into the Windows build step of `test`, with the `clippy` component added there | fallback | no | C001-T-146 |

## 6. Effort and calendar
146 tasks: 18 S, 58 M, 70 L, about 207 person-days at S = ½ day, M = 1 day, L = 2 days. Under
Q-staffing-01 one implementer builds the milestones strictly in sequence, so the calendar is the sum
of the estimates, about 205 working days, plus the time boxes P-01 set for C001-T-139 on
2026-12-08 beyond its L estimate: about 208 working days (C001-T-100's 2 days are spec-writer and
planner effort; C001-T-112's 2 days are used only when the evaluation falls short, and on
2026-12-09 they were not used: C001-T-112 closed with "no rework needed", §4.12). C001-T-072 rose
from M to L on 2026-12-09 for the D-066 follow-up (§4.12). C001-T-100 has a calendar
allowance of up to 5 working days for the spec critic review and the G2 and G3 re-approvals, of
which C001-T-006 to C001-T-008 overlap 4; a longer wait adds directly to the calendar
(C001-RISK-014). The spec revision for defects D-012, D-013 and D-019 to D-037 runs while C001-M-05
is built. Only a wait for its re-approvals beyond the last other C001-M-05 task adds to the calendar
(C001-RISK-029); an overrun of C001-T-134, C001-T-135 or C001-T-087 adds too (C001-RISK-031).
C001-T-134 and C001-T-135 finished within their estimates on 2026-12-05 (1e3b0b2, 377c966); the
rule still applies to C001-T-087 in C001-M-06.

**Sizing rule.** A task with up to 12 scenarios and ordinary implementation is at most M; 13 to 24
scenarios, or a large implementation, is L; a task above 24 scenarios, or above 2 days for another
reason, is split. A scenario task that only writes tests on code that exists counts like any other
task, because the hand-off writes every scenario as a test first.

| Milestone (§3) | Tasks | S | M | L | Person-days |
|---|---|---|---|---|---|
| Foundation | 11 | 1 | 6 | 4 | 14.5 |
| Model client and agent loop | 30 | 4 | 11 | 15 | 43 |
| Permissions, settings and workspace trust | 20 | 2 | 8 | 10 | 29 |
| Built-in tools | 29 | 6 | 8 | 15 | 41 |
| Sessions, compaction and prompts | 14 | 0 | 5 | 9 | 23 |
| CLI app | 16 | 4 | 6 | 6 | 20 |
| Hardening, NFR evidence, CLI session additions and release readiness | 26 | 1 | 14 | 11 | 36.5 |
| Total | 146 | 18 | 58 | 70 | 207 |

**History.** The first re-estimation after the plan review raised the figure from about 121 to
151.5 person-days: tasks with more than 12 scenarios moved from M to L, C001-T-002, C001-T-096 and
C001-T-097 were split, and the spikes, the early-evidence tasks and the rework slot were added. The
plan re-review of the spec revision (critic CR-12 and CR-14) moved scenarios to the first task that
can run them. That raised the figure by 25.5 person-days:
- scenario tasks C001-T-113 to C001-T-118 split from C001-T-023, C001-T-027, C001-T-028 and C001-T-029;
- C001-T-119 to C001-T-121 for the permission scenarios of C001-M-03;
- C001-T-122 split from C001-T-052, C001-T-123 from C001-T-064, C001-T-124 from C001-T-073 and C001-T-074;
- C001-T-029, C001-T-050 and C001-T-067 raised from M to L, and C001-T-047, C001-T-071 and C001-T-095 from S to M;
- C001-T-042 lowered from L to M, because its scenarios moved to C001-T-121.

The fix verification (critic CR-19 and CR-20, `60-test-plan.md` §11 items 50 to 63) added 2.5
person-days, from 177 to 179.5:
- C001-T-036 raised from S to L (7 to 20 scenarios: the trust-filter scenarios of the tasks
  C001-T-032 to C001-T-035 moved there); C001-T-032 and C001-T-033 lowered from M to S (their layer-outcome
  scenarios moved to C001-T-035 and C001-T-036, module-level checks remain). Net +0.5. The item 63
  fallback (the nine trust scenarios to C001-T-047) is not used;
- C001-T-056 and C001-T-081 raised from M to L, because each lists 13 scenarios (sizing rule above).
  Net +2.

The spec revision of 2026-12-02 (§4.4) added 5 person-days, from 179.5 to 184.5: C001-T-125 to
C001-T-129 and C001-T-132 at S, C001-T-130 and C001-T-131 at M, all in C001-M-04. The resumed
tasks keep their estimates; C001-T-030 reaches 24 scenarios, the top of L.

Its Rounds 21 and 22 and critic CR-43 to CR-51 (§4.4) added 1 person-day, from 184.5 to 185.5:
C001-T-131 rose from M to L (eight scenarios, but the WebSearch error-block change of
Q-websearcherr-01, a new test proxy for the `CONNECT` 407 row of C001-TS-0693 and tests in five
files of three crates: "a large implementation"). C001-TS-1253 and C001-TS-1257 moved from
C001-T-078 to C001-T-087; C001-T-046 gains a comment-only step.

Its Round 23 follow-up (§4.4) saved 1 person-day, from 185.5 to 184.5: C001-T-078 fell from L to M
(6 scenarios and the parse-step unit tests left after its run scenarios moved); C001-T-079 keeps L
at 24 scenarios, the top of L; C001-T-081 keeps L with 14 and C001-T-087 with 23; C001-T-130 keeps
M with three scenarios, the two-form builder and the one-variant ask-rule change in the engine.

Its Round 24 and the 20-plan Round 7 (Q-redirfix-01, plan critic CR-23) added 1 person-day, from
184.5 to 185.5: C001-T-133 at M in C001-M-05 fixes defects D-012 and D-013 after their spec
revision. Its scenarios are defined by that revision; one person-day is the estimate of the option
P-01 chose in Q-redirfix-01. If the revision defines more than 12 scenarios, the sizing rule above raises the task
to L. Q-ts0790-01 changes one assertion of C001-TS-0790 in C001-T-046, which keeps L. The plan
critic fixes CR-22, CR-24 and CR-25 add a schema copy to C001-T-126, file paths to C001-T-050, a
precondition to C001-T-051 and the edge C001-T-030 → C001-T-132, with no change to any estimate.

The re-mapping for defects D-014 and D-015 (Rounds 25 and 26) adds C001-TS-01112 to C001-TS-01114
and the schema copy to C001-T-125 and moves C001-TS-02096 within C001-T-127 to module level, with no
estimate change: three of the six C001-T-125 scenarios already pass, and no production code remains.

The revision for defects D-016 to D-018 (Rounds 27 and 28, critic CR-61 to CR-75, §4.4) added
0.5 person-day, from 185.5 to 186. C001-T-070 rose from S to M: the fork's copy at the first
turn's setup and the retry of a partial copy are more than half a day. The scenario moves leave
the other estimates as they were:
- C001-T-067 keeps L at 14 scenarios: it loses C001-TS-0906 and C001-TS-0909, gains C001-TS-0947
  and C001-TS-0948, and its code changes are small changes to code built at `6b9b7b8`;
- C001-T-069 keeps L with 16 scenarios (C001-TS-0906, C001-TS-0909 and C001-TS-0946 added);
- C001-T-074 keeps L with 16 (the compaction-summary part of C001-TS-0908 added);
- C001-T-068 keeps M with its 12 scenarios and the lookup and lock rules of the revision.

The revision for defects D-012, D-013 and D-019 to D-037 (§4.5) added 4 person-days, from 186 to
190:
- C001-T-133 keeps M: six scenarios (C001-TS-07509 to C001-TS-07514), one branch of the
  suggestion step, one matcher kind, the brace escape and the parse-back check;
- C001-T-134 at L: 21 scenarios, the top band of the sizing rule, two confirmation runs, a test
  helper binary and changes across the adapter, the matcher, the engine and the process runner;
- C001-T-135 at L: 8 scenarios and 2 rows, but a large implementation (a new gate input for the
  start directory, option spellings over the whole read-only table, the repository walk and the
  Windows name rules).
P-01 chose two tasks over one (Q-t133split-01) and no third task (Q-bashgapsfix-01). Both L tasks
sit at the top of the 2-day cap; C001-RISK-031 holds the rule for an overrun.

The critic's re-review (Rounds 36 to 38, critic CR-76 to CR-91) changes no estimate:
- C001-T-133 keeps M: the same six scenarios, with 11 rows moved to C001-T-134 (critic CR-90);
- C001-T-134 keeps L at 23 whole scenarios (C001-TS-07543 and C001-TS-07544 split from two of its
  own), inside the 13-to-24 band, plus 20 rows of six earlier scenarios in its own test cases and
  D-037 in `redirect.rs` (24 whole scenarios after Round 39, below). P-01 kept one task with the overrun rule (Q-t134size-01, Round 36); the
  added work raises the chance that the rule applies, which C001-RISK-031 already rates high;
- C001-T-135 keeps L: rows 8 and 10 to 12 of C001-TS-07532 and the data of C001-TS-07533 are new
  data in C001-TC-115, and the walk and include changes are small parts of the repository check.

The plan update for critic CR-36 to CR-43 changes no estimate. C001-T-134 keeps L: the third
confirmation run (session-query format and `/cygdrive` on `win-gb`), the named shells of the D-023
run and the per-process D-031 tests add test work and at most one drive-form branch in
`path.rs` › `from_git_bash`, no scenario; the task stays at the top of the cap, under the overrun
rule of C001-RISK-031. C001-T-135 keeps L: the `ToolHandler` method is the start-directory input it
already carried.

The plan update for D-038 to D-041 (Round 39, §4.5) changes no estimate. C001-T-134 keeps L at 24
whole scenarios, the top of the 13-to-24 band: C001-TS-07545 is new; rows 6 and 7 of
C001-TS-07537, rows 18 and 19 of C001-TS-07520 and rows 2 and 3 of C001-TS-07518 are new or changed
data in existing test cases. The step 1 outcome removes the `/cygdrive` branch, D-040 is a weight in
the existing nesting scan and D-039 needs no code. The planner's judgement of 2026-12-05 (task file,
"Size after Round 39") is that the split rule of C001-RISK-031 does not apply yet; the split line,
if the 2 days run out, is the Windows block of the session query.

The plan update for D-042 (20-plan questions-log Round 8, Q-t079placement-01; rule in
`handoff.md`) moves six C001-T-079 scenarios to the tasks that build their parts and changes no
estimate and no edge. C001-T-079 keeps L at 19 scenarios, built; C001-T-081 keeps L at 15 and
C001-T-084 at 16. C001-T-087 reaches 26 entries, above the split threshold of the sizing rule;
P-01 kept it as one L task under the overrun rule of C001-RISK-031 (Q-t087size-01, 20-plan
questions-log Round 9), so no estimate changes. Critic CR-49 moved C001-TS-1209 and C001-TS-1210
from C001-T-079 to C001-T-081 as well (Q-clidenials-01, Round 10), with no estimate change:
C001-T-079 keeps L at 17 scenarios and C001-T-081 keeps L at 17.

The plan update for D-043 (20-plan questions-log Round 11, Q-t081placement-01; rule in
`handoff.md`) and for the D-044 follow-ups of the spec revision approved at G2 in 6a38655 (10-spec
questions-log Rounds 40 and 41) changes no estimate:
- C001-T-081 keeps L at 15 scenarios, built (e48a65e). C001-TS-1216 moves to C001-T-084 and
  C001-TS-1224 to C001-T-085. The standard-error steps of C001-TS-1215 and C001-TS-1223, and the
  exit-status step of C001-TS-1215 (Q-ts1215exit-01, Round 12), move to C001-T-087;
- C001-T-084 keeps L at 17 scenarios. C001-T-085 keeps L at 16;
- C001-T-087 reaches 28 entries (25 whole scenarios and three partial entries) and one Windows
  unit check. P-01 kept it one L task at that count (Q-t087size-02, Round 12), as at 26 entries
  (Q-t087size-01); the added steps and the check assert code that its steps build anyway. The
  overrun rule of C001-RISK-031 still applies;
- C001-T-083 keeps M. Its resumed work is test-only: the `#[cfg(unix)]` gate, the injectable
  terminal check of standard error, the `pty` capture mode of the harness (standard input and
  standard error on the pseudo-terminal, standard output captured apart; critic CR-53), the Windows
  checks (4) and (5) and the ConPTY probe on the binary as built (Q-ctrlwindowsmeasure-01;
  Q-ctrlmeasureprobe-01, Round 12), whose part (a) measures that mode before C001-T-084 uses it;
- C001-T-086 and C001-T-106 each gain one Windows unit check of check (5), and C001-T-088 gains two
  such checks plus the interrupted-turn run of C001-NFR-011, all test-only. They keep L, M and M.

One edge is added: C001-T-081 → C001-T-084, because C001-TS-1216 needs the `json` renderer.
C001-T-085 reaches the renderer through C001-T-084, and C001-T-087 and C001-T-088 already depend
on C001-T-081. In the dependency view, C001-T-081 (ends on day 29) replaces C001-T-083 (ends on
day 28) before C001-T-084. The critical path therefore grows from 39.5 to 40.5 days. The calendar
(sum of estimates) does not change, and C001-T-081 is already built.

The plan update for D-045 (spec revision approved at G2 in cabdf92; Q-ctrlwindows-01 and
Q-continuet084-01, 10-spec questions-log Round 42; rule "Escaping on Windows" in `handoff.md`)
changes no estimate and no edge:
- C001-T-106 keeps M. C001-TS-1301 and C001-TS-1302 become `@unix`; it gains the C001-TS-1301,
  C001-TS-1302 and C001-TS-1318 inputs of the Windows escaping check (one table-driven unit test)
  and the CR-before-LF removal of the C001-TS-1301 test (critic CR-108), all test code;
- C001-T-087 keeps L at 28 entries. C001-TS-1320 and C001-TS-1321 become `@unix`; it gains the
  C001-TS-1320 and C001-TS-1321 inputs of the escaping check and the exit-3 run of check (5) beside
  its `<F>` run. Neither adds production code, so the overrun rule of C001-RISK-031 still covers it;
- C001-T-086 keeps L and gains the C001-TS-1303 input of the escaping check (critic CR-111);
- C001-T-082 (done) needs no change: its `cli_escape.rs` holds only the usage-error test, and the
  home tasks write the four scenario tests under `#[cfg(unix)]`.

Every task that writes an input has the writer in its closure: C001-T-106 the permission handler
through C001-T-085, C001-T-086 the trust handler it builds, C001-T-087 the diagnostics sink and the
exit-code mapping it builds; the injection seams come from C001-T-083 in each closure.

The plan update for D-046 (20-plan questions-log Rounds 13 to 15; D-047 and D-048, 10-spec
questions-log Round 43; 20-plan questions-log Round 16; rule "Placement sweep" in `handoff.md`)
changes no estimate:
- C001-T-084 keeps L at 14 scenarios: C001-TS-1310 and C001-TS-1324 move to C001-T-106, the
  approval rows of C001-TS-1314 to C001-T-085 and its trust row to C001-T-086. b87b7a5 built its
  steps 1, 2 and 4 to 7 with the 14 entries passing; its step 3 (queue hook and prompt-answer
  bypass, C001-REQ-1245) is not built, so it stays open until step 3 and its module tests are done
  (Q-t084step3-01; critic CR-68). L always included step 3, so the estimate and the critical path
  do not change; the conductor closes D-046 when C001-T-084 is done;
- C001-T-085 keeps L at 17 entries and builds the prompt preamble with the ERR-CLI-009 notice
  (critic CR-64), which C001-T-086 reuses;
- C001-T-106 keeps M at 10 scenarios plus the re-run step of C001-TS-1294 (critic CR-67), test
  code only, with a control run of that re-run without the allow rule (critic CR-72); C001-T-086
  keeps L at 18 entries; C001-T-088 keeps M (C001-TS-1289 expects 130; C001-TS-1289, C001-TS-1280
  and C001-TS-1291 run in `bypassPermissions` with the opt-in flag, spec CR-116).

One edge is added: C001-T-087 → C001-T-086 (Q-t086edge-01), off the critical path
(`40-work-breakdown.md`).

The plan update for the scenario sweep of 2026-12-06 (`.sdd/_notes/chg001-scenario-sweep-2026-12-06.md`;
20-plan questions-log Round 17; spec G2 065fd8e) adds 1.5 person-days, from 190 to 191.5:
- C001-T-096 rises from M to L (+1): the forwarding recording gateway, the approval probe, the
  cost estimate with the shared $80 ceiling and its spend ledger, and the isolated, version-checked
  oracle setup (SW-C-02, SW-C-03, SW-C-05) are more than one day on top of the runner. It lies on
  the critical path, which grows from 40.5 to 41.5 days (`40-work-breakdown.md`);
- C001-T-136 is new at S in C001-M-06 (+0.5): the turn-start proxy merge on Windows (a code fault
  found during the sweep), with edges C001-T-034 → C001-T-136, C001-T-047 → C001-T-136 and
  C001-T-136 → C001-T-101, off the critical path.

The other sweep rows change Targets, steps and Done-when only, with no estimate change. C001-T-090,
C001-T-093 and C001-T-094 gain CI flags and code-level settings. C001-T-095 keeps M: its new items
are a script, CI steps and the removal of three attributes. C001-T-097 keeps M and reuses the
budget and isolation parts of C001-T-096. C001-T-107 to C001-T-110 stay at L with new driver and
check details. C001-T-089, C001-T-091 and C001-T-092 lose scenarios that other tasks run.

The plan critic's re-review of that update (CR-74 to CR-82; 20-plan questions-log Round 18) adds 1
person-day, from 191.5 to 192.5:
- C001-T-137 is new at M in C001-M-06 (+1; Q-sweepcli-01, CR-74). It builds the canonical `<home>`
  and the end_turn "OK" answer of the revised CAP-12 test setup in the shared CLI test support and
  brings the done tests of 14 revised CAP-12 scenarios to their wording. Its edges are C001-T-085,
  C001-T-086, C001-T-087 and C001-T-106 → C001-T-137 → C001-T-101, off the critical path
  (`40-work-breakdown.md`). The done tasks keep their reports;
- D-050 (Q-d050-01, "Accept as built") moves C001-TS-1302 and C001-TS-1328 to `#[cfg(unix)]` unit
  tests of the permission and trust handlers, already built. C001-T-086 and C001-T-106 keep their
  estimates.

The other findings change Targets, steps and Done-when only. C001-T-090 gains the decision rule
for runs near 1 s and the Windows PID lookup (CR-75). C001-T-095 moves the pinned compile-fail step
to the `msrv` job (CR-76) and fixes the features and component of `coverage-doctests` (CR-80).
C001-T-096 gains the bundle attributes and the expected-token field (CR-77, CR-81). C001-T-097,
C001-T-109 and C001-T-110 gain the check proof of 3 solved variants and 1 wrong answer, with ev08
and ev19 as bundles (CR-79). C001-T-136 also fixes the `env` merge of `settings/merge.rs` (CR-78).
None of them changes an estimate.

The plan update for defect D-051 (20-plan questions-log Round 19, Q-d051-01, "Skip real_api_", and
Round 20, Q-slownfr-01, "Second rule nfr_loop") adds 0.5 person-day, from 192.5 to 193:
- C001-T-138 is new at S in C001-M-06 (+0.5). The `slow-tests` job skips every test whose name
  contains `real_api_`, so the opt-in smoke tests of C001-T-105 no longer fail it without a key,
  and every test whose name contains `nfr_loop`, so the release-timed NFR loops run only in the
  `nfr` job; it renames the 200-run loop of C001-TS-0906 (C001-T-069) to carry `nfr_loop`. Its
  edges are C001-T-069, C001-T-102 and C001-T-105 → C001-T-138 → C001-T-101, off the critical path
  (`40-work-breakdown.md`). C001-T-069, C001-T-102 and C001-T-105 keep their reports;
- the naming rules are the `handoff.md` rules "Real-API test names (D-051)" and "NFR loop test
  names (Q-slownfr-01)". C001-T-096, C001-T-097 and C001-T-107 to C001-T-112 name the first in
  their "Done when"; C001-T-090 and C001-T-093 name the second in their Targets and "Done when";
  no estimate changes.

The plan update for the CLI session additions and defects D-052 to D-054 (§4.6; 10-spec
questions-log Rounds 48 to 51; 20-plan questions-log Round 21) adds 9 person-days, from 193 to
202, all in C001-M-07:
- C001-T-140 at L (+2) and C001-T-141 at M (+1): the two SDK functions. CAP-09 defines 28
  scenarios for them, above the split threshold of 24, so they are two tasks along the test cases
  of `60-test-plan.md` §4.8: the content, order and lookup failures with 22 scenarios, and the
  reads-only guarantees and start checks with 6 scenarios, two of them in a child process and one
  with 200 resumes;
- C001-T-142 at L (+2): the listing, 23 scenarios near the top of the 13-to-24 band, with the schema
  copy and the two C001-NFR-011 listing runs;
- C001-T-143 at L (+2): the resume display, 15 scenarios, four of them through the capture seam;
- C001-T-144 at M (+1): the session line, 7 scenarios and the Windows check of C001-TS-1374; the
  code is one flag and one write at the end paths that exist;
- C001-T-139 at M (+1): the D-052 investigation, time-boxed to its day (task file, "Size").

C001-T-093 keeps M with the one-call fix of D-053 (its failing mode check is already written), and
C001-T-096 keeps L with the gateway rewrite mode of D-054. C001-T-098 and C001-T-099 keep M: the
docs and review items of the additions are a few more entries in work they do anyway. The critical
path grows from 41.5 to 44.5 days (`40-work-breakdown.md`, last paragraph before the C001-T-100
note).

The plan update for the spec critic fixes CR-127 to CR-139 (§4.6; 10-spec questions-log Round 52;
20-plan questions-log Round 22) changes no estimate:
- C001-T-144 keeps M at 9 scenarios and 27 rows. The read-back check is one call, and the
  conversation code already takes its session through a trait (C001-T-084), which gains the
  session ID for the `conversation_end_` tests of C001-TS-1383;
- C001-T-142 keeps L at 24 scenarios, the top of the 13-to-24 band, and C001-T-141 keeps M at 7;
  the inotify helper is a small test module on a pinned crate;
- C001-T-143 keeps L at 15 scenarios. It now also builds the `pty` mixed modes with their preflight
  and the `mock-api` hold step (`60-test-plan.md` §2 `pty` row, §11 item 83), which the plan had not
  yet placed in a task, and brings done CLI tests up to date for the resume display; C001-T-144
  does the same for the session line. Both are test code; C001-RISK-034 watches the 1.5 × trigger;
- C001-T-096 keeps L: the thinking removal is a second rewrite of the same body.
Two edges are added, C001-T-140 → C001-T-144 and C001-T-143 → C001-T-144, both off the chain
(`40-work-breakdown.md`).

The plan update for the plan critic's re-review CR-89 to CR-96 (20-plan questions-log Round 23,
Q-d052repro-01) changes no estimate and no edge:
- C001-T-139 keeps M: the counted-run rule and the no-reproduction outcome (dropped in Round 26,
  §4.8) define when it ends,
  and the counted runs cost CI time, not implementer time; the hang report on the three further
  timeout paths and the third self-test are part of the half day of step 1;
- C001-T-096 keeps L: edd6dfe built most of it, and the harness-failure stop and the
  prompt-request precondition are two runner checks of the same record;
- C001-T-144 keeps M: the end routine moves the error line and the restore that `main.rs` ›
  `line_based` writes today and adds the session line; C001-T-143 keeps L with the display wired
  into `run.rs` › `single_turn`; C001-T-142 keeps L with its listing signals in its own module;
- step 1 of C001-T-142, the schema copy, is committed first after G3 under that task's ID, the
  one exception to the list order (`handoff.md`, rule "Schema copies"), with no new edge.

The plan update for D-055 (§4.7; 20-plan questions-log Round 24, Q-d055-01, Q-d055evidence-01,
Q-oracleroute-01) changes no estimate and no task count. It removes the edges C001-T-139 →
C001-T-142, C001-T-139 → C001-T-143 and C001-T-139 → C001-T-144 and adds the edge C001-T-144 →
C001-T-139. C001-T-139 keeps M: its step 1 is built and its step 2 done (superseded by §4.8: step
2 runs again since Round 26; the counted-run commit is the restoring commit since Round 27), and
its counted runs cost CI time; the early-commit cases of Q-t139early-01 (Round 25) change no edge and no estimate.
C001-T-142 now starts after C001-T-137 (day 38) instead of C001-T-139 (day 39), so the critical
path falls from 44.5 to 43.5 days (`40-work-breakdown.md`). Under serial milestones the calendar,
the sum of the estimates, stays at about 200 working days; the wait for the 10 counted runs, during
which no commit lands on the branch, adds CI time at the end of C001-T-139.

The plan update for the D-052 recurrence (§4.8; 20-plan questions-log Rounds 26 and 27,
Q-d052recur-01, Q-d052windows-01) adds 1 person-day, from 202 to 203, and no task and no edge:
- C001-T-139 rises from M to L. Step 1 (half a day) is built. The Windows CLI job and its restoring
  commit add about a quarter of a day. Steps 2 and 3 keep their time box of one working day, the
  reproduction attempts of the full Windows test step included, and now end in a cause, an
  outside-cause defect or a stop, since the "not reproduced" end is dropped. That is about 1¾
  days, within the L cap;
- C001-T-139 follows C001-T-144 (day 41) in the dependency view and now ends on day 43, so the
  chain C001-T-144 → C001-T-139 → C001-T-099 → C001-T-101 is the critical path again at 44.5 days
  (`40-work-breakdown.md`). In the schedule, its first commit and steps 2 and 3 run before
  C001-T-140, and only step 4 (the restoring commit and the counted runs, CI time) runs after
  C001-T-144;
- the other tasks keep their estimates: the evidence wording of C001-T-093, C001-T-094, C001-T-096
  and C001-T-140 to C001-T-144 changes no work.

The plan update for 20-plan questions-log Rounds 28 and 29 (Q-d052order-01, Q-d052blocking-01;
plan critic CR-103 to CR-109; §4.8) changes no estimate, no edge and no task count. C001-T-093
keeps M with the `!cancelled()` condition of two `nfr` steps; C001-T-139 keeps L, since the
push trigger and removal of its reproduction workflow, the every-target list and the split
restored after a hang during the count reuse work it already does. Reruns of hung blocking legs
cost CI time, not implementer time. The critical path stays at 44.5 days and the calendar at about
201 working days.

The plan update for the D-057 fix (§4.9; 10-spec questions-log Rounds 53 to 55; 20-plan
questions-log Round 30) adds 3 person-days, from 203 to 206, and two tasks, both in C001-M-07:
- C001-T-145 at M (+1): the interrupt and cancel of a key-helper run, three scenarios with seven
  rows, a token through the setup hook and a stopped outcome in the helper run;
- C001-T-146 at L (+2): one creation flag in the runner, but six Windows console checks with a
  parent and child process each, the helper program with three roles, its CI build and coverage
  steps, and two verifications on the Windows runner;
- C001-T-139 keeps L: the count workflow of its closing count reuses the step 2 workflow, and the
  100 jobs cost CI time. Since Q-d057count-01 (Round 31) each job runs the full Windows test step
  under load; an attempt of 10 such jobs took about 45 min in d052-repro, so the 10 attempts, one
  at a time, take about one working day of CI time, not of implementer time. C001-T-141,
  C001-T-142 and C001-T-143 keep their estimates (a Targets correction and a one-line fix).

The critical path stays at 44.5 days: C001-T-145 ends on day 24 after C001-T-050, and C001-T-146
on day 35 after C001-T-090, long before C001-T-139 starts on day 41 after C001-T-144
(`40-work-breakdown.md`). The calendar grows by the 3 days to about 204 working days; the 100 jobs
of the closing count add about one working day of CI time before the restoring commit of
C001-T-139, outside the sum of the estimates, as the wait for the counted runs does.

The plan update of 2026-12-08 (§4.10; 20-plan questions-log Rounds 32 to 34, 10-spec
questions-log Round 56) adds no task, no edge and no estimate change. Two P-01 time boxes take
C001-T-139 above the 2 days of the sizing rule: 8 h for step 2 (Q-d052stop-02) and 2 working days
for step 3 (Q-d052fix-01), about 3 working days beyond the 1¾ days of its L estimate. The task is
not split, because P-01 placed both boxes in it and its step-3 work is under way under its ID. It
stays L in the table, and the 3 days add to the calendar of C001-M-07 outside the sum of the
estimates, as the CI time of its closing count does: about 207 working days. The critical path by
estimate stays at 44.5 days (`40-work-breakdown.md`).

The critical path of `40-work-breakdown.md` (44.5 days since C001-T-139 rose to L for the D-052
recurrence; 43.5 days from the D-055 reorder until then; 44.5 days from the plan update for the CLI session additions until then, unchanged by the Round 52 fixes and by the CR-89 to CR-96 fixes; 41.5 days since C001-T-096 rose to L in the sweep update, unchanged by C001-T-137 and C001-T-138; 40.5 days from the D-043 edge until then) shows the dependency chain only. Risks are
in `70-risks.md`, pre-releases and rollback in `75-rollout.md`.
