---
id: "C001-DEC-007"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-007 — Reference SDK: `@anthropic-ai/claude-agent-sdk` 0.3.332

## Context

"The Anthropic Agents SDK" could mean the Claude Agent SDK or the Anthropic API SDK. Every
requirement and the DOD-G-07 parity notes need one reference surface (constitution Principle 1).

## Decision

The reference is the TypeScript Claude Agent SDK, `@anthropic-ai/claude-agent-sdk`, pinned for
CHG-001 at version 0.3.332 (bundling Claude Code 2.1.332), as inventoried in C001-R-001
(F-01..F-41). The Python SDK is used only to clarify TypeScript behaviour.

## Options considered

Q-source-01 (questions-log Round 2; 2 candidates inline): Claude Agent SDK (chosen); Anthropic API
SDK (`@anthropic-ai/sdk`).

## Consequences

- Parity notes (DOD-G-07) cite 0.3.332; later changes may move the pin.
- Claude Code runtime behaviour behind the SDK is referenced through C001-R-003.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-source-01 (questions-log Round 2)
- **Words (verbatim):** Claude Agent SDK (Recommended)
