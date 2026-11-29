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
  `C001-ADR-011`, which the architect writes). Every failed check applies the outcome rule of its §5
  row: a named fallback, "stop and raise to P-01", or an accepted residual risk with a parity note.
  No task picks a new library on its own.
- **One spec revision after Foundation (Q-specrev-01).** C001-T-100 closes M-01: with the crate
  facts, the spikes and the gate settled, P-01 revises the spec once for every item of §4, decides
  the open sub-cases of §4.2 and confirms the 26 spec assumptions. The tasks whose behaviour a
  revised item changes depend on C001-T-100; the others cite it. C001-T-100 never slips into a later
  milestone.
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
| Sessions, compaction and prompts after the tools | Compaction re-injects recent files from Read and Write; project context loads on Read's directory touch | C001-REQ-1008, C001-REQ-1110 |
| CLI app last among features | The app uses only the public crates and exercises them end to end | C001-DEC-004, C001-NFR-013 |
| Prompt-level CLI scenarios in the tasks that build the prompts | Escaping and terminal-state scenarios need the prompts; C001-T-082 and C001-T-083 verify at module level | Critic CR-3 |
| NFR evidence, oracle and evaluation in the last milestone | Their methods need the full runtime and the binary | `30-nfr/nfr.md` |

## 3. Milestones
Exit criteria name the test cases of `60-test-plan.md` §4; a scenario that one milestone's
capability defines but a later task runs (C001-TS-0762 in C001-TC-059, C001-TS-0811 in C001-TC-080)
is part of the later milestone's exit.

| ID | Name | Goal | Exit criterion | Tasks |
|---|---|---|---|---|
| C001-M-01 | Foundation | A building, gated workspace with protocol types, settled dependencies and a revised spec | CI is green on Linux, macOS, Windows and the Windows job without Git Bash with every pull-request gate of C001-T-002, and the jobs of C001-T-102 pass with their skip notices; C001-TC-001 to C001-TC-006 pass (C001-TC-001 on `linux` for the message enum); `docs/dependencies.md` records an outcome for every ADR check, every pseudo-terminal candidate, both spikes and the gate, each failed check with its §5 outcome rule applied; C001-T-100 is done (G2 and G3 approved again, `C001-ADR-011` accepted) | C001-T-001, C001-T-002, C001-T-102, C001-T-003, C001-T-004, C001-T-005, C001-T-103, C001-T-100, C001-T-006, C001-T-007, C001-T-008 |
| C001-M-02 | Model client and agent loop | `query()` and `Client` run multi-step custom-tool loops against the mocked model client and the mock Messages API server | C001-TC-007 to C001-TC-028 pass in CI on the three platforms; the `bench` report of C001-T-104 names the p95 of scenarios (a) and (b) (information only); the `api-smoke` run of C001-T-105 passed once against the real API | C001-T-009, C001-T-010, C001-T-011, C001-T-012, C001-T-013, C001-T-014, C001-T-015, C001-T-016, C001-T-017, C001-T-018, C001-T-019, C001-T-020, C001-T-021, C001-T-022, C001-T-023, C001-T-024, C001-T-025, C001-T-026, C001-T-027, C001-T-028, C001-T-029, C001-T-030, C001-T-104, C001-T-105 |
| C001-M-03 | Permissions, settings and workspace trust | The permission engine decides every call in the order of C001-REQ-0715; settings layers and trust apply; updates save atomically | C001-TC-029 to C001-TC-045 pass on the three platforms, the `@case-insensitive-fs` blocks on Windows and macOS and the `@case-sensitive-fs` blocks on Linux, C001-TS-0714 in `test-linux-root`; the interim gate is removed | C001-T-031, C001-T-032, C001-T-033, C001-T-034, C001-T-035, C001-T-036, C001-T-037, C001-T-038, C001-T-039, C001-T-040, C001-T-041, C001-T-042, C001-T-043, C001-T-044, C001-T-045, C001-T-046, C001-T-047 |
| C001-M-04 | Built-in tools | The eight built-in tools are offered by default with their C001-IF-013 schemas | C001-TC-046 to C001-TC-067 pass on the three platforms (C001-TS-0762 in C001-TC-059 included); C001-TC-047 and the shell-not-found runs pass in the job without Git Bash; C001-TC-051 and C001-TC-064 pass in the latest `slow-tests` run; the real-API WebSearch run of C001-T-065 is recorded or its defect raised | C001-T-048, C001-T-049, C001-T-050, C001-T-051, C001-T-052, C001-T-053, C001-T-054, C001-T-055, C001-T-056, C001-T-057, C001-T-058, C001-T-059, C001-T-060, C001-T-061, C001-T-062, C001-T-063, C001-T-064, C001-T-065, C001-T-066 |
| C001-M-05 | Sessions, compaction and prompts | Sessions persist and resume; compaction works end to end; system prompt and project context are built | C001-TC-068 to C001-TC-077 pass in CI on the three platforms | C001-T-067, C001-T-068, C001-T-069, C001-T-070, C001-T-071, C001-T-072, C001-T-073, C001-T-074, C001-T-075, C001-T-076 |
| C001-M-06 | CLI app | The `oxigent` binary meets C001-IF-004 on the public crates only | C001-TC-078 to C001-TC-090 pass against the binary through the PTY harness on the three platforms (C001-TS-0811 in C001-TC-080 included), C001-TC-081 in the job without Git Bash; 100 % of the `json` and JSON-lines records validate (C001-DOD-026); the metadata check passes (C001-DOD-028) | C001-T-077, C001-T-078, C001-T-079, C001-T-080, C001-T-081, C001-T-082, C001-T-083, C001-T-084, C001-T-085, C001-T-106, C001-T-086, C001-T-087, C001-T-088 |
| C001-M-07 | Hardening, NFR evidence and release readiness | Every NFR and DoD item has its evidence | C001-TC-091 to C001-TC-101 have recorded evidence; C001-DOD-013 to C001-DOD-036 each have recorded evidence; every library crate has ≥ 80 % line coverage; `sdd trace 001` shows every requirement traced to a passing test; the change is archived (C001-T-101) | C001-T-089, C001-T-090, C001-T-091, C001-T-092, C001-T-093, C001-T-094, C001-T-095, C001-T-096, C001-T-107, C001-T-108, C001-T-097, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-098, C001-T-099, C001-T-101 |

## 4. Spec-revision items (recorded by C001-T-100)
The approved spec is not changed by this plan. Under Q-specrev-01 one spec revision, C001-T-100 at
the end of C001-M-01, records every item below once C001-T-003 has verified the crate facts. The
Targets of C001-T-100 list the spec files per item; `60-test-plan.md` §10 lists the scenarios.
"Depends" means the task waits for C001-T-100; "cites" means the ADR already binds the task and the
revision only records the rule.

### 4.1 Decided by P-01 (questions-log Rounds 4 to 6) or bound by an approved ADR
| # | Item and decision | Source | Answer | Affects | Link to C001-T-100 |
|---|---|---|---|---|---|
| 1 | C001-IF-012 §9, C001-IF-001 §11, CAP-05: the final working directory of a Bash command is reported through a per-command temporary file whose path is passed in an environment variable, not file descriptor 3 (which needed `unsafe` `pre_exec` on Unix, C001-CON-16, and failed with Git Bash) | C001-ADR-003 | Q-bashcwd-01 (Round 4) | C001-T-052, C001-T-053, C001-T-099 | C001-T-052 depends |
| 2 | C001-IF-012 §10, CAP-06, `errors.md`: WebFetch caps the page body at 10 MiB on the direct and the proxy path; a larger body gives a `too_large` error result | C001-ADR-005, C001-ADR-009 | Q-webfetchbody-01 (Round 4) | C001-T-064 | depends |
| 3 | C001-IF-012 §10, C001-REQ-0618: WebFetch decodes the `charset` declared in `Content-Type` with `encoding_rs`; invalid sequences become U+FFFD | C001-ADR-005, C001-ADR-009 | Q-webfetchcharset-01 (Round 4) | C001-T-064 | depends |
| 4 | C001-IF-014 §2, CAP-02, CAP-12, `errors.md`: a proxy variable that is not an `http` or `https` URL is a configuration error naming the variable and never its value, never retried | C001-ADR-001 | Q-proxyscheme-01 (Round 5) | C001-T-011, C001-T-013, C001-T-087 | C001-T-011 depends |
| 5 | C001-IF-014 §2, C001-REQ-0629: the same check runs in the shared proxy rule function at every evaluation; a turn-start reload that introduces the value fails the next turn with the same error; WebFetch's opt-in proxy path gives the same error, not `network_failure` | C001-ADR-001 point 4, C001-ADR-009 point 4 (superseded on this point) | Q-proxyscheme-02 (Round 6) | C001-T-011, C001-T-047, C001-T-063 | C001-T-011 depends; C001-T-047 and C001-T-063 depend through it |
| 6 | C001-IF-004: under Git Bash's mintty without a pseudo console, a failed console-mode query on a terminal handle counts as interpreting control sequences (restore sequence written); the input flush is best-effort | C001-ADR-010 | Q-mintty-01 (Round 5) | C001-T-083 | depends |
| 7 | C001-IF-012 §2, C001-REQ-0303: JSON Schema `$ref` resolution in memory only, no validator network or file access; an external `$ref` fails ERR-CFG-009 | C001-ADR-004 item 5 | Q-specrev-01 (Round 4) | C001-T-020 | depends |
| 8 | C001-IF-012 §2, C001-REQ-0303: a `pattern` that needs look-around or backreferences fails ERR-CFG-009 naming the pattern (parity note against the reference) | C001-ADR-004 item 6 | Q-specrev-01 | C001-T-020, C001-T-099 | depends |
| 9 | Constraints and C001-NFR-004: no workspace crate installs a process-wide rustls `CryptoProvider`; `aws-lc-sys` is banned while ring is the provider | C001-ADR-001 | Q-specrev-01 | C001-T-002, C001-T-011 | C001-T-002 cites (it precedes the revision); C001-T-011 depends |
| 10 | C001-COMP-005: third-party parser types stay inside the Bash-analysis adapter | C001-ADR-002 | Q-specrev-01 | C001-T-039 | depends |
| 11 | Architecture §6.1: process-tree residual risks (`setsid` escape, uninterruptible sleep, no Unix group clean-up when the host dies) and the Job Object assignment outcome of C001-T-003 | C001-ADR-003 | Q-specrev-01 | C001-T-049, C001-T-099 | cites |
| 12 | C001-REQ-0449: parity note that `.gitignore` is honoured outside git repositories, unlike ripgrep's default | C001-ADR-006 | Q-specrev-01 | C001-T-060, C001-T-099 | C001-T-060 depends; C001-T-099 cites |
| 13 | C001-IF-004: on Windows the CLI's stdin reader keeps no cooked console read pending while a turn runs (binds C001-REQ-1243, C001-REQ-1244) | C001-ADR-010 | Q-specrev-01 | C001-T-084 | cites (depends through C001-T-083) |
| 14 | The 26 `[ASSUMPTION: …]` markers of the approved spec: P-01 confirms each or replaces it with a decided text | `10-spec/85-open-items.md` | Critic CR-9; C001-RISK-017 | Tasks building an assumption (C001-T-046, C001-T-069, C001-T-065 and others) | P-01 confirms during C001-T-100 |

### 4.2 Open sub-cases (planner proposals; P-01 decides during C001-T-100)
These cases are not covered by any P-01 answer. No task decides them before C001-T-100 is done; the
tasks that need them implement the recorded answer.

| # | Open case | Planner's proposal | Affects |
|---|---|---|---|
| O-1 | Bash directory report when none is written: the command ended before the epilogue, ended with `exit` (row "cd sub && exit 0" of C001-TS-0519), or deleted or emptied the file | The directory stays unchanged and no notice is given | C001-T-052 |
| O-2 | WebFetch charset: no label, an unknown label, a byte-order mark against the header label, an HTML `<meta charset>` declaration | UTF-8 for no or an unknown label; the byte-order mark wins; `<meta charset>` not read | C001-T-064 |
| O-3 | A proxy value without a scheme, such as `proxy.local:3128` | The same configuration error, matching the absolute-URL rule of C001-REQ-0237 | C001-T-011, C001-T-047, C001-T-063 |

### 4.3 Architect follow-ups (written before the G3 re-approval of C001-T-100)
- C001-ADR-009 point 4 still gives `network_failure` for an unsupported proxy scheme; Q-proxyscheme-02
  replaced that outcome (item 5). A superseding note or ADR records it.
- `C001-ADR-011`: pseudo-terminal backend and Windows console control events for the CLI test harness,
  from the C001-T-003 candidate facts and the C001-T-103 spike (outcome rules in §5). C001-T-077
  depends on C001-T-103 and starts only with `C001-ADR-011` accepted.
- Any superseding ADR that a §5 fallback needs.

Revising the approved spec puts 20-plan in the stale state; C001-T-100 includes the plan update and
the G3 re-approval (risk C001-RISK-014).

## 5. Outcome rules for the "to verify" items
Every to-verify item of C001-ADR-001 to C001-ADR-010 and of the pseudo-terminal spike has a row. A
check that fails applies its rule; a failed check without a row stops the task (`blocked`) and goes
to the architect. A fallback applied before C001-T-100 runs is reflected in the wording of the
revised items. Kinds: **fallback** (applied by the implementer, architect writes the superseding
ADR or note), **stop: P-01** (task `blocked`, P-01 decides), **residual risk** (accepted with a
parity note and an architecture §6.1 entry, confirmed by P-01 at C001-T-100).

| Check | Outcome rule | Kind | P-01 decision needed | Affects |
|---|---|---|---|---|
| Any pinned crate: `rust-version` above the workspace MSRV | Pin the newest version within the MSRV; if none exists, stop | stop: P-01 if no version fits (C001-NFR-010, C001-CON-17) | only if no version fits | every ADR crate |
| Any crate: licence outside the allow list or copyleft | Architect supersedes the ADR with the next candidate of its options analysis | fallback | only if no candidate remains | every ADR crate |
| Any crate: open RustSec vulnerability or unmaintained advisory | Pin a fixed version; otherwise the ADR's named fallback or the next options-analysis candidate | fallback | only if no candidate keeps C001-CON-16 | every ADR crate |
| Any crate: API or feature names differ, behaviour the same | Use the pinned names; record them in `docs/dependencies.md` | fallback (no ADR change) | no | every ADR crate |
| Duplicate major versions (`nix`, hyper, rustls, `windows`) | Align versions; if impossible, a `deny.toml` skip naming the reason, architect informed | fallback | no | C001-T-003 |
| C001-ADR-001: ring advisory, or ring fails to build on the Windows MSVC runner | aws-lc-rs provider (RK-11 build cost recorded), `aws-lc-sys` ban lifted | fallback | no | C001-T-002, C001-T-011 |
| C001-ADR-001: `rustls-platform-verifier` unsuitable | `webpki-roots` | fallback | no | C001-T-011 |
| C001-ADR-001: reqwest 0.13 lacks `use_preconfigured_tls`, `dns_resolver`, `Proxy::custom` or `no_proxy` | Architect supersedes C001-ADR-001 with a hyper client on the connection seam, as C001-ADR-009 does for WebFetch | fallback | no | C001-T-011, C001-T-013 |
| C001-ADR-002: brush-parser fails the construct spike or offers no bash mode | `tree-sitter-bash`, superseding ADR by the architect | fallback | no | C001-T-004, C001-T-039 |
| C001-ADR-003: `process-wrap` assigns the Job Object after spawn instead of starting the child suspended | Start handshake: the runner assigns the job, then writes one line to the child's standard input and closes it; the shell prologue reads it before the command runs; architect's superseding note on C001-ADR-003. If the handshake conflicts with C001-REQ-0502 (empty standard input), stop | fallback; stop: P-01 on conflict (handshake revision or accepted residual risk) | only on conflict | C001-T-049, C001-T-100 |
| C001-ADR-003: no group signalling on Unix | `nix::sys::signal::killpg` directly (the ADR's own fallback) | fallback | no | C001-T-049 |
| C001-ADR-003: no Job Object wrapper or kill-on-drop | Architect re-evaluates C001-OA-007 with its next candidate | fallback | only if the next candidate needs `unsafe` | C001-T-049 |
| C001-ADR-004: `reqwest` or `resolve-file` reachable with default features off | Architect supersedes with `boon` (C001-OA-010 runner-up) | fallback | no | C001-T-020 |
| C001-ADR-004: no `regex`-crate pattern engine option | Pre-check every `pattern` and `patternProperties` value with the `regex` crate when the schema is compiled; a failure gives ERR-CFG-009 naming the pattern (item 6 outcome unchanged, no new crate) | fallback | no | C001-T-020 |
| C001-ADR-004: JSON-Schema-Test-Suite smoke failures | In a keyword C001-IF-012 §2 relies on: architect supersedes with `boon`; otherwise a parity note | fallback or residual risk | no | C001-T-020 |
| C001-ADR-004: `boon` proves actively maintained by several people | Near tie in C001-OA-010; architect may supersede | fallback | no | C001-T-020 |
| C001-ADR-005: htmd fails the robustness gate or is unmaintained | Own converter on `html5ever` under the same fixtures | fallback | no | C001-T-005, C001-T-064 |
| C001-ADR-006: `TypesBuilder` accepts an unknown type silently | Own check of the type name against the type list before building (C001-REQ-0454 outcome unchanged) | fallback | no | C001-T-060 |
| C001-ADR-006: `require_git(false)` does not honour `.gitignore` outside a repository | Register `.gitignore` as a custom ignore file name of `ignore` | fallback | no | C001-T-060 |
| C001-ADR-006: `unsafe` count of the subtree | Record only, for the dependency review of C001-T-099 | record | no | C001-T-099 |
| C001-ADR-007: `lexopt` lacks a form (grouped short flags, `-Cdir`, `--flag=value`, `--`) | Own pre-processing of that form before `lexopt` | fallback | no | C001-T-078 |
| C001-ADR-007: a non-UTF-8 argument fails on Windows | Read that argument from `std::env::args_os` with own handling | fallback | no | C001-T-078 |
| C001-ADR-008: `nix::unistd::PathconfVar` lacks `_PC_CASE_SENSITIVE` on Apple targets | macOS `case_rule_at` returns `Unknown` (stricter outcome) until upstream adds it | residual risk | yes, later: stay on `Unknown` or revise C001-IF-011 §6 for a probe (C001-ADR-008) | C001-T-038 |
| C001-ADR-009: `url` parses a spelling of C001-TS-0624 or C001-TS-0652 differently from the C001-IF-012 §10 table | Own refusal of those spellings before parsing | fallback | no | C001-T-062 |
| C001-ADR-009: `idna` without the RUSTSEC-2024-0421 fix | Pin the fixed version (MSRV row if it does not fit) | fallback | no | C001-T-062 |
| C001-ADR-009: hyper offers no `CONNECT` upgrade API | Run the `CONNECT` exchange on the raw stream before TLS, in `web_fetch/proxy.rs`, no new crate | fallback | no | C001-T-063 |
| C001-ADR-009: reqwest 0.13 offers a full custom-connector hook | Candidate B of C001-OA-005 becomes competitive; architect re-evaluates C001-ADR-009 | fallback | no | C001-T-062 |
| C001-ADR-010: `crossterm_winapi` or `winapi` flagged by RustSec | None inside C001-CON-16; needs a constraint revision (C001-OA-009 sensitivity) | stop: P-01 | yes | C001-T-083 |
| C001-ADR-010: `winapi_util::console::mode` missing or not safe | Query the mode through `crossterm_winapi::ConsoleMode` on the standard-error handle; if neither offers a safe query, stop (treating every Windows terminal as "query failed" would write the restore sequence on consoles with virtual terminal processing off) | fallback; stop: P-01 if no safe query | only if no safe query | C001-T-083 |
| C001-ADR-010: `crossterm_winapi::Console` has no flush method | Event-level drain: read console input records until none are pending, counting Enter key-downs; if no safe read exists, stop (C001-CON-16) | fallback; stop: P-01 if no safe read | only if no safe read | C001-T-083 |
| C001-ADR-010: a partial line typed while no read is pending survives the console flush | Use the event-level drain above; if the partial line still survives, stop (accepted residual risk with a parity note, or a revision of C001-REQ-1244 for Windows consoles) | fallback; stop: P-01 if it survives | only if it survives | C001-T-083 |
| C001-ADR-010 and Q-mintty-01: `std::io::IsTerminal` does not report MSYS ptys as terminals | Q-mintty-01's premise fails: under mintty the app sees no terminal and denies prompts; stop (accept as a parity note, or revisit the rejected MSYS pty-name detection) | stop: P-01 | yes | C001-T-083 |
| Pseudo-terminal backend (C001-T-103, `C001-ADR-011`): candidate A `portable-pty` fails on a platform | Candidate B (`nix` `openpty` on Unix, a ConPTY wrapper crate on Windows), then C (`expectrl`); if none works on Windows without `unsafe` in the workspace, stop | fallback; stop: P-01 if none works | only if none works | C001-T-077 |
| Windows CTRL_C_EVENT delivery: byte `0x03` on the ConPTY input does not raise it | ConPTY win32-input-mode encoding of Ctrl+C; if that fails, stop | fallback; stop: P-01 | only if both fail | C001-T-077, C001-T-088 |
| Windows CTRL_BREAK_EVENT delivery without `unsafe` in the workspace | Win32-input-mode encoding of Ctrl+Break, or a safe crate API; if neither, stop (a test-only helper outside the workspace with a reviewed `unsafe` call needs a C001-CON-16 decision; otherwise the Windows termination scenarios run manually with a recorded result) | fallback; stop: P-01 | only if neither works | C001-T-077, C001-T-088, C001-T-090 |

## 6. Effort and calendar
112 tasks: 13 S, 53 M, 46 L, about 151.5 person-days at S = ½ day, M = 1 day, L = 2 days. Under
Q-staffing-01 one implementer builds the milestones strictly in sequence, so the calendar is the sum
of the estimates: about 150 working days (C001-T-100's 2 days are spec-writer and planner effort;
C001-T-112's 2 days are used only when the evaluation falls short). C001-T-100 has a calendar
allowance of up to 5 working days for the spec critic review and the G2 and G3 re-approvals, of
which C001-T-006 to C001-T-008 overlap 4; a longer wait adds directly to the calendar
(C001-RISK-014). The re-estimation after the plan review (tasks with more than 12 scenarios moved
from M to L, splits of C001-T-002, C001-T-096 and C001-T-097, the spikes, early-evidence tasks and
the rework slot) raised the earlier figure of about 121 person-days. The critical path of
`40-work-breakdown.md` (37.5 days) shows the dependency chain only. Risks are in `70-risks.md`,
pre-releases and rollback in `75-rollout.md`.
