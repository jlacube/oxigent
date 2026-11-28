---
id: "C001-DEC-005"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-005 — Foundation slice of CHG-001

## Context

P-01 chose a foundation slice with every other feature documented for later changes (Q-scope-01),
added the four borderline SDK features (Q-scope-02), chose a native runtime (C001-DEC-003) and a
thin CLI app in CHG-001 (C001-DEC-004). The runtime capabilities are inventoried in C001-R-003 and
the SDK features in C001-R-001.

## Decision

CHG-001 delivers:

- **Runtime capabilities (C001-R-003):** the 22 `foundation-candidate` capabilities (RC-01..RC-07,
  RC-09..RC-16, RC-24..RC-26, RC-29..RC-31, RC-34), plus RC-08 (context-window management and
  compaction), RC-18 (WebFetch) and RC-19 (WebSearch) — Q-rcslice-01.
- **SDK features (C001-R-001), read for the native runtime of C001-DEC-003** — the table below.
  R-001 classified F-01..F-14 for the CLI-backed design of the superseded C001-DEC-001; each row
  says what remains of the feature in CHG-001 (critic finding CR-1). Q-scope-02 added F-15, F-20,
  F-24 and F-32; F-25, F-29 and F-33 are included in part because RC-31, RC-05 and RC-08 are
  (critic finding CR-2).
- **CLI app (C001-DEC-004):** RC-41 and the RC-44 subset of C001-DEC-010.

| Feature | Native reading in CHG-001 | Backed by |
|---|---|---|
| F-01 Subprocess transport, stream-JSON control protocol | **Replaced** by an in-process event stream; no subprocess, no control protocol (NG-1, NG-2) | RC-03 |
| F-02 CLI discovery, runtime requirements | **Dropped** (no CLI) | — |
| F-03 Authentication | **Kept in part:** API key, base URL, bearer token, key helper; OAuth/subscription token excluded (NG-3); cloud providers later (RC-35) | RC-34 |
| F-04 `query()` and the query lifecycle | **Kept** as Rust `query()` returning a `Stream` plus close and cancellation | RC-02, RC-03, RC-09 |
| F-05 Prompt input: single-shot and streaming | **Kept** (core fields; priority/origin semantics stay in F-40, later) | RC-03 |
| F-06 Core message types | **Kept** as Rust types: the five core types plus stream events, compact boundary and status; no wire-format promise | RC-03 |
| F-07 Result message and termination subtypes | **Kept** | RC-02, RC-05 |
| F-08 Partial message streaming | **Kept** | RC-01, RC-03 |
| F-09 Core options | **Kept in part:** without CLI-process fields (executable path, executable args, extra args, custom spawn, debug file) and without fields of later features; `env` applies to the environment of tool subprocesses (Bash); the `stderr` and `debug` options, which act on the CLI child process, are dropped and replaced by a diagnostics mechanism defined in the spec | RC-02, RC-06, RC-16 |
| F-10 System prompt configuration | **Kept:** string, preset, append; the preset prompt is written from scratch (NG-4); cache-control forms later | RC-07, RC-04 |
| F-11 Custom tools | **Kept in part:** custom tools through the RC-10 tool trait; the in-process MCP server form (`createSdkMcpServer`) later with RC-37 | RC-10 |
| F-12 Permissions | **Kept in part:** modes `default`, `acceptEdits`, `bypassPermissions` and `dontAsk`; allow/deny/ask rules; permission callback; results, with project/local destinations saved per C001-DEC-009 refinements; workspace trust per C001-DEC-009. Later: `auto` mode with its classifier (RC-27) and `plan` mode with its tools (RC-23) | RC-24..RC-26, RC-29 |
| F-13 Built-in tool set and selection | **Kept** for the slice's tools (Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch); other tools later | RC-11..RC-16, RC-18, RC-19 |
| F-14 Error and failure surfaces | **Replaced** by a native typed error set (Principle 5); process-exit and CLI-launch errors dropped | RC-01, RC-02 |
| F-15 Mid-session control | **Kept in part:** interrupt and set permission mode; other control methods stay later | RC-09, RC-24 |
| F-20 Sessions | **Kept in part:** persist, continue, resume, fork, in the app's own storage (C001-DEC-009). Later: the session helper functions (listing sessions, reading a session's messages and similar) | RC-30 |
| F-24 Settings sources | **Kept:** explicit settings sources and precedence; files per C001-DEC-009 | RC-29 |
| F-25 CLAUDE.md, rules, memory, output styles | **Kept in part:** basic CLAUDE.md hierarchy loading; rules, imports, auto memory, output styles later (RC-32) | RC-31 |
| F-29 Cost, usage, rate limits, context usage | **Kept in part:** usage and cost in results, per-model breakdown; rate-limit events and context-usage queries later | RC-05 |
| F-32 Model and reasoning controls | **Kept:** thinking and effort | RC-06 |
| F-33 Context compaction | **Kept in part:** automatic compaction with its compact-boundary and status messages; manual compaction command and compaction hooks later (RC-36, RC-38) | RC-08 |

Everything else in C001-R-001 and C001-R-003 is `later` and stays documented there for later
changes.

## Options considered

Q-rcslice-01 (questions-log Round 8; 5 candidates inline): R-003 split + app basics; Same +
compaction and web tools (chosen); Minimal tool set; rejected: all 44 RCs, R-003 split + cloud
providers.

## Consequences

- The slice is large: the spec will have many capabilities; the plan may split delivery into
  milestones.
- Web tools require the network-call rule settled in C001-DEC-006.

## Decided

- The native-reading table above was derived by the conductor from C001-DEC-003, C001-OA-003
  (candidate A), C001-DEC-009 and C001-DEC-010 after the readiness review (CR-1, CR-2); P-01
  confirms it at gate G1.
- **Date:** 2026-11-28 · **Decider:** P-01 · **Questions:** Q-scope-02 (Round 5), Q-rcslice-01
  (Round 8)
- **Words (verbatim):** "2. all four listed." (Q-scope-02); "Same + compaction and web tools"
  (Q-rcslice-01)
