---
id: "C001-OA-001"
artifact: ideation/option-analysis
change: "CHG-001"
phase: 00-ideation
status: draft
---
# OA-001 — Runtime architecture: how the Rust SDK runs the agent

## Problem

CHG-001 ports the TypeScript Claude Agent SDK (`@anthropic-ai/claude-agent-sdk`, Q-source-01) to
Rust with "parity of capability": same capabilities and the same wire protocol where one exists,
with a Rust-native API and internals (Q-latitude-01, constitution Principle 1). The first slice
covers the core agent loop: query with streaming messages, options, custom tools, permissions and
errors (Q-scope-01). The architecture of everything else depends on one choice: does the Rust SDK
drive the Claude Code runtime as a subprocess over its stream-JSON control protocol, as the TS SDK
does, or does it run its own agent loop? This must be decided now because it sets the crate
layout, the public API seam and the dependency list before the spec starts.

Binding constraints: Principle 1 (behaviour parity), Principle 3 (small, stable public API),
Principle 6 (prefer reversible decisions), Principle 7 (minimal dependencies), NFR-D-02 (SDK
overhead ≤ 5 ms p95 per agent step, measured with a mocked transport), NFR-D-04 (rustls only),
NFR-D-07 (Linux, macOS, Windows), and the forbidden "network call not initiated by the user".

Out of scope: the async runtime (tokio is fixed by Principle 4), the crate split, the public type
names, and the order of later changes (MCP, hooks, sessions, subagents).

Evidence opened in this session (all accessed 2026-11-28):

- S1 — Agent SDK overview, <https://code.claude.com/docs/en/agent-sdk/overview>: the SDK is "a
  library that runs the Claude Code binary"; other languages are told to run the CLI as a
  subprocess.
- S2 — TypeScript SDK reference, <https://code.claude.com/docs/en/agent-sdk/typescript.md>: the SDK
  bundles a native Claude Code binary per platform as an optional dependency (SDK and CLI versions
  track, e.g. SDK 0.3.191 with CLI 2.1.191); options `pathToClaudeCodeExecutable` and
  `spawnClaudeCodeProcess` (custom spawn for VMs, containers, remote hosts); `canUseTool`, hooks
  and in-process MCP servers run over the control protocol (`initialize`, `interrupt` requests).
- S3 — Rust prior art, `claude-agent-sdk-rs` 0.3.2 on docs.rs
  (<https://docs.rs/crate/claude-agent-sdk-rs/0.3.2>, released 2025-12-17, newest 0.6.4 of
  2026-02-09, MIT): wraps the CLI as a subprocess behind a transport layer that accepts custom
  implementations; supports hooks, permission callbacks and in-process SDK MCP servers; requires
  the CLI on `PATH`, no Node.js.

Research notes C001-R-001 and C001-R-002 did not exist when this analysis was written; the
feature inventory and the protocol details belong there.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Capability parity | 30 |
| Low maintenance cost | 20 |
| Few runtime dependencies | 10 |
| Low SDK overhead | 10 |
| Testability | 15 |
| Constitution fit | 15 |

- **Capability parity** — share of the TS SDK capabilities (built-in tools, permissions, custom
  tools, sessions, hooks, MCP, subagents, skills) reachable with the same observable behaviour
  (Principle 1, Q-latitude-01).
- **Low maintenance cost** — effort to follow upstream releases of the TS SDK and the CLI.
- **Few runtime dependencies** — what a user must install besides the crate (CLI, Node.js).
- **Low SDK overhead** — expected margin against NFR-D-02.
- **Testability** — ease of unit, integration and benchmark tests without a live model, including
  the "mocked transport" method of NFR-D-02.
- **Constitution fit** — Principles 3, 6 and 7 and the forbidden-technologies list.

Weights sum to 100 %.

## Candidates

- **A. Direct CLI subprocess** — the crate spawns the `claude` binary found on `PATH` (or a
  configured path) and speaks the stream-JSON control protocol directly; no transport abstraction
  in the public API.
- **B. Native Rust agent loop** — the crate calls the Anthropic Messages API over HTTPS (rustls)
  and implements its own agent loop, built-in tools, permissions and sessions; no CLI.
- **C. Transport trait, CLI subprocess first** — a protocol-level `Transport` trait (send and
  receive protocol messages) with a subprocess transport for the CLI as the first and only
  implementation in CHG-001; custom transports (containers, remote hosts, mocks) and a possible
  native backend plug in later without breaking the API.
- **D. Bundled CLI** — as A, plus the crate provisions a pinned Claude Code binary per platform
  (download at build time or first run, checksum-verified), mirroring the TS SDK's optional
  binary packages (S2).
- **E. Headless one-shot CLI ("do less")** — run `claude -p --output-format stream-json` per
  query and parse the output; no bidirectional control protocol, so no permission callbacks,
  hooks, in-process tools or interrupts.

## Scores

| Candidate | Capability parity | Low maintenance cost | Few runtime dependencies | Low SDK overhead | Testability | Constitution fit | Weighted |
|---|---|---|---|---|---|---|---|
| A. Direct CLI subprocess | 4 | 4 | 2 | 4 | 3 | 3 | 3.50 |
| B. Native Rust agent loop | 1 | 1 | 5 | 5 | 4 | 2 | 2.40 |
| C. Transport trait, CLI subprocess first | 5 | 4 | 2 | 4 | 5 | 4 | 4.25 |
| D. Bundled CLI | 5 | 2 | 4 | 4 | 3 | 2 | 3.45 |
| E. Headless one-shot CLI | 2 | 5 | 2 | 3 | 4 | 2 | 3.00 |

Weighted = Σ score × weight (weights as fractions 0.30, 0.20, 0.10, 0.10, 0.15, 0.15):
A = 1.20 + 0.80 + 0.20 + 0.40 + 0.45 + 0.45 = 3.50;
B = 0.30 + 0.20 + 0.50 + 0.50 + 0.60 + 0.30 = 2.40;
C = 1.50 + 0.80 + 0.20 + 0.40 + 0.75 + 0.60 = 4.25;
D = 1.50 + 0.40 + 0.40 + 0.40 + 0.45 + 0.30 = 3.45;
E = 0.60 + 1.00 + 0.20 + 0.30 + 0.60 + 0.30 = 3.00.

Justifications:

- **A.** Parity 4: the CLI supplies every capability over the same protocol the TS SDK uses
  (S1, S2), but there is no seam equivalent to `spawnClaudeCodeProcess` (S2). Maintenance 4:
  upstream behaviour comes with the CLI; only protocol message types and options need tracking.
  Dependencies 2: the user installs the CLI (native binary, no Node.js per S2, S3). Overhead 4:
  one process per session; per step cost is JSON (de)serialisation over a pipe. Testability 3:
  tests need a fake CLI executable or recorded fixtures; NFR-D-02's mocked transport has no API
  seam. Fit 3: least reversible of the CLI options (Principle 6); the CLI subprocess may make
  network calls of its own [ASSUMPTION: the CLI's non-essential network traffic can be disabled
  through its environment settings, to be confirmed in research].
- **B.** Parity 1: Claude Code's built-in tools, permission flow, sessions, compaction, skills,
  subagents and plugins (S1 capabilities table) must be re-implemented, and observable behaviour
  will drift; the stream-JSON protocol is abandoned. Maintenance 1: every upstream feature is
  re-implemented by hand. Dependencies 5: nothing besides the crate. Overhead 5: in-process.
  Testability 4: HTTP mocking only, but a large surface to test. Fit 2: contradicts the parity
  answer (Q-latitude-01) and Principle 1; the dependency list (HTTP client, tool crates) grows.
- **C.** Parity 5: same protocol and capabilities as A, plus a transport seam matching the TS
  `spawnClaudeCodeProcess` option (S2); prior art uses the same layering (S3). Maintenance 4:
  as A; the trait adds a small surface that changes only when the protocol framing changes.
  Dependencies 2: the first transport needs the CLI. Overhead 4: one dynamic dispatch per message
  is negligible against the pipe and serde cost. Testability 5: an in-memory mock transport gives
  unit tests, fixtures and the NFR-D-02 benchmark directly. Fit 4: best reversibility
  (Principle 6: a native or bundled backend can be added later); the trait becomes public API
  that must stay stable (Principle 3); same CLI network caveat as A.
- **D.** Parity 5: same as A with a CLI version pinned to the ported TS SDK version (S2), the
  closest match to how the TS SDK ships. Maintenance 2: every CLI release must be tracked per
  platform with checksums and hosting. Dependencies 4: no separate install on supported
  platforms; unsupported platforms still need a path. Overhead 4: as A. Testability 3: as A plus
  provisioning tests. Fit 2: a build-time or first-run download is a network call the user did
  not explicitly make (forbidden list), and redistribution falls under Anthropic's commercial
  terms (S1); the binary is too large to ship inside the crate itself [ASSUMPTION: crate size
  limits rule out embedding the binary].
- **E.** Parity 2: no permission callbacks, hooks, in-process custom tools or interrupts, which
  the foundation slice needs (Q-scope-01: custom tools, permissions). Maintenance 5: smallest
  surface. Dependencies 2: CLI required. Overhead 3: one process per query. Testability 4:
  simple output parsing. Fit 2: falls short of Principle 1.

## Sensitivity

- **C vs A (top two).** C scores at least as high as A on every criterion, so no weight change
  can put A ahead. A only ties C if three of C's scores fall together (parity 5→4, testability
  5→3, fit 4→3, giving 3.50 each), i.e. if the transport trait added no parity, no test benefit
  and a net API cost. That is not plausible given S2 and the NFR-D-02 method.
- **C vs D.** The gap is 0.80. Moving weight from "Low maintenance cost" to "Few runtime
  dependencies" closes it by 0.04 per point; D ties C only with maintenance at 0 % and
  dependencies at 30 %. Plausible only if P-01 makes "no separate CLI install" a Must; even then
  bundling can be added later as an optional resolver on top of C, which keeps C's other scores.
- **C vs B.** B overtakes C only if about 26 points move from "Capability parity" to "Few runtime
  dependencies" (parity ≈ 4 %, dependencies ≈ 36 %). That contradicts Q-latitude-01 and is not
  plausible in this change.
- No weights were changed after scoring.

## Presented

1. **C. Transport trait, CLI subprocess first** — 4.25 (recommended)
2. **A. Direct CLI subprocess** — 3.50
3. **D. Bundled CLI** — 3.45

## Recommendation

**C. Transport trait, CLI subprocess first** (4.25): it gives full capability parity over the TS
SDK's own protocol, a mock-transport seam for tests and the NFR-D-02 benchmark, and leaves
bundling or a native backend as later, additive changes (Principle 6). C leads A by 0.75 and D by
0.80, so no near-tie applies. A and D are within 0.05 of each other; that tie does not affect the
recommendation.

## Rejected

- **B. Native Rust agent loop** — lowest total (2.40); re-implementing Claude Code's runtime
  contradicts the "parity of capability" answer (Q-latitude-01) and Principle 1, and carries the
  highest maintenance cost.
- **E. Headless one-shot CLI** — 3.00; without the control protocol it cannot provide custom
  tools or permission callbacks, which the foundation slice requires (Q-scope-01).
