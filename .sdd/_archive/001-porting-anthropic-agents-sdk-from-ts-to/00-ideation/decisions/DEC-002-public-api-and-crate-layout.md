---
id: "C001-DEC-002"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
amended_by: "C001-DEC-003"
updated: "2026-11-28"
---
# C001-DEC-002 — Public API and crate layout: layered workspace with a facade crate

## Context

The Rust port needs an idiomatic public API (constitution Principles 1, 3, 7; Language &
conventions: Cargo workspace, crate names share the SDK name as prefix) on top of the transport
trait chosen in C001-DEC-001. The options were analysed in C001-OA-002.

## Decision

A layered Cargo workspace: a protocol crate (serde wire types, no I/O), a transport crate (the
C001-DEC-001 seam and the CLI subprocess transport) and a facade crate offering `query()` for
one-shot use and a builder-made `Client` for multi-turn use. An optional macros crate may come
later. Details (tool declaration, callback style, cancellation) are settled in the spec, starting
from the shared design points listed in C001-OA-002.

## Options considered

See C001-OA-002 (5 candidates): Layered workspace (4.10, chosen); Single crate, query()+Client
(3.85); TS mirror, single crate (3.05); rejected: Trait-centric agent (3.00), Protocol-first with
the high-level API deferred (3.30). C001-OA-002 notes the lead over the single crate is thin and
that a single crate is more reversible (Principle 6).

## Consequences

- **Amended by C001-DEC-003:** the transport crate is replaced (model, core, tools and cli crates);
  the test seam is a mock model client, not a mock transport. The bullets below are read with that
  amendment.

- Several crates are published and versioned; their public surfaces fall under strict semver.
- Protocol fixtures can be tested without I/O; a mock transport supports tests and the NFR-D-02
  benchmark.
- Later features (MCP, hooks, sessions) can be added as crate-level or module-level extensions.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-api-01 (questions-log Round 4)
- **Words (verbatim):** Layered workspace (Recommended)
