---
id: "C001-DEC-006"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-006 — Web tools on by default, every call permission-gated

## Context

C001-DEC-005 puts WebFetch (RC-18) and WebSearch (RC-19) in the foundation slice. The
constitution (Forbidden technologies) forbids "Telemetry or any network call not initiated by the
user". When the model calls a web tool, the user did not type the call.

## Decision

WebFetch and WebSearch are available by default, as in Claude Code, and every call passes the
permission engine (RC-24). A web-tool call approved by the permission engine (by a user prompt or
by a rule the user configured) counts as initiated by the user.

## Options considered

Q-web-01 (questions-log Round 9; 4 candidates inline): Opt-in + permission-gated; On by default,
permission-gated (chosen); Server-side tools only; rejected: unrestricted client-side fetching.

## Consequences

- The constitution's Forbidden technologies rule needs a clarification that permission-approved
  tool calls are user-initiated; how and when it is amended is a separate P-01 decision.
- The default permission behaviour for web tools (ask vs allow) is set in the spec.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-web-01 (questions-log Round 9)
- **Words (verbatim):** On by default, permission-gated
