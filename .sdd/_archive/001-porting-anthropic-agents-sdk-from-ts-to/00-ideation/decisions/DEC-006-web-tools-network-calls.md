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

- The constitution's Forbidden technologies rule was clarified in v2 (Q-amend-01) and refined in
  v3 for permission modes (Q-webperm-01).
- **Refinement (Q-webperm-01, Round 11):** a permission mode the user explicitly selects (for
  example acceptEdits or bypassPermissions) or an allow rule the user configured counts as
  approval. With no such configuration, every web-tool call prompts (default "ask"); there is no
  built-in allow default and no preapproved domain list.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-web-01 (questions-log Round 9)
- **Words (verbatim):** On by default, permission-gated
- **Refinement:** Q-webperm-01 (Round 11) — "User-set modes count; default ask (Recommended)"
