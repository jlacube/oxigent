---
id: "C001-PLAN-HANDOFF"
artifact: plan/handoff
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Hand-off to the implementer

## Reading order

Paths are relative to `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/` unless they start with `.sdd/`.

1. `.sdd/_constitution/constitution.md`: principles (safe Rust, explicit errors, minimal
   dependencies), quality bar, global DoD, forbidden technologies.
2. `10-spec/00-index.md`, then `10-spec/10-context/` (scope, constraints C001-CON-01 to C001-CON-11)
   and `10-spec/60-architecture/constraints.md` (C001-CON-12 to C001-CON-19).
3. The capability folders `10-spec/20-capabilities/CAP-01-…` to `CAP-12-…`: `requirements.md` and
   `acceptance.md` of the capability your task implements.
4. `10-spec/30-nfr/nfr.md`, `10-spec/50-interfaces/` (the C001-IF documents your task names),
   `10-spec/60-architecture/architecture.md` and `10-spec/70-dod.md`.
5. `20-plan/20-decisions/ADR-001-…` to `ADR-010-…`, C001-ADR-011 (pseudo-terminal backend and
   Windows console control events, from C001-T-103) and C001-ADR-012 (own HTML converter;
   supersedes C001-ADR-005), both written by the architect under C001-T-100: the binding library
   and mechanism choices. Then `docs/dependencies.md` (repository root): the verified crate facts and
   the outcome of every "to verify" item.
6. `20-plan/10-strategy.md` (approach, milestones, §4 spec-revision items, §5 outcome rules for the
   "to verify" items), then `20-plan/40-work-breakdown.md` (graph, critical path).
7. The task file you are about to start, in the order of the list below.
8. `20-plan/60-test-plan.md` (test cases per scenario; §8 says which task runs which scenario),
   `20-plan/70-risks.md`, `20-plan/75-rollout.md` (release procedure per milestone) and
   `20-plan/78-observability.md` (evidence per NFR).

## Rules

- **Do not change requirements.** Never edit `10-spec/` or the ADRs. When the spec is wrong,
  contradictory or silent on something your task needs, report a spec defect with
  `sdd defect add` and mark the task `blocked`; do not work around it in code.
- **Tests first.** Write the tests for the scenarios in a task's `verified_by` first, then
  implement; every scenario becomes an automated test unless it is tagged `@oracle` (C001-T-096,
  C001-T-107, C001-T-108) or belongs to the evaluation (C001-T-097, C001-T-109 to C001-T-112).
- **A scenario runs where all its parts exist.** A task that builds a rule writes module-level tests
  of it, named in its "Done when"; the scenario as written runs in the task whose `depends_on`
  closure first has every part its steps need (`60-test-plan.md` §8, `10-strategy.md` §1). The
  scenario tasks C001-T-113 to C001-T-124 exist for that reason. A failure they reveal is fixed in
  the module of the task that built the rule, with its module-level test extended.
- **One task, one commit series, one review.** Put the task ID in every commit message; every pull
  request has a reviewer (constitution quality bar); all pull-request jobs of C001-T-002 must be
  green.
- **No `unsafe` code** (C001-CON-16) and no library choice outside the ADRs. When a crate does not
  behave as its ADR says, apply the outcome rule of its `10-strategy.md` §5 row and tell the
  architect.
- **Confirmed assumptions.** P-01 confirmed all 26 former `[ASSUMPTION: …]` markers as written
  (Q-assumptions-01, 10-spec questions-log Round 12). Implement each exactly as the spec states. If a
  test, an `@oracle` run or the code shows that one cannot hold, raise a defect against the
  requirement; never decide it differently in code (C001-RISK-017).
- **The spec revision (C001-T-100).** P-01 revised the spec in 10-spec questions-log Rounds 11 to 16:
  `10-strategy.md` §4.1 lists every recorded item and §4.2 every decided sub-case (O-1 to O-3 and the
  questions the revision and its critic fix pass raised), each with its spec references and the task
  that builds it; the task files cite them. A task that depends on C001-T-100, directly or through
  another task (C001-T-011, C001-T-020, C001-T-034, C001-T-039, C001-T-047, C001-T-048, C001-T-052,
  C001-T-060, C001-T-063, C001-T-064, C001-T-083, C001-T-084, C001-T-087, C001-T-115, C001-T-116,
  C001-T-122, C001-T-123), does not start before C001-T-100 is done (G2 and G3 approved again,
  C001-ADR-011 accepted); build it from the revised spec text, never from older wording in an ADR.
  Under serial milestones no C001-M-02 task starts before then either.
- **Open spec minors.** The spec critic left minors CR-36 (scenario part) and CR-37 to CR-42 open
  (`10-spec/90-critic-report.md`). C001-T-052, C001-T-122, C001-T-064 and C001-T-123 state the
  reading of C001-IF-012 §9 and §10 they implement; none of them decides a point the spec leaves
  open. A spec fix that changes a reading is raised as a defect against the tests of that task.
- **"To verify" items.** The ADRs were decided without web access. C001-T-003 checked every "to
  verify" item and the pseudo-terminal candidates and recorded the outcomes in `docs/dependencies.md`;
  C001-T-004 adopted brush-parser, C001-T-005 replaced htmd by the own converter on the `html5ever`
  tokenizer, and C001-T-103 recommended `portable-pty` for C001-ADR-011 (`10-strategy.md` §5
  "Outcomes"; P-01 allowed `MIT-0` and accepts crates without `rust-version` that build on the
  MSRV). Later checks named in tasks (for example the mintty terminal check of C001-T-083) are
  recorded in the same file. A failed check applies the outcome rule of its `10-strategy.md` §5 row: the named
  fallback, "stop and raise to P-01" (mark the task `blocked`), or an accepted residual risk with a
  parity note. A failed check without a row: mark the task `blocked` and tell the architect.
- **Windows Ctrl+C in CI.** Every Windows CI step that delivers Ctrl+C starts `cargo test` from
  PowerShell with an explicit `shell: pwsh` (C001-ADR-011 rule 5): the `test` job (C001-T-077) and
  the `nfr002_latency` step of the `nfr` job (C001-T-090). Windows tests that send an interrupt or a
  termination run in ConPTY mode and run the harness preflight before their first Ctrl+C
  (C001-RISK-028).
- **No publishing.** Every manifest keeps `publish = false`; tag pre-releases only as
  `75-rollout.md` describes (C001-RISK-001).

## Milestone gates

One implementer builds CHG-001 (Q-staffing-01). Milestones are strictly serial: a milestone starts
only when the previous one meets its exit criterion in `10-strategy.md` §3 and its pre-release is
tagged (`75-rollout.md`). Inside a milestone, follow the order of the list below. Each gate names the
test cases of the "Test cases" column of `60-test-plan.md` §8; a test case counts only with its
extending tasks of that milestone done.

| Milestone | Gate before the next milestone |
|---|---|
| C001-M-01 Foundation | CI green on every platform job; C001-TC-001 to C001-TC-006 (module-level parts) and C001-TC-105 pass; `docs/dependencies.md` complete with every §5 outcome rule applied; spikes and gate decided; C001-T-100 done (G2 and G3 approved again, C001-ADR-011 accepted) |
| C001-M-02 Model client and agent loop | C001-TC-007 to C001-TC-028 with their extensions of this milestone (C001-T-023, C001-T-024, C001-T-029, C001-T-030 and C001-T-113 to C001-T-118), C001-TC-103 and C001-TC-107 pass on the three platforms; early benchmark report and one real-API smoke run recorded |
| C001-M-03 Permissions, settings and trust | C001-TC-029 to C001-TC-045 with their extensions of this milestone (C001-T-036 and C001-T-046 for C001-TC-029, C001-T-035 and C001-T-036 for C001-TC-030 and C001-TC-031, C001-T-036 for C001-TC-032 and C001-TC-033, C001-T-047 for C001-TC-034 and C001-TC-044, C001-T-119 to C001-T-121 for C001-TC-035 to C001-TC-042, C001-T-046 for C001-TC-043; C001-TC-034 without its key-helper parts, which count in C001-M-04) and the C001-T-120 extension of C001-TC-005 pass; C001-TS-0714 and the root row of C001-TS-0721 pass in `test-linux-root`; the interim permission gate is removed |
| C001-M-04 Built-in tools | C001-TC-046 to C001-TC-067 with their extensions of this milestone (C001-T-122 for C001-TC-052, C001-T-123 for C001-TC-065), C001-TC-102, C001-TC-104 and C001-TC-108 pass, `@windows-no-gitbash` included; the C001-T-053 extension of C001-TC-045, the C001-T-064 extension of C001-TC-006 and the C001-T-050 extensions of C001-TC-015 and C001-TC-034 pass; real-API WebSearch check recorded |
| C001-M-05 Sessions, compaction and prompts | C001-TC-068 to C001-TC-077 with their extensions of this milestone (C001-T-124 for C001-TC-074) and the C001-T-124 extension of C001-TC-024 pass |
| C001-M-06 CLI app | C001-TC-078 to C001-TC-090 pass through the PTY harness, the Windows leg of the `test` job started from PowerShell; JSON records validate |
| C001-M-07 Hardening and release readiness | C001-TC-091 to C001-TC-101 and the C001-T-095 extension of C001-TC-003 have recorded evidence; every DoD item has evidence; coverage at least 80 % per library crate; C001-T-101 archives the change |

## Ordered task list

Every task once, in dependency order (no task before a task it depends on).

1. C001-T-001 — Create the Cargo workspace, crate layout and repository conventions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-001-workspace-skeleton.md`
2. C001-T-002 — Set up the pull-request CI pipeline and quality gates on Linux, macOS and Windows — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-002-ci-pipeline.md`
3. C001-T-102 — Set up the nfr, bench and scheduled CI jobs — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-102-ci-nfr-bench-scheduled-jobs.md`
4. C001-T-003 — Verify and pin the ADR dependencies — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-003-dependency-verification.md`
5. C001-T-004 — Spike: brush-parser on every C001-IF-011 §4.1 construct — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-004-bash-parser-spike.md`
6. C001-T-005 — Gate: htmd robustness on 100 000 nested elements and a 10 MiB page — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-005-htmd-robustness-gate.md`
7. C001-T-103 — Spike: pseudo-terminal backend and Windows console control events for the CLI test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-103-pty-backend-spike.md`
8. C001-T-100 — Spec revision after Foundation: record the plan answers and ADR-derived constraints — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-100-spec-revision-after-foundation.md`
9. C001-T-006 — Protocol types: messages, content blocks and identifiers — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-006-protocol-messages.md`
10. C001-T-007 — Protocol types: result, system, permission and diagnostic values — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-007-protocol-values.md`
11. C001-T-008 — Schema validation and signature-sheet test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-008-schema-harness.md`
12. C001-T-009 — Model-client seam and the mocked model client — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-009-model-client-seam-and-mock.md`
13. C001-T-010 — Compiled model table — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-010-model-table.md`
14. C001-T-011 — Connection seam, rustls configuration and proxy rules — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-011-connection-seam-tls-proxy.md`
15. C001-T-012 — Mock Messages API server on a paused clock — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-012-mock-messages-api-server.md`
16. C001-T-013 — HTTPS transport, authentication headers and the SSE parser — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-013-https-transport-and-sse.md`
17. C001-T-014 — Request assembly: thinking, effort and prompt caching — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-014-request-assembly.md`
18. C001-T-015 — Retry loop, failure classification and failed-request reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-015-retry-loop.md`
19. C001-T-016 — Usage and cost accounting per model — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-016-usage-and-cost.md`
20. C001-T-017 — Credential precedence, credential source and the Secret type — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-017-credential-precedence.md`
21. C001-T-018 — Error enum, no-panic policy and the diagnostics sink — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-018-errors-and-diagnostics.md`
22. C001-T-019 — Session task, ordered message stream, init and result messages — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-019-session-task-and-stream.md`
23. C001-T-020 — Tool trait, registry, tool names and input-schema validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-020-tool-trait-and-validation.md`
24. C001-T-021 — Test tools and hooks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-021-test-tools-and-hooks.md`
25. C001-T-022 — Tool dispatch — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-022-tool-dispatch.md`
26. C001-T-023 — Turn loop: tool-use cycle, stop reasons and thinking blocks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-023-turn-loop.md`
27. C001-T-113 — Tool-call and dispatch scenarios through the turn loop — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-113-turn-loop-tool-call-scenarios.md`
28. C001-T-024 — Partial messages and raw stream events — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-024-partial-messages.md`
29. C001-T-025 — Fallback models — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-025-fallback-models.md`
30. C001-T-026 — Context account and the effective compaction threshold — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-026-context-account.md`
31. C001-T-027 — Facade: query(), Client, MessageStream and the options builder — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-027-facade.md`
32. C001-T-114 — Facade option, start-error and credential scenarios — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-114-facade-option-and-credential-scenarios.md`
33. C001-T-028 — Client sessions: pending inputs, result matching and image input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-028-client-pending-inputs.md`
34. C001-T-115 — Start-check, model-selection, HTTP-client and API-error scenarios over query() — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-115-start-check-and-http-client-scenarios.md`
35. C001-T-116 — Request-shape, custom-tool and schema-rule scenarios over query() — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-116-request-shape-and-custom-tool-scenarios.md`
36. C001-T-029 — Max-turns and budget limits — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-029-turn-and-budget-limits.md`
37. C001-T-117 — Retry and diagnostics scenarios over HTTP — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-117-retry-and-diagnostics-scenarios.md`
38. C001-T-118 — Usage, cost and fallback scenarios over HTTP — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-118-usage-cost-and-fallback-scenarios.md`
39. C001-T-030 — Interrupt, cancel, close and drop — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-030-interrupt-cancel-drop.md`
40. C001-T-104 — Early NFR-001 benchmark: scenarios (a) and (b), information only — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-104-early-nfr001-benchmark.md`
41. C001-T-105 — Opt-in smoke test against the real Messages API — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-105-real-api-smoke-test.md`
42. C001-T-031 — Storage directory, project key, locks and atomic replace — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-031-storage-directory.md`
43. C001-T-037 — Permission rule grammar, rule sources and rule validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-037-rule-grammar.md`
44. C001-T-038 — Path patterns, path normalisation and the case rule — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-038-path-patterns-and-case-rule.md`
45. C001-T-039 — Bash analysis adapter and subcommand matching — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-039-bash-analysis-adapter.md`
46. C001-T-040 — Read-only command set, network commands and redirection targets — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-040-readonly-commands-and-redirections.md`
47. C001-T-041 — Working directories, protected paths and outside-access blocks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-041-working-directories-protected-paths.md`
48. C001-T-042 — Permission modes and bypass conditions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-042-permission-modes.md`
49. C001-T-043 — Permission engine: decision order, deny semantics and denial reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-043-decision-order.md`
50. C001-T-045 — Permission callback, narrowest suggestions and changed input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-045-permission-callback.md`
51. C001-T-044 — Web-tool permission rules and approval before any network request — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-044-web-tool-rules.md`
52. C001-T-032 — Settings sources and file loading — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-032-settings-sources.md`
53. C001-T-033 — Settings validation and the programmatic settings layer — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-033-settings-validation.md`
54. C001-T-034 — Settings merge, honoured keys and the session environment — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-034-settings-merge.md`
55. C001-T-035 — Workspace trust decision, trust handler and trust record — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-035-workspace-trust.md`
56. C001-T-036 — Withhold and report sensitive keys until the folder is trusted — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-036-sensitive-keys.md`
57. C001-T-046 — Permission updates on the layered rule set and atomic saving — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-046-permission-updates.md`
58. C001-T-119 — Permission scenarios, batch 1: rule sources, path patterns and decision order — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-119-permission-scenarios-rules-and-paths.md`
59. C001-T-120 — Permission scenarios, batch 2: Bash analysis, read-only commands and working directories — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-120-permission-scenarios-bash-and-directories.md`
60. C001-T-121 — Permission scenarios, batch 3: permission modes and bypass conditions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-121-permission-scenarios-modes.md`
61. C001-T-047 — Reload permission settings at each turn start — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-047-turn-start-reload.md`
62. C001-T-048 — Shell location — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-048-shell-location.md`
63. C001-T-049 — Process groups, Job Objects and process-tree termination — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-049-process-tree-termination.md`
64. C001-T-050 — Key helper — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-050-key-helper.md`
65. C001-T-051 — Bash tool: run, timeouts, exit-code classification and bounded output — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-051-bash-run-timeouts-output.md`
66. C001-T-053 — Bash tool: environment overlay and env-entry validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-053-bash-environment.md`
67. C001-T-052 — Bash tool: start-up files, working-directory carry-over and path forms — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-052-bash-shell-state.md`
68. C001-T-122 — Bash tool: start-directory check and the working-directory-gone error — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-122-bash-start-directory-check.md`
69. C001-T-054 — Spill files and saved images — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-054-spill-files-and-images.md`
70. C001-T-055 — Read tool: paths, line numbers, paging, decoding and refusals — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-055-read-tool.md`
71. C001-T-056 — Read tool: token limits and context-window sizing — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-056-read-size-limits.md`
72. C001-T-057 — Write tool and the prior-read rule — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-057-write-tool.md`
73. C001-T-058 — Edit tool, encodings and single-file shell reads — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-058-edit-tool.md`
74. C001-T-059 — Glob tool and Read-deny result filtering — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-059-glob-tool.md`
75. C001-T-060 — Grep tool: search core, ignore sources and filters — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-060-grep-search-core.md`
76. C001-T-061 — Grep tool: output modes and paging — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-061-grep-output-modes.md`
77. C001-T-062 — WebFetch networking: URL parsing, host checks and pinned direct connections — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-062-webfetch-host-checks-and-pinning.md`
78. C001-T-063 — WebFetch networking: redirects, deadline and the proxy opt-in — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-063-webfetch-redirects-deadline-proxy.md`
79. C001-T-064 — WebFetch tool: conversion, secondary request, cache and errors — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-064-webfetch-tool.md`
80. C001-T-123 — WebFetch page body: size cap, character decoding and content coding — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-123-webfetch-body-cap-decoding-coding.md`
81. C001-T-065 — WebSearch tool and web-tool usage accounting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-065-websearch-tool.md`
82. C001-T-066 — Built-in tool set — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-066-builtin-tool-set.md`
83. C001-T-067 — Session transcripts: creation, append and session metadata — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-067-transcript-writing.md`
84. C001-T-068 — Session lookup, continue and session locks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-068-session-lookup-and-locks.md`
85. C001-T-069 — Resume — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-069-resume.md`
86. C001-T-070 — Fork sessions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-070-fork-sessions.md`
87. C001-T-071 — Persistence off and per-query temporary spill directories — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-071-persistence-off.md`
88. C001-T-072 — System prompt — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-072-system-prompt.md`
89. C001-T-073 — Project context — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-073-project-context.md`
90. C001-T-074 — Client-side compaction — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-074-compaction.md`
91. C001-T-124 — Context-threshold scenarios through compaction and project-context scenarios of earlier tasks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-124-context-threshold-and-project-context-scenarios.md`
92. C001-T-075 — Rebuild after compaction — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-075-post-compaction-rebuild.md`
93. C001-T-076 — Compaction failure bounds — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-076-compaction-failure-bounds.md`
94. C001-T-077 — PTY-based CLI test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-077-pty-cli-harness.md`
95. C001-T-078 — CLI argument parsing, option flags and usage errors — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-078-cli-argument-parsing.md`
96. C001-T-079 — CLI single-turn run, text output, settings layers and environment variables — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-079-cli-single-turn.md`
97. C001-T-080 — CLI piped input as the prompt — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-080-cli-piped-input.md`
98. C001-T-081 — CLI json and JSON-lines output formats — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-081-cli-json-output.md`
99. C001-T-082 — Escape untrusted text written to standard error — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-082-cli-stderr-escaping.md`
100. C001-T-083 — Terminal module: discard typed-ahead input and restore terminal state — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-083-cli-terminal-module.md`
101. C001-T-084 — CLI line-based conversation and the type-ahead queue — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-084-cli-line-conversation.md`
102. C001-T-085 — CLI permission prompts at the terminal — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-085-cli-permission-prompts.md`
103. C001-T-106 — Approval prompts end to end: escaping, typed-ahead discard and restore sequence — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-106-cli-approval-prompt-terminal-checks.md`
104. C001-T-086 — CLI trust prompts at the terminal — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-086-cli-trust-prompts.md`
105. C001-T-087 — CLI session flags, exit codes and standard-error reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-087-cli-sessions-exit-codes.md`
106. C001-T-088 — CLI Ctrl+C, termination signals and return to input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-088-cli-signals.md`
107. C001-T-089 — NFR-001 benchmark: SDK overhead per agent step — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-089-nfr001-benchmark.md`
108. C001-T-090 — NFR-002 interrupt and cancel latency test for the SDK and the CLI — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-090-nfr002-latency.md`
109. C001-T-091 — NFR-003 canary secret test across every output — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-091-nfr003-canary.md`
110. C001-T-092 — NFR-006 network isolation test and the release-build feature check — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-092-nfr006-network-isolation.md`
111. C001-T-093 — NFR-007 file-mode test and NFR-008 kill-injection test — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-093-nfr007-nfr008-files.md`
112. C001-T-094 — NFR-009 property tests on every malformed-input kind — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-094-nfr009-property-tests.md`
113. C001-T-095 — Coverage gate, MSRV and semver-check evidence — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-095-coverage-msrv-semver.md`
114. C001-T-096 — Opt-in Claude Code oracle harness, workflow and the Grep golden run — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-096-oracle-harness.md`
115. C001-T-107 — Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-107-oracle-drivers-cap01-cap04.md`
116. C001-T-108 — Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-108-oracle-drivers-cap05-cap11.md`
117. C001-T-097 — NFR-016 evaluation harness and scenario format — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-097-evaluation-harness.md`
118. C001-T-109 — Evaluation scenario repositories and checks ev01 to ev10 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-109-eval-scenarios-ev01-ev10.md`
119. C001-T-110 — Evaluation scenario repositories and checks ev11 to ev20 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-110-eval-scenarios-ev11-ev20.md`
120. C001-T-111 — NFR-016 evaluation run and report — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-111-evaluation-run-and-report.md`
121. C001-T-112 — Time-boxed prompt and description rework after the evaluation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-112-prompt-rework-time-box.md`
122. C001-T-098 — Crate documentation and published schemas — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-098-docs-and-schemas.md`
123. C001-T-099 — Release review records, CHANGELOG and parity notes — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-099-release-reviews.md`
124. C001-T-101 — Archive CHG-001 into the living specs (archive task) — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-101-archive-change.md`

## Reporting protocol

The first command is a one-time install of the sdd CLI (Node.js 20 or later); the others report progress.

```bash
npm install -g architect-sdd@0.1.1
sdd task set <task-id> --status in-progress
sdd task set <task-id> --status done --commit <sha> --note "<summary>"
sdd task set <task-id> --status blocked --reason "<why>"
sdd defect add --ref <ID> --summary "<what is wrong>"
```

**Frontmatter fallback** (when the CLI cannot be run): edit the task file's frontmatter `status`
and fill `report.commit`, `report.completed_at` and `report.notes`.

## Definition of change done

- Every task C001-T-001 to C001-T-100 and C001-T-102 to C001-T-124 is `done` (C001-T-101, the
  archive task, runs last).
- Every DoD item of `10-spec/70-dod.md` and the global DoD has its evidence recorded, collected as
  `78-observability.md` describes; `sdd trace 001` shows every requirement traced to a passing test
  (DOD-G-06).
- No defect is open (`sdd status`), and P-01 has approved the implementation gate.
- The pre-release `v0.1.0-alpha.7` is tagged and nothing is published to crates.io.
