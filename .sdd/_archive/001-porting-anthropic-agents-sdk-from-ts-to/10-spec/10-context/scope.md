---
id: "C001-SPEC-CTX-03"
artifact: spec/context/scope
change: "CHG-001"
phase: 10-spec
status: draft
---
# Scope, assumptions, constraints and dependencies

The slice is fixed by C001-DEC-005 and
[ideation §5](../../00-ideation/ideation.md#5-scope-boundary). The table maps each part of it to
one capability; the feature and capability details stay in C001-R-001 (F-nn) and C001-R-003
(RC-nn).

## 1. In scope
| Item | Capability |
|---|---|
| `query()` and its message stream, agent loop, multi-turn `Client`, interrupt, cancellation, typed errors, core options, diagnostics — F-01 (replaced), F-04, F-05, F-06, F-07, F-08, F-09 (core part), F-14 (replaced), F-15 (interrupt); RC-02, RC-03, RC-09 | C001-CAP-01 |
| Messages API client, retry, prompt caching, usage and cost, model, fallback, thinking and effort, authentication — F-03 (part), F-09 (model, fallback), F-29 (part), F-32; RC-01, RC-04, RC-05, RC-06, RC-34 | C001-CAP-02 |
| Tool framework, custom tools, built-in tool selection, concurrency, result size limits — F-11 (part), F-13 (selection); RC-10 | C001-CAP-03 |
| Read, Write, Edit, Glob and Grep tools — F-13; RC-11, RC-12, RC-13, RC-14, RC-15 | C001-CAP-04 |
| Bash tool, environment of tool subprocesses — F-13, F-09 (`env`); RC-16 | C001-CAP-05 |
| WebFetch and WebSearch tools under the user-initiated network rule — F-13; RC-18, RC-19; C001-DEC-006 | C001-CAP-06 |
| Permission modes, rules, callback, Bash command analysis, path rules, saved permission updates, mid-session mode change — F-12 (part), F-15 (set permission mode); RC-24, RC-25, RC-26; C001-DEC-009 | C001-CAP-07 |
| Settings sources and precedence, project settings files, user-level settings, programmatic settings, workspace trust — F-24; RC-29; C001-DEC-009 | C001-CAP-08 |
| Sessions: persist, continue, resume, fork in the app's own storage — F-20 (part); RC-30; C001-DEC-009; listing sessions and reading their last exchanges (F-20 part, Q-sessionhelpers-01) | C001-CAP-09 |
| Automatic context compaction — F-33 (part); RC-08 | C001-CAP-10 |
| System prompt configuration, context assembly, CLAUDE.md loading — F-10, F-25 (part); RC-07, RC-31 | C001-CAP-11 |
| Thin CLI app: headless mode, output formats, basic flags, line-based multi-turn, terminal approval and trust prompts — RC-41, RC-44 (subset of C001-DEC-010); C001-DEC-004, C001-DEC-010 | C001-CAP-12 |

## 2. Out of scope
- The non-goals C001-NG-01 to C001-NG-07 ([problem-and-goals.md §4](problem-and-goals.md#4-non-goals)).
- F-02 (CLI discovery): dropped, there is no CLI to discover (C001-DEC-005).
- Every C001-R-001 feature or part marked later in the C001-DEC-005 table, narrowed by
  Q-sessionhelpers-01 (10-spec questions-log Round 50: listing sessions and reading their last
  exchanges are in scope, §1), every C001-R-001 feature classed later and not listed there, and
  every C001-R-003 capability classed later other than RC-08, RC-18, RC-19, RC-41 and the
  C001-DEC-010 subset of RC-44 ([ideation §5](../../00-ideation/ideation.md#5-scope-boundary)).
  Their details stay in the research notes; stories name the neighbouring later items in their
  **Out of scope** field.
- Refinement note for C001-DEC-005, to carry into the decision at the next ideation revision:
  Q-sessionhelpers-01 brings two session helper functions of the F-20 row forward into CHG-001
  (listing sessions, reading a session's last exchanges; C001-IF-001 §10); the other session
  helpers stay later (C001-CAP-09 parity notes).

## 3. Assumptions
| ID | Assumption | If wrong |
|---|---|---|
| C001-AS-01 | Public documentation of the TypeScript SDK and Claude Code is enough to reproduce the slice's observable behaviour (ideation §10; A-1, confirmed by P-01, Q-assumptions-01, 10-spec Round 12) | Gaps become spec clarifications or differential tests against the opt-in oracle |
| C001-AS-02 | Users have an Anthropic API key (ideation §10, C001-NG-03; A-2, confirmed by P-01, Q-assumptions-01, 10-spec Round 12) | Cloud providers (RC-35) move forward |
| C001-AS-03 | On stable Rust, async-closure callbacks can be made `Send` where needed (ideation §10, C001-OA-002; A-3, confirmed by P-01, Q-assumptions-01, 10-spec Round 12) | Callbacks are expressed as traits |
| C001-AS-04 | Server-side WebSearch through the Messages API is available to the user's account (ideation §10, C001-R-003; A-4, confirmed by P-01, Q-assumptions-01, 10-spec Round 12) | WebSearch falls back to a client-side provider or moves to a later change |

## 4. Constraints
| ID | Constraint | Source |
|---|---|---|
| C001-CON-01 | The runtime is native and in-process; the Claude Code CLI is never a run-time dependency and serves only as an opt-in differential test oracle | C001-DEC-003, C001-NG-01 |
| C001-CON-02 | Cargo workspace layered as protocol, model, core, tools, facade and cli crates, named `oxigent-protocol`, `oxigent-model`, `oxigent-core`, `oxigent-tools` and `oxigent` (facade), with a cli crate that builds the `oxigent` binary (Q-names-01, Q-names-02); the facade `oxigent` and `oxigent-protocol` carry a semver promise, the `oxigent` binary is published, and `oxigent-model`, `oxigent-core` and `oxigent-tools` are implementation crates with no stability promise (Q-crates-01) | C001-DEC-002 as amended by C001-DEC-003; ideation §8; Q-crates-01, Q-names-02 |
| C001-CON-03 | Parity of capability, message types and observable behaviour with `@anthropic-ai/claude-agent-sdk` 0.3.332; differences recorded in parity notes | C001-DEC-007, C001-DEC-008, constitution Principle 1, DOD-G-07 |
| C001-CON-04 | The runtime reads a project's `.claude/settings.json`, `.claude/settings.local.json` and CLAUDE.md files and never writes Claude Code's files; user-level settings, session transcripts, the workspace-trust record and saved permission updates live under the app's own directory `~/.oxigent` (Q-names-01, Q-names-02); a project-level `.oxigent/` folder holds nothing in CHG-001 and its name is reserved (Q-ownfiles-01) | C001-DEC-009, C001-NG-07, Q-ownfiles-01 |
| C001-CON-05 | No telemetry and no network call that the user did not initiate; a model-requested web call counts as user-initiated only when the permission engine approved it through a user prompt, a user-configured rule or a user-selected mode. Narrowed by Q-acceptedits-01 (questions-log Round 4): a mode counts only for the calls it approves; `acceptEdits` approves file edits only, so of the modes only `bypassPermissions` approves a web call without a rule (C001-REQ-0603, C001-REQ-0704) | Constitution (Forbidden technologies), C001-DEC-006 (example of `acceptEdits` narrowed by Q-acceptedits-01) |
| C001-CON-06 | Authentication stays in the API-key family (API key, gateway bearer token, key helper); no claude.ai login and no reading of Claude Code's credential store | C001-NG-03, C001-R-003 §H |
| C001-CON-07 | System prompt, tool descriptions and compaction prompt are written from scratch | C001-NG-04, C001-R-003 §H, RK-9 |
| C001-CON-08 | No "Claude Code" in crate, binary or directory names | C001-R-003 §H, RK-1, RK-8 |
| C001-CON-09 | The CLI app's JSON-lines stream is the app's own documented format, not a compatibility promise; no streamed JSON input | C001-DEC-010, C001-NG-02 |
| C001-CON-10 | Constitution v3 applies in full: principles, quality bar, NFR defaults NFR-D-01 to NFR-D-07, global DoD, forbidden technologies | `.sdd/_constitution/constitution.md` |
| C001-CON-11 | Non-commercial, experimental project; the Commercial Terms risk is revisited before any public release | C001-NG-06, RK-1, Q-legal-01 |

## 5. External dependencies
| Dependency | Version policy | Required? | Used by | License |
|---|---|---|---|---|
| Anthropic Messages API (streaming, prompt caching, server-side web search) | Current API; a beta feature only with a fallback (RK-12) | Yes | C001-CAP-02, C001-CAP-06, C001-CAP-10 | Anthropic Commercial Terms (RK-1) |
| `@anthropic-ai/claude-agent-sdk` documentation (reference, not linked) | Pinned at 0.3.332 (C001-DEC-007) | Yes, as reference | Parity notes; every capability | Anthropic Commercial Terms |
| Claude Code CLI | 2.1.332, the version bundled with the reference | No — opt-in differential test oracle only (C001-DEC-003) | Differential tests | Anthropic Commercial Terms |
| Shell for the Bash tool on Windows | Git Bash required, version not pinned; without it the Bash tool fails with a typed "shell not found" error; a PowerShell tool is later (Q-winshell-01) | Yes, on Windows | C001-CAP-05 | External program, not linked |
| Rust crates (Messages API client, TLS crypto provider, search, process handling, shell parsing) | Chosen and justified in 20-plan (Q-mclient-01, constitution Principle 7) | Yes | Every capability | Permissive only; no copyleft (constitution) |
| Rust toolchain | MSRV = latest stable minus 2 releases (NFR-D-01) | Yes | Every capability | MIT OR Apache-2.0 |
