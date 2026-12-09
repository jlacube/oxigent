---
id: "C001-SPEC-CTX-01"
artifact: spec/context/problem-and-goals
change: "CHG-001"
phase: 10-spec
status: draft
---
# Problem and goals

## 1. Problem statement

The problem, with its evidence, is stated in
[ideation §2](../../00-ideation/ideation.md#2-problem-statement) (sources C001-R-001, C001-R-002,
C001-R-003). This specification covers the foundation slice that C001-DEC-005 fixes, with the
latitude of C001-DEC-008 (parity of capability) against the reference of C001-DEC-007
(`@anthropic-ai/claude-agent-sdk` 0.3.332).

Each goal below is the ideation goal with the same number
([ideation §4.1](../../00-ideation/ideation.md#41-goals)); each non-goal is the ideation non-goal
with the same number ([ideation §4.2](../../00-ideation/ideation.md#42-non-goals)). The ideation
text is the authoritative wording.

## 2. Goals
| ID | Goal | Measured by |
|---|---|---|
| C001-GOAL-01 | Ideation G-1 — Rust SDK public API (`query()` and a builder-made `Client`) offering the slice's SDK features as read in C001-DEC-005 | C001-SC-01, C001-SC-03 |
| C001-GOAL-02 | Ideation G-2 — native, in-process agent runtime over the Anthropic Messages API, no Claude Code CLI at run time (C001-DEC-003) | C001-SC-02 |
| C001-GOAL-03 | Ideation G-3 — the slice's runtime capabilities: built-in tools, permission engine, settings, sessions, automatic compaction, CLAUDE.md loading (C001-DEC-005) | C001-SC-01, C001-SC-03 |
| C001-GOAL-04 | Ideation G-4 — thin, non-TUI CLI app with the output formats and flags of C001-DEC-010 (C001-DEC-004) | C001-SC-01, C001-SC-07 |
| C001-GOAL-05 | Ideation G-5 — every feature and runtime capability outside the slice stays documented for later changes | C001-SC-04 |
| C001-GOAL-06 | Ideation G-6 — the constitution's NFR defaults hold, with the agent-step definition of ideation G-6 for NFR-D-02 | C001-SC-05, C001-SC-06 |

## 3. Success criteria
| ID | Criterion | Goal |
|---|---|---|
| C001-SC-01 | Every story with priority Must in C001-CAP-01 to C001-CAP-12 is covered by requirements whose acceptance tests pass in CI (DOD-G-06) | C001-GOAL-01, C001-GOAL-03, C001-GOAL-04 |
| C001-SC-02 | The workspace builds and its test suite passes on a machine where the Claude Code CLI is not installed; only the opt-in differential tests use it (C001-DEC-003) | C001-GOAL-02 |
| C001-SC-03 | The parity notes (DOD-G-07) cite the reference version 0.3.332 and state, for every F-nn and RC-nn in scope (scope.md §1), whether parity holds and each recorded difference | C001-GOAL-01, C001-GOAL-03 |
| C001-SC-04 | Every C001-R-001 feature (F-01 to F-41) and every C001-R-003 capability (RC-01 to RC-44) is either listed in scope.md §1 or classed later by C001-DEC-005 or ideation §5, with its details kept in the research note | C001-GOAL-05 |
| C001-SC-05 | The NFR-D-02 benchmark with the mocked model client reports SDK overhead of at most 5 ms p95 per agent step | C001-GOAL-06 |
| C001-SC-06 | Builds and tests pass in the CI matrix on Linux, macOS and Windows (NFR-D-07, DOD-G-01) | C001-GOAL-06 |
| C001-SC-07 | The CLI app completes a one-shot prompt end to end in each of its three output formats (text, json, JSON-lines) against the mocked model client | C001-GOAL-04 |

## 4. Non-goals
- C001-NG-01: Driving or bundling the Claude Code CLI as a product dependency — ideation NG-1 (C001-DEC-003).
- C001-NG-02: Wire compatibility with Claude Code's stream-JSON protocol, input or output — ideation NG-2 (C001-DEC-010).
- C001-NG-03: claude.ai or subscription login — ideation NG-3 (C001-R-003 §H).
- C001-NG-04: Reproducing Claude Code's proprietary system prompts or code — ideation NG-4 (C001-R-003 §H).
- C001-NG-05: A full interactive TUI and slash commands — ideation NG-5 (C001-DEC-004).
- C001-NG-06: Commercial use or distribution as a product — ideation NG-6 (Q-legal-01).
- C001-NG-07: Writing Claude Code's files or transcript format — ideation NG-7 (C001-DEC-009).
