---
id: "C001-DEC-001"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: superseded
superseded_by: "C001-DEC-003"
updated: "2026-11-28"
---
# C001-DEC-001 — Runtime architecture: transport trait, Claude Code CLI subprocess first

## Context

The Rust SDK must reach parity of capability with the TypeScript Claude Agent SDK (Q-source-01,
Q-latitude-01, constitution Principle 1), and the foundation slice needs custom tools and
permission callbacks (Q-scope-01). How the SDK executes the agent was analysed in C001-OA-001.

## Decision

The SDK talks to the agent runtime through a public transport trait. The first transport spawns
the Claude Code CLI as a subprocess and speaks the same stream-JSON and control protocol as the
TypeScript SDK. A bundled CLI or a native backend may be added later as further transports.

## Options considered

See C001-OA-001 (5 candidates): Transport trait, CLI first (4.25, chosen); Direct CLI subprocess
(3.50); Bundled CLI (3.45); rejected: Native Rust agent loop (2.40), Headless one-shot CLI (3.00).

## Consequences

- The transport trait is part of the public API and falls under strict semver (Principle 3).
- Users must have the Claude Code CLI installed; CLI discovery and version checks are needed.
- A mock transport enables tests and the NFR-D-02 benchmark without the CLI.
- Open assumptions in C001-OA-001 (CLI non-essential network traffic can be disabled; crate size
  limits rule out embedding the binary) are to be confirmed by C001-R-002.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-runtime-01 (questions-log Round 3)
- **Words (verbatim):** Transport trait, CLI first (Recommended)
