---
id: "C001-DEC-003"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
supersedes: ["C001-DEC-001"]
amends: ["C001-DEC-002"]
---
# C001-DEC-003 — Native Rust runtime only, in-process; no Claude Code dependency

## Context

P-01 asked for a Rust equivalent of the Claude Code runtime and a Rust CLI app built on the SDK
(Q-cli-01 extracted instruction, Q-native-01). This reopened C001-DEC-001 (CLI subprocess first)
and C001-DEC-002 (layered workspace). The structure was analysed in C001-OA-003.

## Decision

The SDK embeds a native Rust agent runtime in-process: an agent loop over the Anthropic Messages
API with its own built-in tools, permissions, sessions and settings. The workspace keeps the
protocol and facade crates of C001-DEC-002 and replaces its transport crate with a model-client
crate, a core crate (agent loop, permissions, sessions, settings), a built-in tools crate and a
CLI app crate (crate list as in C001-OA-003, candidate A). The Claude Code CLI is not a product
dependency; it may only serve as an opt-in differential test oracle.

## Options considered

See C001-OA-003 (5 candidates): Native runtime only (3.55, chosen); Native + stream-JSON compat
(3.40); Runtime in binary, thin SDK client (3.15); rejected: Dual backend behind DEC-001's trait
(2.95), SDK library only (3.10). The lead over the stream-JSON variant is thin; adding a
stream-JSON mode later is additive (Principle 6).

## Consequences

- Supersedes C001-DEC-001; Q-cli-01 (CLI provisioning) is moot and closed.
- Amends C001-DEC-002: protocol and facade crates kept, transport crate replaced as above.
- Claude Code behaviour is re-implemented from public documentation only (no proprietary prompts
  or code); drift is checked by the opt-in test oracle.
- NFR-D-02's method changes from a mocked transport to a mocked model client.
- Web-tool network calls are settled by C001-DEC-006 and constitution v2/v3.
- C001-OA-002's sensitivity named the loss of a public transport seam as the trigger that makes a
  single crate the safer layout (Principle 6). That trigger has occurred and no re-check was done
  in ideation (critic finding CR-7); which crates are published with a semver promise and which
  are implementation crates is open question OQ-7.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-native-02 (questions-log Round 7)
- **Words (verbatim):** Native runtime only (Recommended)
