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
  C001-T-119 to C001-T-121 in C001-M-03, C001-T-122 to C001-T-124 in C001-M-04 and C001-M-05). No
  task depends on a task of a later milestone.
- **Oracle and evaluation stay opt-in.** `@oracle` scenarios (C001-T-096, C001-T-107, C001-T-108)
  and the C001-NFR-016 evaluation (C001-T-097, C001-T-109 to C001-T-112) run only in manual jobs with
  secrets; each functional task leaves its `@oracle` scenario to them. C001-T-112 is a time-boxed
  prompt rework slot, used only when the evaluation falls short.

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
| NFR evidence, oracle and evaluation in the last milestone | Their methods need the full runtime and the binary | `30-nfr/nfr.md` |

## 3. Milestones
Exit criteria name the test cases of the "Test cases" column of `60-test-plan.md` §8, which are the
test-case ranges of §4 plus the test cases numbered outside them (C001-TC-102 to C001-TC-105,
C001-TC-107, C001-TC-108) and the extensions that tasks of the same milestone add. A test case meets
the exit only when its extending tasks of that milestone are done. A scenario that one milestone's
capability defines but a later task runs (for example C001-TS-0762 in C001-TC-059, C001-TS-0811 in
C001-TC-080, the Bash-output steps of C001-TS-0856 and C001-TS-0857) is part of the later
milestone's exit. If this table and §8 disagree, §8 wins and the planner corrects this table.

| ID | Name | Goal | Exit criterion | Tasks |
|---|---|---|---|---|
| C001-M-01 | Foundation | A building, gated workspace with protocol types, settled dependencies and a revised spec | CI is green on Linux, macOS, Windows and the Windows job without Git Bash with every pull-request gate of C001-T-002, and the jobs of C001-T-102 pass with their skip notices; C001-TC-001 to C001-TC-006 pass, C001-TC-003, C001-TC-005 and C001-TC-006 with their module-level checks (C001-TC-001 on `linux` for the message enum); C001-TC-105 passes on the three platforms (D-001); `docs/dependencies.md` records an outcome for every ADR check, every pseudo-terminal candidate, both spikes and the gate, each failed check with its §5 outcome rule applied; C001-T-100 is done (G2 and G3 approved again, C001-ADR-011 accepted) | C001-T-001, C001-T-002, C001-T-102, C001-T-003, C001-T-004, C001-T-005, C001-T-103, C001-T-100, C001-T-006, C001-T-007, C001-T-008 |
| C001-M-02 | Model client and agent loop | `query()` and `Client` run multi-step custom-tool loops against the mocked model client and the mock Messages API server | C001-TC-007 to C001-TC-028, C001-TC-103 and C001-TC-107 pass in CI on the three platforms, each with its extensions of this milestone (C001-T-023, C001-T-024, C001-T-029, C001-T-030 and C001-T-113 to C001-T-118); the `bench` report of C001-T-104 names the p95 of scenarios (a) and (b) (information only); the `api-smoke` run of C001-T-105 passed once against the real API | C001-T-009, C001-T-010, C001-T-011, C001-T-012, C001-T-013, C001-T-014, C001-T-015, C001-T-016, C001-T-017, C001-T-018, C001-T-019, C001-T-020, C001-T-021, C001-T-022, C001-T-023, C001-T-113, C001-T-024, C001-T-025, C001-T-026, C001-T-027, C001-T-114, C001-T-028, C001-T-115, C001-T-116, C001-T-029, C001-T-117, C001-T-118, C001-T-030, C001-T-104, C001-T-105 |
| C001-M-03 | Permissions, settings and workspace trust | The permission engine decides every call in the order of C001-REQ-0715; settings layers and trust apply; updates save atomically | C001-TC-029 to C001-TC-045 pass on the three platforms with their extensions of this milestone (C001-T-036 and C001-T-046 for C001-TC-029, with C001-TS-0809 and C001-TS-0837; C001-T-035 and C001-T-036 for C001-TC-030 and C001-TC-031; C001-T-036 for C001-TC-032 and C001-TC-033; C001-T-047 for C001-TC-034, with C001-TS-0831 and without the key-helper parts, which count in C001-M-04, and for C001-TC-044, with C001-TS-0798; C001-T-119 to C001-T-121 for C001-TC-035 to C001-TC-042, C001-T-119 with C001-TS-0608 and C001-TS-0609 for C001-TC-042; C001-T-046 for C001-TC-043, with C001-TS-0764, C001-TS-0788 and C001-TS-0794), and the C001-T-120 extension of C001-TC-005 passes; the `@case-insensitive-fs` blocks on Windows and macOS and the `@case-sensitive-fs` blocks on Linux, C001-TS-0714 and the root row of C001-TS-0721 in `test-linux-root`; built-in tools of the permission scenarios as stand-ins (`60-test-plan.md` §8 rule 3); the interim gate is removed | C001-T-031, C001-T-037, C001-T-038, C001-T-039, C001-T-040, C001-T-041, C001-T-042, C001-T-043, C001-T-045, C001-T-044, C001-T-032, C001-T-033, C001-T-034, C001-T-035, C001-T-036, C001-T-046, C001-T-119, C001-T-120, C001-T-121, C001-T-047 |
| C001-M-04 | Built-in tools | The eight built-in tools are offered by default with their C001-IF-013 schemas | C001-TC-046 to C001-TC-067, C001-TC-102, C001-TC-104 and C001-TC-108 pass on the three platforms (C001-TS-0762 in C001-TC-059 included), each with its extensions of this milestone (C001-T-122 for C001-TC-052, C001-T-123 for C001-TC-065); the C001-T-053 extension of C001-TC-045 (C001-TS-0856 and C001-TS-0857 with their Bash-output steps), the C001-T-064 extension of C001-TC-006 and the C001-T-050 extensions of C001-TC-015 and C001-TC-034 (the key-helper parts of C001-TS-0830, C001-TS-0832 and C001-TS-0848, with a real script helper) pass; C001-TC-047 and the shell-not-found runs pass in the job without Git Bash; C001-TC-051 and C001-TC-064 pass in the latest `slow-tests` run; the real-API WebSearch run of C001-T-065 is recorded or its defect raised | C001-T-048, C001-T-049, C001-T-050, C001-T-051, C001-T-053, C001-T-052, C001-T-122, C001-T-054, C001-T-055, C001-T-056, C001-T-057, C001-T-058, C001-T-059, C001-T-060, C001-T-061, C001-T-062, C001-T-063, C001-T-064, C001-T-123, C001-T-065, C001-T-066 |
| C001-M-05 | Sessions, compaction and prompts | Sessions persist and resume; compaction works end to end; system prompt and project context are built | C001-TC-068 to C001-TC-077 pass in CI on the three platforms with their extensions of this milestone (C001-T-124 for C001-TC-074), and the C001-T-124 extension of C001-TC-024 passes | C001-T-067, C001-T-068, C001-T-069, C001-T-070, C001-T-071, C001-T-072, C001-T-073, C001-T-074, C001-T-124, C001-T-075, C001-T-076 |
| C001-M-06 | CLI app | The `oxigent` binary meets C001-IF-004 on the public crates only | C001-TC-078 to C001-TC-090 pass against the binary through the PTY harness on the three platforms (C001-TS-0811 in C001-TC-080 and C001-TS-0823 in C001-TC-088 included; C001-TC-084 and C001-TC-085 with every extending task done), the Windows leg of the `test` job starting `cargo test` from PowerShell (C001-ADR-011 rule 5), C001-TC-081 in the job without Git Bash; 100 % of the `json` and JSON-lines records validate (C001-DOD-026); the metadata check passes (C001-DOD-028) | C001-T-077, C001-T-078, C001-T-079, C001-T-080, C001-T-081, C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-106, C001-T-086, C001-T-087, C001-T-088 |
| C001-M-07 | Hardening, NFR evidence and release readiness | Every NFR and DoD item has its evidence | C001-TC-091 to C001-TC-101 have recorded evidence, C001-TC-092 with the Windows CLI variants run from PowerShell in ConPTY mode (C001-T-090); the C001-T-095 extension of C001-TC-003 (C001-TS-01055) passes; C001-DOD-013 to C001-DOD-036 each have recorded evidence; every library crate has ≥ 80 % line coverage; `sdd trace 001` shows every requirement traced to a passing test; the change is archived (C001-T-101) | C001-T-089, C001-T-090, C001-T-091, C001-T-092, C001-T-093, C001-T-094, C001-T-095, C001-T-096, C001-T-107, C001-T-108, C001-T-097, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-098, C001-T-099, C001-T-101 |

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

## 6. Effort and calendar
124 tasks: 11 S, 52 M, 61 L, about 179.5 person-days at S = ½ day, M = 1 day, L = 2 days. Under
Q-staffing-01 one implementer builds the milestones strictly in sequence, so the calendar is the sum
of the estimates: about 177.5 working days (C001-T-100's 2 days are spec-writer and planner effort;
C001-T-112's 2 days are used only when the evaluation falls short). C001-T-100 has a calendar
allowance of up to 5 working days for the spec critic review and the G2 and G3 re-approvals, of
which C001-T-006 to C001-T-008 overlap 4; a longer wait adds directly to the calendar
(C001-RISK-014).

**Sizing rule.** A task with up to 12 scenarios and ordinary implementation is at most M; 13 to 24
scenarios, or a large implementation, is L; a task above 24 scenarios, or above 2 days for another
reason, is split. A scenario task that only writes tests on code that exists counts like any other
task, because the hand-off writes every scenario as a test first.

| Milestone (§3) | Tasks | S | M | L | Person-days |
|---|---|---|---|---|---|
| Foundation | 11 | 1 | 6 | 4 | 14.5 |
| Model client and agent loop | 30 | 4 | 11 | 15 | 43 |
| Permissions, settings and workspace trust | 20 | 2 | 8 | 10 | 29 |
| Built-in tools | 21 | 0 | 7 | 14 | 35 |
| Sessions, compaction and prompts | 11 | 1 | 4 | 6 | 16.5 |
| CLI app | 13 | 2 | 4 | 7 | 19 |
| Hardening, NFR evidence and release readiness | 18 | 1 | 12 | 5 | 22.5 |
| Total | 124 | 11 | 52 | 61 | 179.5 |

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

The critical path of `40-work-breakdown.md` (39.5 days) shows the dependency chain only. Risks are
in `70-risks.md`, pre-releases and rollback in `75-rollout.md`.
