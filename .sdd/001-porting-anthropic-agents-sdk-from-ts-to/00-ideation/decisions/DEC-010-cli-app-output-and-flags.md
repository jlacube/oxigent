---
id: "C001-DEC-010"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-010 — Thin CLI app: output formats and basic flags

## Context

C001-DEC-004 puts a thin CLI app in CHG-001 with RC-41 (headless mode) and "basic" RC-44 (flags);
NG-2 excludes Claude Code stream-JSON compatibility. Critic finding CR-3.

## Decision

- **Output formats:** `text` (default), `json` (one final result: text, session ID, usage, cost)
  and a JSON-lines event stream of the Rust protocol types, documented as the app's own format and
  not claimed compatible with Claude Code's `stream-json`. No streamed JSON input.
- **Basic flags (RC-44 subset):** prompt argument, output format, model, permission mode,
  allowed/disallowed tools, max turns, continue/resume, working directory. Exact names and any
  further flag are fixed in the spec; everything else in RC-44 is later.

## Options considered

Q-output-01 (questions-log Round 11; 3 candidates inline): text, json, own json-lines (chosen);
text and json only; rejected: Claude Code-compatible stream-json (NG-2).

## Consequences

- NG-2 stays as written: the JSON-lines stream is not a compatibility promise.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-output-01 (questions-log Round 11)
- **Words (verbatim):** text, json, own json-lines (Recommended)
