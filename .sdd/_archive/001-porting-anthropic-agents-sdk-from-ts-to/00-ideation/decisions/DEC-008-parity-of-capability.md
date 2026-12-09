---
id: "C001-DEC-008"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-008 — Latitude: parity of capability, idiomatic Rust

## Context

The change title allows the port to be "designed and implemented differently"; constitution
Principle 1 asks for behaviour parity with an idiomatic API.

## Decision

The Rust project matches the capabilities of the reference SDK (C001-DEC-007) and the
observable behaviour of the features in its slice, with a Rust-native API, types and internals.
Wire-protocol parity applies only where a peer protocol exists. Under C001-DEC-003 (native
runtime, no Claude Code) no peer protocol exists in CHG-001, so parity covers capabilities,
message types and observable behaviour; constitution Principle 1 is amended accordingly (v3,
Q-constitution-01).

## Options considered

Q-latitude-01 (questions-log Round 2; 2 candidates inline): Parity of capability (chosen); Spirit
only.

## Consequences

- Each requirement can be checked against a reference feature (F-nn) or runtime capability
  (RC-nn); deviations are recorded in parity notes (DOD-G-07).

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Questions:** Q-latitude-01 (Round 2),
  Q-constitution-01 (Round 11)
- **Words (verbatim):** "Parity of capability (Recommended)" (Q-latitude-01); "Amend before
  10-spec (Recommended)" (Q-constitution-01)
